#[cfg(windows)]
mod discord;
mod display;
mod host;
mod listen;
mod lossless;
mod scaler;
mod session;
mod store;
mod system;

#[cfg(windows)]
pub use discord::{check_discord, lobby, show_lobby};
pub use display::{cards, Screen};
pub use listen::listen;
pub use lossless::{Engine, Lossless};
pub use scaler::{measure, Cost};
pub use store::{defects, remember, Defect};
pub use system::{machine, remote, subtitle_dialog};

use crate::{
    catalog::{absent, err, path_of, record_progress, upsert, Result},
    child::Worker,
    texts::{self, t, t_with},
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use session::Session;
pub(crate) use session::{executable, guard, sweep};
use std::{
    collections::HashMap,
    path::Path,
    process::Command,
    sync::Mutex,
    thread::sleep,
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager, WebviewWindow};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    resume: bool,
    start: Option<f64>,
    fullscreen: bool,
    remember: bool,
    subtitle_size: u32,
    subtitle_color: String,
    subtitle_border: String,
    subtitle_back: bool,
    subtitle_style: bool,
    smooth: bool,
    #[serde(default)]
    lossless: bool,
    speed: f64,
    volume: f64,
    sync_percent: Option<u8>,
    #[serde(default)]
    private: bool,
    #[serde(default)]
    discord: bool,
    #[serde(default)]
    discord_hide_paused: bool,
    #[serde(default)]
    announce: bool,
    /// The room's episode that this player follows.
    #[serde(default)]
    room: Option<u64>,
    /// Forward the remaining options to the Lua controls.
    #[serde(flatten)]
    rest: serde_json::Map<String, Value>,
}

#[derive(Deserialize)]
struct Target {
    id: Option<i64>,
    path: Option<String>,
}
impl Target {
    fn resolve(&self, db: &Connection) -> Option<i64> {
        let path = self.path.as_deref().map(Path::new);
        self.id.or_else(|| {
            path.filter(|p| p.is_absolute() && crate::catalog::video(p) && p.is_file())
                .and_then(|p| upsert(db, p, None).ok())
        })
    }
}
#[derive(Deserialize)]
struct Report {
    pos: f64,
    dur: f64,
    #[serde(default)]
    live: bool,
    #[serde(default)]
    paused: bool,
    #[serde(default)]
    elapsed: f64,
    /// Seconds of video that went by, whatever the speed.
    #[serde(default)]
    played: f64,
    #[serde(default)]
    buffering: bool,
    #[serde(default, rename = "hideDiscord")]
    hide_discord: bool,
    ended: bool,
    open: Option<Target>,
    #[serde(default)]
    queue: Vec<Target>,
    choice: Value,
    changed: bool,
    remember: bool,
    forget: bool,
    sub: Option<String>,
    delay: Option<store::Delay>,
    /// A non-object value clears the corresponding mark.
    marks: Option<HashMap<String, Value>>,
    #[serde(default)]
    defects: Vec<Defect>,
    info: Value,
    fullscreen: bool,
    volume: f64,
    speed: f64,
    #[serde(default)]
    fps: bool,
    /// The message to the room that was being written.
    #[serde(default)]
    draft: Option<String>,
}
#[derive(Serialize)]
pub struct Outcome {
    /// Next episode to play before returning to the library.
    pub open: Option<i64>,
    queue: Vec<i64>,
    /// Last reported position after an interruption.
    stopped: Option<f64>,
    #[serde(rename = "hideDiscord")]
    hide_discord: bool,
    fullscreen: bool,
    volume: f64,
    speed: f64,
    fps: bool,
    draft: Option<String>,
}

pub fn inspect(db: &Connection, base: &Path, id: i64) -> Result<()> {
    let path = path_of(db, id)?;
    let sub: Option<String> = db
        .query_row("SELECT sub FROM media WHERE id=?", [id], |r| r.get(0))
        .map_err(err)?;
    if !Path::new(&path).is_file() {
        return Err(absent(db, id)?);
    }
    let session = Session::new(base)?;
    let mut cmd = session.background(&json!({"probe": true}), Path::new(&path))?;
    cmd.args(["--ao=null", "--pause", "--hwdec=no"]);
    if let Some(sub) = sub {
        cmd.arg(format!("--sub-files-append={sub}"));
    }
    let mut child = Worker::spawn(cmd.arg("--").arg(path))?;
    let start = Instant::now();
    while child.try_wait().map_err(err)?.is_none() {
        if start.elapsed() > Duration::from_secs(15) {
            return Err(t("player.slowFile"));
        }
        sleep(Duration::from_millis(20));
    }
    let info: Value = session
        .read("status.json")
        .ok_or_else(|| t("player.noTracks"))?;
    if let Some(dur) = info["duration"].as_f64().filter(|d| *d > 0.) {
        db.execute(
            "UPDATE media SET duration=?1 WHERE id=?2 AND duration=0",
            params![dur, id],
        )
        .map_err(err)?;
    }
    store::store_info(db, id, &info)
}

fn settings(
    e: &store::Episode,
    opts: &Options,
    engine: &Engine,
    smooth: bool,
    remote: bool,
) -> Value {
    let label = if e.season == 0 {
        t_with("label.special", "episode", e.episode)
    } else {
        t_with("label.episode", "season", e.season).replace("{episode}", &e.episode.to_string())
    };
    let video = Path::new(&e.path);
    let folder = video
        .parent()
        .and_then(|p| p.file_name())
        .unwrap_or_default();
    json!({
        "title": e.title, "label": label, "choice": e.choice, "smooth": smooth, "opts": opts,
        "path": e.path, "folder": folder.to_string_lossy(), "remote": remote,
        "delay": e.delay.or(e.shared_delay).unwrap_or(0.), "group": crate::catalog::names::edition(video),
        "marks": e.marks, "found": e.found, "reached": e.reached(), "mpv": engine.mpv, "lossless": engine.generates(), "announce": opts.announce || system::screen_reader(),
        "gpu": display::cards(), "texts": texts::section("player"),
    })
}
fn playback_speed(speed: f64) -> f64 {
    speed.clamp(0.5, 2.)
}

fn arguments(cmd: &mut Command, opts: &Options, smooth: bool, remote: bool) {
    cmd.args([
        "--input-default-bindings=yes",
        "--title=Candyplay",
        "--input-vo-keyboard=yes",
        "--input-cursor=yes",
        "--window-dragging=no",
        "--osd-level=0",
        "--volume-max=100",
        // Keep mpv open while Lua checks whether playback ended early.
        "--keep-open=yes",
        "--idle=yes",
        "--force-window=yes",
        "--screenshot-format=png",
        "--screenshot-png-compression=1",
        "--screenshot-template=%F %wH.%wM.%wS-%#03n",
        "--drag-and-drop=append",
        "--input-media-keys=yes",
    ])
    // Windows shows the title and a thumbnail in its media controls, even on the lock screen.
    .arg(if opts.private {
        "--media-controls=no"
    } else {
        "--media-controls=yes"
    })
    .arg(format!("--volume={}", opts.volume.clamp(0., 100.)))
    .arg(format!("--speed={}", playback_speed(opts.speed)))
    .arg(format!(
        "--sub-font-size={}",
        opts.subtitle_size.clamp(20, 80)
    ))
    .arg(format!("--sub-color={}", hex(&opts.subtitle_color)))
    .arg(format!(
        "--sub-outline-color={}",
        hex(&opts.subtitle_border)
    ));
    if opts.subtitle_back {
        cmd.args([
            "--sub-border-style=background-box",
            "--sub-back-color=#A8000000",
        ]);
    }
    if !opts.subtitle_style {
        cmd.arg("--sub-ass-override=force");
    }
    if remote {
        cmd.args(["--cache=yes", "--demuxer-readahead-secs=60"]);
    }
    if smooth {
        cmd.args(["--video-sync=display-resample", "--interpolation=yes"]);
    }
}

/// The room decides when to start and when to stop.
fn follow_room(cmd: &mut Command, pipe: &str, remote: bool) {
    cmd.arg(format!("--input-ipc-server={pipe}")).args([
        "--pause=yes",
        // Reaching the end isn't a pause that the others have to share.
        "--keep-open-pause=no",
    ]);
    if remote {
        // Everybody waits for whoever runs out of data, so it is better to wait once and for longer.
        cmd.args(["--cache-pause-initial=yes", "--cache-pause-wait=3"]);
    }
}

fn hex(color: &str) -> &str {
    let valid = color.len() == 7
        && color.starts_with('#')
        && color[1..].bytes().all(|b| b.is_ascii_hexdigit());
    if valid {
        color
    } else {
        "#FFFFFF"
    }
}

/// Returns true while a first viewing is past the point where lists count the episode.
fn save_progress(
    db: &Connection,
    id: i64,
    r: &Report,
    private: bool,
    previous: f64,
    percent: u8,
    joined: Option<Joined>,
) -> Result<bool> {
    if private || (r.pos <= 0. && !r.ended) {
        return Ok(false);
    }
    let elapsed = (r.elapsed - previous).max(0.);
    let seen = joined.is_none_or(|j| j.has_seen(r, percent));
    let ended = r.ended && seen;
    // A point that they were taken to isn't where they had got to, and next time it would count as watched.
    let pos = match joined {
        Some(joined) if !seen => r.pos.min(joined.reached(r)),
        _ => r.pos,
    };
    let first = record_progress(db, id, pos.max(0.), r.dur, ended, elapsed)?;
    let passed = r.ended || (r.dur > 0. && r.pos * 100. >= r.dur * f64::from(percent));
    Ok(first && seen && passed)
}
/// In a room, others can take the player to the end of an episode that this person hasn't watched.
#[derive(Clone, Copy)]
struct Joined {
    /// Where this person had got to on their own.
    from: f64,
}
impl Joined {
    fn reached(self, r: &Report) -> f64 {
        self.from + r.played
    }
    /// Half of the way is enough, because skipping the opening or a recap is still watching it.
    fn has_seen(self, r: &Report, percent: u8) -> bool {
        let goal = r.dur * f64::from(percent) / 100.;
        self.reached(r) >= goal / 2.
    }
}

// Candyplay plays one video at a time. The token belongs to one playback,
// even if the same file is opened again while the previous lookup is pending.
static AUTOPLAY: Mutex<Option<(String, Option<i64>)>> = Mutex::new(None);

#[tauri::command]
pub fn update_autoplay(token: String, target: Option<i64>) -> Result<()> {
    *AUTOPLAY.lock().map_err(err)? = Some((token, target));
    Ok(())
}

fn autoplay_target(token: &str) -> Option<Option<i64>> {
    let mut update = AUTOPLAY.lock().ok()?;
    if update.as_ref()?.0 != token {
        return None;
    }
    update.take().map(|(_, target)| target)
}

/// Returns whether mpv exited successfully and leaves the latest status in `report`.
fn watch(
    db: &Connection,
    window: &WebviewWindow,
    id: i64,
    e: &store::Episode,
    opts: &Options,
    engine: &Engine,
    report: &mut Option<Report>,
) -> Result<bool> {
    let video = Path::new(&e.path);
    let smooth = e
        .choice
        .as_ref()
        .and_then(|c| c["smooth"].as_bool())
        .unwrap_or(opts.smooth);
    let remote = remote(video);
    let session = Session::new(&window.state::<crate::Library>().dir())?;
    let mut settings = settings(e, opts, engine, smooth, remote);
    let rooms = window.state::<crate::room::Rooms>();
    let seat = opts.room.and_then(|n| rooms.sit(n));
    if seat.is_none() {
        settings["opts"]["room"] = Value::Null;
    }
    let joined = seat.is_some().then_some(Joined { from: e.position });
    let mut cmd = session.command_for(&engine.mpv, &settings, Some(video))?;
    engine.arguments(&mut cmd);
    scaler::cache(&mut cmd, &window.state::<crate::Library>().dir())?;
    arguments(&mut cmd, opts, smooth, remote);
    if let Some(seat) = &seat {
        follow_room(&mut cmd, &seat.pipe, remote);
    }
    if let Some(sub) = e.sub.as_ref().filter(|s| Path::new(s).is_file()) {
        cmd.arg(format!("--sub-files-append={sub}"));
    }
    if let Ok(pictures) = window.path().picture_dir() {
        cmd.arg(format!(
            "--screenshot-dir={}",
            pictures.join("Candyplay").display()
        ));
    }
    let resumed = (opts.resume && !e.watched && e.position > 0.).then_some(e.position);
    if let Some(start) = opts.start.or(resumed) {
        cmd.arg(format!("--start={start:.3}"));
    }
    // What Discord shows is about this player, or nothing if it is private.
    let _shown = rooms.player();
    let mut player = host::Player::start(window, cmd, video, opts.fullscreen)?;
    #[cfg(windows)]
    let mut presence = discord::Presence::new(e, opts);
    let mut last = Instant::now();
    let mut counted = false;
    let percent = crate::tracking::threshold(opts.sync_percent);
    let mut guide = opts
        .rest
        .get("guideToken")
        .and_then(Value::as_str)
        .filter(|_| !opts.private);
    loop {
        let exit = player.child.try_wait().map_err(err)?;
        if report.is_none() || last.elapsed() > Duration::from_secs(2) || exit.is_some() {
            if let Some(r) = session.read::<Report>("status.json") {
                #[cfg(windows)]
                if let Some(presence) = &mut presence {
                    if exit.is_none() {
                        let party = seat.as_ref().and_then(|_| rooms.party());
                        presence.update(db, &r, party);
                    }
                }
                // Queue the episode once, or again if the user goes back and returns.
                let previous = report.as_ref().map_or(0., |r| r.elapsed);
                let counts = save_progress(db, id, &r, opts.private, previous, percent, joined)?;
                if counts && !counted && !e.unsure {
                    for provider in crate::tracking::PROVIDERS {
                        match provider.record(db, id, percent) {
                            Ok(true) => {
                                let _ = window.emit("tracking-pending", provider);
                            }
                            Err(error) => {
                                let _ = window.emit("tracking-error", (provider, error));
                            }
                            Ok(false) => (),
                        }
                    }
                }
                counted = counts;
                *report = Some(r);
                last = Instant::now();
            }
        }
        if let Some(exit) = exit {
            if !exit.success() {
                let mode = if engine.generates() { ", lossless" } else { "" };
                crate::report::note(&format!("mpv: {exit}{mode}"));
            }
            return Ok(exit.success());
        }
        player.update(&session)?;
        if let Some(target) = guide.and_then(autoplay_target) {
            // A missing result must never interrupt playback.
            let _ = session.write("autoplay.json", &json!({"id":target}));
            guide = None;
        }
        if session.take::<Value>("request.json").is_some() {
            let picked = subtitle_dialog(&e.path).set_parent(window).pick_file();
            session.write("answer.json", &json!({"path": picked}))?;
        }
        sleep(Duration::from_millis(50));
    }
}
pub fn run(db: &Connection, window: WebviewWindow, id: i64, opts: Options) -> Result<Outcome> {
    let e = store::load(db, id, opts.remember)?;
    let video = Path::new(&e.path);
    if !video.is_file() || !video.is_absolute() || !crate::catalog::video(video) {
        return Err(absent(db, id)?);
    }
    let engine = Engine::pick(opts.lossless)?;
    let mut report = None;
    let mut end = watch(db, &window, id, &e, &opts, &engine, &mut report);
    if engine.generates() && !matches!(end, Ok(true)) {
        // A missing report suggests mpv failed before playback started.
        if report.is_none() && video.is_file() {
            let plain = Engine::plain()?;
            end = watch(db, &window, id, &e, &opts, &plain, &mut report);
        }
        // If neither attempt produced a report, the file itself may be unreadable.
        if report.is_some() {
            Engine::distrust();
        }
    }
    let success = end?;
    let Some(r) = report else {
        if !video.is_file() {
            return Err(absent(db, id)?);
        }
        return Err(t("player.notOpened"));
    };
    store::finish(db, id, &e, &r, opts.private)?;
    if !video.is_file() {
        absent(db, id)?;
    }
    Ok(Outcome {
        open: r
            .open
            .as_ref()
            .filter(|_| success)
            .and_then(|t| t.resolve(db)),
        queue: r.queue.iter().filter_map(|t| t.resolve(db)).collect(),
        stopped: (!success).then_some(r.pos),
        hide_discord: r.hide_discord,
        fullscreen: r.fullscreen,
        volume: r.volume,
        speed: r.speed,
        fps: r.fps,
        draft: r.draft.filter(|_| success),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{change, memory, Change};

    #[test]
    fn late_episode_guide_is_only_used_once_by_its_own_player() {
        update_autoplay("first".into(), Some(10)).unwrap();
        assert_eq!(autoplay_target("second"), None);
        assert_eq!(autoplay_target("first"), Some(Some(10)));
        assert_eq!(autoplay_target("first"), None);
        update_autoplay("second".into(), None).unwrap();
        assert_eq!(autoplay_target("second"), Some(None));
    }

    #[test]
    fn private_playback_stays_out_of_the_windows_media_controls() {
        for private in [false, true] {
            let opts: Options = serde_json::from_value(json!({
                "resume": true, "fullscreen": false, "remember": true, "smooth": false,
                "subtitleSize": 50, "subtitleColor": "#ffffff", "subtitleBorder": "#000000",
                "subtitleBack": false, "subtitleStyle": true, "volume": 80, "speed": 1,
                "private": private
            }))
            .unwrap();
            let mut cmd = Command::new("mpv");
            arguments(&mut cmd, &opts, false, false);
            let on = |value: &str| cmd.get_args().any(|a| a == value);
            assert_eq!(on("--media-controls=no"), private);
            assert_eq!(on("--media-controls=yes"), !private);
        }
    }

    #[test]
    fn restored_choices_only_reach_lua_with_the_expected_types() {
        let db = memory();
        let id = upsert(&db, Path::new("D:/Serie - 03.mkv"), None).unwrap();
        let save = |choice: Value, intro: Value, found: Value| {
            db.execute(
                "UPDATE media SET choice=?,intro=?,found=?",
                [choice, intro, found].map(|v| v.to_string()),
            )
            .unwrap();
            store::load(&db, id, true).unwrap()
        };
        let mark = json!({"from": 1, "to": 2.5});
        let good = json!({
            "audio": {"lang": "jpn"}, "sub": {"off": true}, "scale": "fsr", "smooth": true,
            "tune": {"fsr": {"sharpness": 5}}
        });
        let e = save(
            good.clone(),
            mark.clone(),
            json!({"intro": mark, "ending": null}),
        );
        assert_eq!(e.choice, Some(good));
        assert_eq!(e.marks["intro"], mark);
        assert_eq!(e.found, Some(json!({"intro": mark})));
        let e = save(json!({}), json!({"off": true}), json!([]));
        assert!(e.marks.contains_key("intro") && e.found.is_none());
        let e = save(
            json!({"audio": 5, "sub": "x", "scale": {}, "smooth": 1, "tune": {"fsr": 1}}),
            json!({"from": "x", "to": 2}),
            json!({"intro": {"from": 1}}),
        );
        assert_eq!(e.choice, Some(json!({})));
        assert!(e.marks.is_empty());
        assert_eq!(e.found, Some(json!({})));
    }

    #[test]
    fn only_the_first_public_viewing_counts_across_editions() {
        let mut db = memory();
        let a = upsert(&db, Path::new("D:/[A] Serie - 03.mkv"), None).unwrap();
        let b = upsert(&db, Path::new("D:/[B] Serie - 03.mkv"), None).unwrap();
        let mut r: Report = serde_json::from_value(json!({
            "pos":959,"dur":1200,"ended":false,"choice":{},"changed":false,
            "remember":false,"forget":false,"info":{},"fullscreen":false,"volume":80,"speed":1
        }))
        .unwrap();
        assert!(!save_progress(&db, a, &r, false, 0., 80, None).unwrap());
        assert!(save_progress(&db, a, &r, false, 0., 75, None).unwrap());
        assert!(!save_progress(&db, a, &r, false, 0., 100, None).unwrap());
        r.pos = 960.;
        r.elapsed = 3.5;
        assert!(!save_progress(&db, a, &r, true, 0., 80, None).unwrap());
        assert!(save_progress(&db, a, &r, false, 1.5, 80, None).unwrap());
        let seconds: f64 = db
            .query_row("SELECT seconds FROM media WHERE id=?", [a], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(seconds, 2.);
        r.elapsed = 0.;
        let saved = store::load(&db, a, false).unwrap();
        assert_eq!((saved.watched, saved.position), (false, 960.));
        (r.pos, r.ended) = (1199., true);
        assert!(!save_progress(&db, a, &r, true, 0., 80, None).unwrap());
        assert!(!store::load(&db, a, false).unwrap().watched);
        assert!(save_progress(&db, a, &r, false, 0., 100, None).unwrap());
        assert!(!save_progress(&db, a, &r, false, 0., 80, None).unwrap());
        assert!(!save_progress(&db, b, &r, false, 0., 80, None).unwrap());
        change(&mut db, a, Change::Reset).unwrap();
        change(&mut db, a, Change::Watched).unwrap();
        assert!(!save_progress(&db, b, &r, false, 0., 80, None).unwrap());
    }

    #[test]
    fn being_taken_to_the_end_by_the_room_is_not_watching() {
        let db = memory();
        let id = upsert(&db, Path::new("D:/Serie - 03.mkv"), None).unwrap();
        let mut r: Report = serde_json::from_value(json!({
            "pos":1100,"dur":1200,"ended":false,"choice":{},"changed":false,"elapsed":60,"played":60,
            "remember":false,"forget":false,"info":{},"fullscreen":false,"volume":80,"speed":1
        }))
        .unwrap();
        let counts = |r: &Report, from: f64| {
            save_progress(&db, id, r, false, 0., 80, Some(Joined { from })).unwrap()
        };
        assert!(!counts(&r, 0.));
        r.ended = true;
        assert!(!counts(&r, 0.));
        assert!(!store::load(&db, id, false).unwrap().watched);
        // Nor is it the next time, with others or alone: what is left of this evening is a minute.
        let left = store::load(&db, id, false).unwrap().position;
        assert_eq!(left, 60.);
        assert!(!counts(&r, left));
        (r.pos, r.ended) = (left, false);
        assert!(!save_progress(&db, id, &r, false, 0., 80, None).unwrap());
        (r.pos, r.ended) = (1100., true);
        // Most of it had already been seen on their own, or during this evening.
        assert!(counts(&r, 900.));
        assert!(store::load(&db, id, false).unwrap().watched);
        change_back(&db, id);
        // The speed that this person usually plays at isn't the room's, so only the video that went by counts.
        (r.elapsed, r.played, r.speed) = (460., 460., 2.);
        assert!(!counts(&r, 0.));
        r.played = 700.;
        assert!(counts(&r, 0.));
    }
    fn change_back(db: &Connection, id: i64) {
        db.execute("UPDATE media SET watched=0,position=0 WHERE id=?", [id])
            .unwrap();
    }
}

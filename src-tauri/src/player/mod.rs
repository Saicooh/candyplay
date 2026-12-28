//! Reproducción con mpv: qué se le pide y qué se guarda al terminar.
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
pub use discord::check_discord;
pub use display::Screen;
pub use listen::listen;
pub use lossless::{Engine, Lossless};
pub use scaler::{measure, Cost};
pub use store::{defects, remember, Defect};
pub use system::{remote, subtitle_dialog};

use crate::{
    catalog::{absent, err, path_of, progress, upsert, Result},
    child::spawn,
    texts::{self, t, t_with},
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
pub(crate) use session::executable;
use session::Session;
use std::{
    collections::HashMap,
    path::Path,
    process::Command,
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
    /// Usar Lossless Scaling en el modo Fluido, si está instalado.
    #[serde(default)]
    lossless: bool,
    speed: f64,
    volume: f64,
    /// Ver sin dejar rastro en el historial ni mover el punto guardado.
    #[serde(default)]
    private: bool,
    #[serde(default)]
    discord: bool,
    #[serde(default)]
    discord_hide_paused: bool,
    #[serde(default)]
    announce: bool,
    /// Lo demás solo lo usan los controles del reproductor.
    #[serde(flatten)]
    rest: serde_json::Map<String, Value>,
}
/// Un episodio de la biblioteca o un archivo que se soltó sobre el vídeo.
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
    buffering: bool,
    #[serde(default, rename = "hideDiscord")]
    hide_discord: bool,
    ended: bool,
    /// Lo que se abre a continuación.
    open: Option<Target>,
    #[serde(default)]
    queue: Vec<Target>,
    choice: Value,
    changed: bool,
    remember: bool,
    forget: bool,
    sub: Option<String>,
    delay: Option<store::Delay>,
    /// Introducción y créditos que cambiaron. Lo que no es un objeto borra la marca.
    marks: Option<HashMap<String, Value>>,
    #[serde(default)]
    defects: Vec<Defect>,
    info: Value,
    fullscreen: bool,
    volume: f64,
    speed: f64,
    /// Si se estaban mostrando los fotogramas por segundo.
    #[serde(default)]
    fps: bool,
}
#[derive(Serialize)]
pub struct Outcome {
    /// Episodio que se abre sin volver a la biblioteca.
    pub open: Option<i64>,
    /// Lo que queda en la cola, en orden.
    queue: Vec<i64>,
    /// Posición guardada si el reproductor se cerró de forma inesperada.
    stopped: Option<f64>,
    #[serde(rename = "hideDiscord")]
    hide_discord: bool,
    fullscreen: bool,
    volume: f64,
    speed: f64,
    fps: bool,
}

/// Lee las pistas y la duración sin abrir una ventana.
pub fn inspect(db: &Connection, base: &Path, id: i64) -> Result<()> {
    let path = path_of(db, id)?;
    let sub: Option<String> = db
        .query_row("SELECT sub FROM media WHERE id=?", [id], |r| r.get(0))
        .map_err(err)?;
    if !Path::new(&path).is_file() {
        return Err(absent(db, id)?);
    }
    let session = Session::new(base)?;
    let mut cmd = session.command(&json!({"probe": true}))?;
    cmd.args(["--vo=null", "--ao=null", "--pause", "--hwdec=no"]);
    if let Some(sub) = sub {
        cmd.arg(format!("--sub-files-append={sub}"));
    }
    let mut child = spawn(cmd.arg("--").arg(path))?;
    let start = Instant::now();
    while child.try_wait().map_err(err)?.is_none() {
        // Una unidad de red que no responde no debe bloquear la ficha.
        if start.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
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

/// Lo que necesitan los controles además de las preferencias.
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
fn arguments(cmd: &mut Command, opts: &Options, smooth: bool, remote: bool) {
    cmd.args([
        "--input-default-bindings=yes",
        "--title=Candyplay",
        "--input-vo-keyboard=yes",
        "--input-cursor=yes",
        "--window-dragging=no",
        "--osd-level=0",
        "--volume-max=100",
        // El final y los cortes se resuelven en el guion antes de cerrar la ventana.
        "--keep-open=yes",
        "--idle=yes",
        "--force-window=yes",
        "--screenshot-format=png",
        "--screenshot-template=%F %wH.%wM.%wS",
        // Los vídeos que se sueltan sobre el actual pasan a la cola.
        "--drag-and-drop=append",
        // Los botones de los auriculares funcionan aunque la ventana no tenga el foco.
        "--media-controls=yes",
        "--input-media-keys=yes",
    ])
    .arg(format!("--volume={}", opts.volume.clamp(0., 100.)))
    .arg(format!("--speed={}", opts.speed.clamp(0.25, 4.)))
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
/// Solo se aceptan colores #RRGGBB en los argumentos de mpv.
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

fn save_progress(db: &Connection, id: i64, r: &Report, private: bool) -> Result<bool> {
    if private || (r.pos <= 0. && !r.ended) {
        return Ok(false);
    }
    progress(db, id, r.pos.max(0.), r.dur, r.ended)
}

/// Reproduce hasta que se cierra el vídeo. Deja en `report` lo último que contó el guion y dice si mpv terminó bien.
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
    let mut cmd = session.command_for(&engine.mpv, &settings(e, opts, engine, smooth, remote))?;
    engine.arguments(&mut cmd);
    scaler::cache(&mut cmd, &window.state::<crate::Library>().dir())?;
    arguments(&mut cmd, opts, smooth, remote);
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
    let mut player = host::Player::start(window, cmd, video, opts.fullscreen)?;
    #[cfg(windows)]
    let mut presence = discord::Presence::new(e, opts);
    let mut last = Instant::now();
    loop {
        let exit = player.child.try_wait().map_err(err)?;
        if report.is_none() || last.elapsed() > Duration::from_secs(2) || exit.is_some() {
            if let Some(r) = session.read::<Report>("status.json") {
                #[cfg(windows)]
                if let Some(presence) = &mut presence {
                    if exit.is_none() {
                        presence.update(db, &r);
                    }
                }
                if save_progress(db, id, &r, opts.private)? && !e.unsure {
                    for provider in crate::tracking::PROVIDERS {
                        match provider.record(db, id) {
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
                *report = Some(r);
                last = Instant::now();
            }
        }
        if let Some(exit) = exit {
            return Ok(exit.success());
        }
        player.update(&session)?;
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
        // Si no llegó a abrir el vídeo, todavía puede hacerlo sin Lossless Scaling
        if report.is_none() && video.is_file() {
            let plain = Engine::plain()?;
            end = watch(db, &window, id, &e, &opts, &plain, &mut report);
        }
        // Ni «Reintentar» ni el siguiente vuelven a pasar por lo mismo, salvo que el dañado sea el vídeo
        if report.is_some() {
            Engine::distrust();
        }
    }
    let success = end?;
    let Some(r) = report else {
        // El archivo pudo desaparecer mientras se abría.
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{change, memory, Change};

    #[test]
    fn only_the_first_public_end_counts_across_editions() {
        let mut db = memory();
        let a = upsert(&db, Path::new("D:/[A] Serie - 03.mkv"), None).unwrap();
        let b = upsert(&db, Path::new("D:/[B] Serie - 03.mkv"), None).unwrap();
        let mut r: Report = serde_json::from_value(json!({
            "pos":1199,"dur":1200,"ended":false,"choice":{},"changed":false,
            "remember":false,"forget":false,"info":{},"fullscreen":false,"volume":80,"speed":1
        }))
        .unwrap();
        assert!(!save_progress(&db, a, &r, false).unwrap());
        r.ended = true;
        assert!(!save_progress(&db, a, &r, true).unwrap());
        assert!(!store::load(&db, a, false).unwrap().watched);
        assert!(save_progress(&db, a, &r, false).unwrap());
        assert!(!save_progress(&db, a, &r, false).unwrap());
        assert!(!save_progress(&db, b, &r, false).unwrap());
        change(&mut db, a, Change::Reset).unwrap();
        change(&mut db, a, Change::Watched).unwrap();
        assert!(!save_progress(&db, b, &r, false).unwrap());
    }
}

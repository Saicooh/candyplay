use crate::{
    catalog::{err, Result},
    texts::t,
};
use serde_json::{json, Value};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

const SCRIPT: &[(&str, &str)] = &[
    ("comfort.lua", include_str!("lua/comfort.lua")),
    ("actions.lua", include_str!("lua/actions.lua")),
    ("bar.lua", include_str!("lua/bar.lua")),
    ("base.lua", include_str!("lua/base.lua")),
    ("cards.lua", include_str!("lua/cards.lua")),
    ("chat.lua", include_str!("lua/chat.lua")),
    ("dialogue.lua", include_str!("lua/dialogue.lua")),
    ("draw.lua", include_str!("lua/draw.lua")),
    ("emoji.lua", include_str!("lua/emoji.lua")),
    ("episode.lua", include_str!("lua/episode.lua")),
    ("floats.lua", include_str!("lua/floats.lua")),
    ("image.lua", include_str!("lua/image.lua")),
    ("input.lua", include_str!("lua/input.lua")),
    ("main.lua", include_str!("lua/main.lua")),
    ("lossless.lua", include_str!("lua/lossless.lua")),
    ("marks.lua", include_str!("lua/marks.lua")),
    ("measure.lua", include_str!("lua/measure.lua")),
    ("fps.lua", include_str!("lua/fps.lua")),
    ("icons.lua", include_str!("lua/icons.lua")),
    ("models.lua", include_str!("lua/models.lua")),
    ("panel_lines.lua", include_str!("lua/panel_lines.lua")),
    ("panel_list.lua", include_str!("lua/panel_list.lua")),
    ("panel_marks.lua", include_str!("lua/panel_marks.lua")),
    ("panel_room.lua", include_str!("lua/panel_room.lua")),
    ("panel_scale.lua", include_str!("lua/panel_scale.lua")),
    ("panel_speed.lua", include_str!("lua/panel_speed.lua")),
    ("panel_tune.lua", include_str!("lua/panel_tune.lua")),
    ("panels.lua", include_str!("lua/panels.lua")),
    ("people.lua", include_str!("lua/people.lua")),
    ("player.lua", include_str!("lua/player.lua")),
    ("room.lua", include_str!("lua/room.lua")),
    ("room_screen.lua", include_str!("lua/room_screen.lua")),
    ("scaler.lua", include_str!("lua/scaler.lua")),
    ("screen.lua", include_str!("lua/screen.lua")),
    ("speech.lua", include_str!("lua/speech.lua")),
    ("state.lua", include_str!("lua/state.lua")),
    ("theme.lua", include_str!("lua/theme.lua")),
    ("thumbs.lua", include_str!("lua/thumbs.lua")),
    ("timeline.lua", include_str!("lua/timeline.lua")),
    ("tracks.lua", include_str!("lua/tracks.lua")),
    ("transcript.lua", include_str!("lua/transcript.lua")),
    ("tune.lua", include_str!("lua/tune.lua")),
    ("widgets.lua", include_str!("lua/widgets.lua")),
    ("window.lua", include_str!("lua/window.lua")),
];

pub fn executable() -> Result<PathBuf> {
    bundled().ok_or_else(|| t("player.noMpv"))
}
/// The custom mpv build writes receta.txt beside the executable as a build stamp.
pub fn generates(mpv: &Path) -> bool {
    mpv.with_file_name("receta.txt").is_file()
}
fn bundled() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let beside = exe.parent()?.join("mpv/mpv.exe");
    if beside.is_file() {
        return Some(beside);
    }
    if !exe.ancestors().any(|p| p.ends_with("target")) {
        return None;
    }
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.tools/mpv/mpv.exe");
    Some(tools).filter(|p| p.is_file())
}

/// Video and subtitle formats FFmpeg may open. The rest include playlists.
const FORMATS: &str = "--demuxer-lavf-o-append=format_whitelist=\
    matroska,mov,avi,mpegts,mpeg,mpegvideo,m4v,h264,hevc,flv,asf,ogg,wav,flac,mp3,aac,ac3,\
    srt,ass,webvtt,microdvd,vobsub,sup,subviewer,subviewer1,sami,realtext,lrc,scc,mpl2,jacosub,\
    pjs,vplayer,aqtitle,stl,mpsub,lavfi";

/// Options that keep a library file from opening anything else.
///
/// mpv recognises formats by content. A text file named ".mkv" or ".srt" can list a path on
/// someone else's server, and Windows would send the user's credentials there.
///
/// Windows media controls are off too: only the player publishes the title, and never in private.
pub fn guard(video: Option<&Path>) -> Vec<&'static str> {
    let mut start = [0; 4];
    let matroska = video
        .and_then(|p| fs::File::open(p).ok())
        .is_some_and(|mut f| f.read_exact(&mut start).is_ok())
        && start == [0x1A, 0x45, 0xDF, 0xA3];
    vec![
        "--ytdl=no",
        "--cover-art-auto=no",
        "--sub-demuxer=lavf",
        "--media-controls=no",
        FORMATS,
        // Matroska chapters can continue in another file of the same folder.
        if matroska {
            "--access-references=yes"
        } else {
            "--access-references=no"
        },
    ]
}

pub struct Session(PathBuf);
impl Session {
    pub fn new(base: &Path) -> Result<Self> {
        let dir = base.join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).map_err(err)?;
        let session = Self(dir);
        let script = session.0.join("candy");
        fs::create_dir(&script).map_err(err)?;
        for (name, text) in SCRIPT {
            fs::write(script.join(name), text).map_err(err)?;
        }
        Ok(session)
    }
    pub fn portrait(&self, index: usize, data: &[u8]) -> bool {
        fs::write(self.0.join(format!("cast-{index}.bgra")), data).is_ok()
    }
    pub fn read<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_slice(&fs::read(self.0.join(name)).ok()?).ok()
    }
    pub fn size(&self, name: &str) -> u64 {
        fs::metadata(self.0.join(name)).map_or(0, |m| m.len())
    }
    pub fn take_capture(&self) -> Option<Vec<u8>> {
        let data = self.bytes("capture.png", 128 * 1024 * 1024);
        // Discard the full frame before encoding a thumbnail or opening the clipboard.
        let _ = fs::remove_file(self.0.join("capture.png"));
        data
    }
    pub fn bytes(&self, name: &str, limit: u64) -> Option<Vec<u8>> {
        let mut data = vec![];
        let file = fs::File::open(self.0.join(name)).ok()?;
        file.take(limit).read_to_end(&mut data).ok()?;
        Some(data)
    }

    pub fn write(&self, name: &str, data: &Value) -> Result<()> {
        fs::write(self.0.join(name), data.to_string()).map_err(err)
    }
    /// Windows mpv can otherwise show its idle window after decoding the last sample.
    pub fn background(&self, settings: &Value, video: &Path) -> Result<Command> {
        let mut cmd = self.command_for(&executable()?, settings, Some(video))?;
        cmd.args([
            "--no-idle",
            "--keep-open=no",
            "--force-window=no",
            "--vo=null",
            "--no-input-media-keys",
        ]);
        Ok(cmd)
    }
    /// Episode lists can exceed the size limit for an environment variable.
    pub fn command_for(
        &self,
        mpv: &Path,
        settings: &Value,
        video: Option<&Path>,
    ) -> Result<Command> {
        let guard = guard(video);
        // The scripts start their own mpv for previews and subtitles.
        let mut settings = settings.clone();
        settings["guard"] = json!(guard);
        self.write("session.json", &settings)?;
        let mut cmd = Command::new(mpv);
        cmd.current_dir(&self.0)
            .args([
                "--no-config",
                "--load-scripts=no",
                "--no-osc",
                "--no-terminal",
                "--script=candy",
                "--sub-auto=exact",
            ])
            .args(guard);
        Ok(cmd)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::child::Worker;

    fn folder() -> PathBuf {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        dir
    }
    /// One second of silence. mpv opens it even when the name ends in ".mkv".
    fn sound() -> Vec<u8> {
        let mut wav = b"RIFF\xa4\x3e\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        wav.extend(b"\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x80\x3e\0\0");
        wav.resize(44 + 16000, 0);
        wav
    }
    #[test]
    fn live_reports_seek_speed_pause_and_final_checkpoint() {
        use crate::player::{
            ipc::{Channel, Event},
            Report,
        };
        use std::time::{Duration, Instant};
        if executable().is_err() {
            return;
        }
        let dir = folder();
        let video = dir.join("test.mkv");
        fs::write(&video, sound()).unwrap();
        let session = Session::new(&dir).unwrap();
        let mut cmd=session.background(&json!({
            "ipc":true,"path":video,"label":"1","title":"Test","smooth":false,
            "opts":{"queue":[],"remember":true,"keys":{},"controls":[],"episodes":[],
            "accent":"#ff79a6","size":100,"scale":"off","thumbs":"off","audio":"jpn","subs":"spa","hide":3,"seek":10}
        }),&video).unwrap();
        cmd.args(["--ao=null", "--pause", "--log-file=run.log"]);
        let mut pipe = Channel::attach(&mut cmd).unwrap();
        let mut child = Worker::spawn(cmd.arg("--").arg(&video)).unwrap();
        drop(cmd);
        let wait = |pipe: &mut Channel, check: fn(&Report) -> bool| {
            let start = Instant::now();
            loop {
                for event in pipe.receive().unwrap() {
                    if let Event::Status(r) = event {
                        if check(&r) {
                            return;
                        }
                    }
                }
                assert!(
                    start.elapsed() < Duration::from_secs(5),
                    "{}",
                    String::from_utf8_lossy(&session.bytes("run.log", 1 << 16).unwrap_or_default())
                        .lines()
                        .filter(|s| s.contains("candy]"))
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait(&mut pipe, |r| r.paused && r.dur > 0.);
        // Room requests and player reports share this handle, including when paused.
        pipe.send_message(json!({"command":["get_property","pause"],"request_id":73}))
            .unwrap();
        pipe.send(json!(["script-message", "candy-ask", "test"]))
            .unwrap();
        let start = Instant::now();
        let (mut reply, mut asked) = (false, false);
        while !(reply && asked) {
            for event in pipe.receive().unwrap() {
                if let Event::Room(message) = event {
                    reply |= message["request_id"] == 73 && message["data"] == true;
                    asked |= message["args"][0] == "candy-ask" && message["args"][1] == "test";
                }
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "reply={reply} ask={asked}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        pipe.send(json!(["set_property", "speed", 1.25])).unwrap();
        pipe.send(json!(["seek", 0.4, "absolute+exact"])).unwrap();
        wait(&mut pipe, |r| r.speed == 1.25 && r.pos >= 0.35);
        assert!(session.read::<Report>("status.json").is_none());
        pipe.send(json!(["set_property", "pause", false])).unwrap();
        wait(&mut pipe, |r| !r.paused);
        pipe.send(json!(["quit"])).unwrap();
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(session.read::<Report>("status.json").unwrap().pos >= 0.35);
        drop(session);
        fs::remove_dir_all(dir).unwrap();
    }
    /// Returns the log and the track types that Candyplay reads from the file.
    fn open(dir: &Path, video: &Path) -> (String, Vec<String>) {
        let session = Session::new(dir).unwrap();
        let mut cmd = session.background(&json!({"probe": true}), video).unwrap();
        crate::player::sidecars::add(&mut cmd, video, None);
        cmd.args(["--ao=null", "--pause", "--log-file=run.log", "--"]);
        let mut worker = Worker::spawn(cmd.arg(video)).unwrap();
        let start = std::time::Instant::now();
        while worker.try_wait().unwrap().is_none() {
            assert!(start.elapsed().as_secs() < 15, "{}", video.display());
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let info: Value = session.read("status.json").unwrap_or_default();
        let kinds = info["tracks"].as_array().cloned().unwrap_or_default();
        (
            String::from_utf8_lossy(&session.bytes("run.log", 1 << 24).unwrap()).into(),
            kinds
                .iter()
                .map(|t| t["type"].as_str().unwrap().into())
                .collect(),
        )
    }

    #[test]
    fn a_library_file_never_opens_another() {
        if executable().is_err() {
            return;
        }
        let dir = folder();
        let other = dir.join("ajeno.ts");
        fs::write(&other, [0x47; 9400]).unwrap();
        let other = other.display();
        let segments =
            format!("#EXTM3U\n#EXT-X-TARGETDURATION:9\n#EXTINF:9,\n{other}\n#EXT-X-ENDLIST\n");
        fs::write(dir.join("lista.m3u8"), &segments).unwrap();
        for (kind, text) in [
            ("m3u", format!("#EXTM3U\n{other}\n")),
            (
                "pls",
                format!("[playlist]\nFile1={other}\nNumberOfEntries=1\n"),
            ),
            ("asx", format!("[Reference]\nRef1={other}\n")),
            ("edl", format!("# mpv EDL v0\n{other}\n")),
            (
                "cue",
                format!("FILE \"{other}\" WAVE\n  TRACK 01 AUDIO\n    INDEX 01 00:00:00\n"),
            ),
            ("concat", "ffconcat version 1.0\nfile 'lista.m3u8'\n".into()),
            ("hls", segments.clone()),
        ] {
            let video = dir.join(format!("{kind}.mkv"));
            fs::write(&video, &text).unwrap();
            let (log, tracks) = open(&dir, &video);
            assert!(!log.contains("ajeno"), "{kind}: {log}");
            assert!(tracks.is_empty(), "{kind}");

            // The same text can sit beside a normal video as its subtitles or cover.
            fs::write(&video, sound()).unwrap();
            for beside in ["srt", "ass", "jpg"] {
                fs::write(dir.join(format!("{kind}.{beside}")), &text).unwrap();
            }
            let (log, tracks) = open(&dir, &video);
            assert!(!log.contains("ajeno"), "{kind}: {log}");
            assert_eq!(tracks, ["audio"], "{kind}");
        }

        let video = dir.join("normal.mkv");
        fs::write(&video, sound()).unwrap();
        fs::write(
            dir.join("normal.srt"),
            "1\n00:00:00,000 --> 00:00:01,000\nHola\n",
        )
        .unwrap();
        assert_eq!(open(&dir, &video).1, ["audio", "sub"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn loads_only_matching_subtitles_in_subfolders() {
        let dir = folder();
        let video = dir.join("Example - 01.mkv");
        fs::write(&video, sound()).unwrap();
        let subs = dir.join("Subs");
        fs::create_dir(&subs).unwrap();
        for name in [
            "Example.01.es.srt",
            "Example - 01.eng.srt",
            "Example - 010.srt",
            "Example - 02.es.srt",
            "Example - 01.5.srt",
        ] {
            fs::write(subs.join(name), "1\n00:00:00,000 --> 00:00:01,000\nHola\n").unwrap();
        }
        assert_eq!(open(&dir, &video).1, ["audio", "sub", "sub"]);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn matroska_files_keep_their_linked_chapters() {
        let dir = folder();
        let (video, text) = (dir.join("a.mkv"), dir.join("b.mkv"));
        fs::write(&video, b"\x1a\x45\xdf\xa3...").unwrap();
        fs::write(&text, b"#EXTM3U").unwrap();
        assert_eq!(guard(Some(&video)).last(), Some(&"--access-references=yes"));
        for other in [Some(text.as_path()), Some(Path::new("no existe.mkv")), None] {
            assert_eq!(guard(other).last(), Some(&"--access-references=no"));
            assert!(guard(other).contains(&"--media-controls=no"));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn interrupted_sessions_are_removed_without_touching_anything_else() {
        let dir = folder();
        let (recent, old) = (Session::new(&dir).unwrap(), Session::new(&dir).unwrap());
        let hour = std::time::Duration::from_secs(3600);
        let age = |path: &Path| {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
            let mut options = fs::OpenOptions::new();
            options.write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
            let folder = options.open(path).unwrap();
            folder
                .set_modified(std::time::SystemTime::now() - hour)
                .unwrap();
        };
        let covers = dir.join("covers");
        let other = dir.join(uuid::Uuid::new_v4().to_string());
        for folder in [&covers, &other] {
            fs::create_dir(folder).unwrap();
            age(folder);
        }
        age(&old.0);
        sweep(&dir);
        assert!(!old.0.exists());
        for kept in [&recent.0, &covers, &other] {
            assert!(kept.exists());
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

/// Closing the window during playback skips `Drop` and leaves the title and position on disk.
pub fn sweep(base: &Path) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let session = path
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|s| uuid::Uuid::try_parse(s).is_ok());
        if !session || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        if path.extension().is_some_and(|e| e == "old") {
            let _ = fs::remove_dir_all(path);
            continue;
        }
        // Another window may have just created this one and not started mpv yet.
        let recent = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().is_ok_and(|t| t.as_secs() < 60));
        // Windows does not rename the folder a running mpv works in.
        let old = path.with_extension("old");
        if !recent && path.join("candy").is_dir() && fs::rename(&path, &old).is_ok() {
            let _ = fs::remove_dir_all(old);
        }
    }
}

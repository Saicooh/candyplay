use crate::{
    catalog::{err, Result},
    texts::t,
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const SCRIPT: &[(&str, &str)] = &[
    ("actions.lua", include_str!("lua/actions.lua")),
    ("bar.lua", include_str!("lua/bar.lua")),
    ("base.lua", include_str!("lua/base.lua")),
    ("cards.lua", include_str!("lua/cards.lua")),
    ("dialogue.lua", include_str!("lua/dialogue.lua")),
    ("draw.lua", include_str!("lua/draw.lua")),
    ("episode.lua", include_str!("lua/episode.lua")),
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
    ("panel_scale.lua", include_str!("lua/panel_scale.lua")),
    ("panel_speed.lua", include_str!("lua/panel_speed.lua")),
    ("panel_tune.lua", include_str!("lua/panel_tune.lua")),
    ("panels.lua", include_str!("lua/panels.lua")),
    ("player.lua", include_str!("lua/player.lua")),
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
    pub fn read<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_slice(&fs::read(self.0.join(name)).ok()?).ok()
    }
    pub fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        fs::read(self.0.join(name)).ok()
    }

    pub fn take<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        let message = self.read(name)?;
        let _ = fs::remove_file(self.0.join(name));
        Some(message)
    }
    pub fn write(&self, name: &str, data: &Value) -> Result<()> {
        fs::write(self.0.join(name), data.to_string()).map_err(err)
    }
    pub fn command(&self, settings: &Value) -> Result<Command> {
        self.command_for(&executable()?, settings)
    }
    /// Windows mpv can otherwise show its idle window after decoding the last sample.
    pub fn background(&self, settings: &Value) -> Result<Command> {
        let mut cmd = self.command(settings)?;
        cmd.args([
            "--no-idle",
            "--keep-open=no",
            "--force-window=no",
            "--vo=null",
            "--no-media-controls",
            "--no-input-media-keys",
        ]);
        Ok(cmd)
    }
    /// Episode lists can exceed the size limit for an environment variable.
    pub fn command_for(&self, mpv: &Path, settings: &Value) -> Result<Command> {
        self.write("session.json", settings)?;
        let mut cmd = Command::new(mpv);
        cmd.current_dir(&self.0).args([
            "--no-config",
            "--load-scripts=no",
            "--no-osc",
            "--no-terminal",
            "--script=candy",
            "--sub-auto=exact",
        ]);
        Ok(cmd)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

use super::{display, lossless::Engine, session::Session};
use crate::{
    catalog::{err, Result},
    child::spawn,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    io::Read,
    path::Path,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

/// Shader sources and licenses
///
/// - [ArtCNN 1.6.2](https://github.com/Artoriuz/ArtCNN) (MIT)
/// - [AMD FSR 1.1 for mpv](https://gist.github.com/agyild/82219c545228d70c5604f865ce0b0ce5)
///   (MIT, December 2, 2026)
/// - [NVIDIA Image Scaling 1.0.3 for mpv](https://gist.github.com/agyild/7e8951915b2bf24526a9343d951db214)
///   (MIT)
/// - [Snapdragon GSR 1 for mpv](https://gist.github.com/agyild/7715b6b1f38427839d58f80884902cab)
///   (BSD-3-Clause)
/// - [Anime4K 4.0.1](https://github.com/bloc97/Anime4K) (MIT with two public domain files)
///
/// NVScaler and SGSR use `DYNAMIC` sharpness to avoid recompiling on each adjustment.
///
/// `build.rs` lists filenames and byte lengths in the order they appear in `PACKED`.
const SHADERS: &[(&str, usize)] = include!(concat!(env!("OUT_DIR"), "/shaders.rs"));
const PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shaders.br"));

pub fn cache(cmd: &mut Command, base: &Path) -> Result<()> {
    let dir = base.join("shaders");
    fs::create_dir_all(dir.join("cache")).map_err(err)?;
    let mut all = vec![];
    brotli::Decompressor::new(PACKED, 1 << 16)
        .read_to_end(&mut all)
        .map_err(err)?;
    let mut rest = all.as_slice();
    for (name, size) in SHADERS {
        let (text, next) = rest.split_at(*size);
        rest = next;
        let file = dir.join(name);
        let saved = fs::read(&file).ok();
        if saved.as_deref() == Some(text) {
            continue;
        }
        // Adding a new shader leaves existing cache entries valid.
        if saved.is_some() {
            let _ = fs::remove_file(dir.join("ready.json"));
        }
        fs::write(file, text).map_err(err)?;
    }
    cmd.arg(format!(
        "--gpu-shader-cache-dir={}",
        dir.join("cache").display()
    ));
    Ok(())
}

#[derive(Serialize)]
pub struct Cost {
    mode: &'static str,
    ms: Option<f64>,
}
#[derive(Deserialize)]
struct Measured {
    ms: f64,
}
/// Benchmark with the playback build of mpv so it can reuse the compiled shaders.
pub fn measure(
    base: &Path,
    engine: &Engine,
    height: u32,
    stop: &AtomicBool,
    progress: &dyn Fn(usize, usize),
) -> Result<Vec<Cost>> {
    const MODES: [&str; 3] = ["off", "lines", "sharp"];
    let mut costs = vec![];
    for (i, mode) in MODES.into_iter().enumerate() {
        progress(i, MODES.len());
        let session = Session::new(base)?;
        let settings = json!({"measure": mode, "gpu": display::cards(), "mpv": engine.mpv});
        let mut cmd = session.command_for(&engine.mpv, &settings, None)?;
        cache(&mut cmd, base)?;
        cmd.args([
            "--ao=null",
            "--no-border",
            "--focus-on=never",
            "--show-in-taskbar=no",
            "--geometry=640x360+20000+20000",
            "--",
        ])
        .arg(format!(
            "av://lavfi:testsrc2=size={}x{height}:rate=24",
            height * 16 / 9
        ));
        let mut child = spawn(&mut cmd)?;
        let start = Instant::now();
        while child.try_wait().map_err(err)?.is_none() {
            let cancelled = stop.load(Ordering::Relaxed);
            if cancelled || start.elapsed() > Duration::from_secs(150) {
                let _ = child.kill();
                let _ = child.wait();
                if cancelled {
                    return Ok(vec![]);
                }
                break;
            }
            sleep(Duration::from_millis(40));
        }
        let ms = session.read::<Measured>("status.json").map(|m| m.ms);
        costs.push(Cost { mode, ms });
    }
    progress(MODES.len(), MODES.len());
    Ok(costs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_scalers_are_prepared_again() {
        let base = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let dir = base.join("shaders");
        let (file, ready) = (dir.join("FSR.glsl"), dir.join("ready.json"));
        let run = || cache(&mut Command::new("mpv"), &base).unwrap();
        run();
        let text = fs::read(&file).unwrap();
        fs::write(&ready, "{}").unwrap();
        run();
        assert!(ready.exists());
        fs::write(&file, vec![b' '; text.len()]).unwrap();
        run();
        assert!(!ready.exists());
        assert_eq!(fs::read(&file).unwrap(), text);
        fs::write(&ready, "{}").unwrap();
        fs::remove_file(&file).unwrap();
        run();
        assert!(ready.exists());
        fs::remove_dir_all(base).unwrap();
    }
}

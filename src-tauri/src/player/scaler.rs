//! Modelos de escalado. Los controles los aplican y aquí se dejan los archivos y se mide lo que tardan.
use super::{display, lossless::Engine, session::Session};
use crate::catalog::{err, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    path::Path,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

/// ArtCNN 1.6.2, con licencia MIT: https://github.com/Artoriuz/ArtCNN
const MODELS: &[(&str, &str)] = &[
    (
        "ArtCNN_C4F16.glsl",
        include_str!("shaders/ArtCNN_C4F16.glsl"),
    ),
    (
        "ArtCNN_C4F16_DS.glsl",
        include_str!("shaders/ArtCNN_C4F16_DS.glsl"),
    ),
];
/// Deja los modelos junto a la caché de lo que ya se ha compilado, que mpv comparte entre sesiones.
pub fn cache(cmd: &mut Command, base: &Path) -> Result<()> {
    let dir = base.join("shaders");
    fs::create_dir_all(dir.join("cache")).map_err(err)?;
    for (name, text) in MODELS {
        let file = dir.join(name);
        if fs::metadata(&file).map_or(true, |m| m.len() != text.len() as u64) {
            fs::write(file, text).map_err(err)?;
        }
    }
    cmd.arg(format!(
        "--gpu-shader-cache-dir={}",
        dir.join("cache").display()
    ));
    Ok(())
}

/// Milisegundos de tarjeta gráfica por imagen. Sin valor si el modelo no funciona en este equipo.
#[derive(Serialize)]
pub struct Cost {
    mode: &'static str,
    ms: Option<f64>,
}
#[derive(Deserialize)]
struct Measured {
    ms: f64,
}
/// Prueba cada modelo con un vídeo sintético, en una ventana que no se ve.
/// Los modelos quedan preparados para el mpv que se mida, así que tiene que ser el que luego reproduce.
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
        let mut cmd = session.command_for(&engine.mpv, &settings)?;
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
        let mut child = cmd.spawn().map_err(err)?;
        let start = Instant::now();
        while child.try_wait().map_err(err)?.is_none() {
            let cancelled = stop.load(Ordering::Relaxed);
            // Compilar un modelo por primera vez puede llevar un minuto en un equipo lento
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

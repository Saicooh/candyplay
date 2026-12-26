//! Sonido de un tramo de vídeo, sin abrir una ventana.
use super::session::Session;
use crate::{
    catalog::{err, Result},
    child::spawn,
};
use serde_json::json;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

/// Muestras mono de `from` a `to`, en segundos. Prefiere la pista original, común a más versiones.
pub fn listen(
    base: &Path,
    video: &Path,
    from: f64,
    to: f64,
    rate: u32,
    stop: &AtomicBool,
) -> Result<Vec<i16>> {
    const FILE: &str = "sound.raw";
    let session = Session::new(base)?;
    let mut cmd = session.command(&json!({"mute": true}))?;
    cmd.args([
        "--ao=pcm",
        "--ao-pcm-waveheader=no",
        "--audio-channels=mono",
        "--audio-format=s16",
        "--untimed",
        "--vid=no",
        "--sid=no",
        "--hr-seek=yes",
        "--alang=ja,jpn",
        "--priority=belownormal",
    ])
    .arg(format!("--ao-pcm-file={FILE}"))
    .arg(format!("--audio-samplerate={rate}"))
    .arg(format!("--start={from:.3}"))
    .arg(format!("--end={to:.3}"));
    let mut child = spawn(cmd.arg("--").arg(video))?;
    let start = Instant::now();
    while child.try_wait().map_err(err)?.is_none() {
        // Una carpeta de red lenta tiene margen, pero no todo el del mundo
        if stop.load(Ordering::Relaxed) || start.elapsed() > Duration::from_secs(180) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Se interrumpió la lectura del sonido.".into());
        }
        sleep(Duration::from_millis(15));
    }
    let bytes = session
        .bytes(FILE)
        .ok_or("No se pudo leer el sonido del archivo.")?;
    Ok(bytes
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect())
}

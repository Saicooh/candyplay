//! Un fotograma sin subtítulos por archivo y punto seguro de reproducción.
use crate::{
    artwork::id_for,
    catalog::{err, video, Result},
    player, with_db, Library,
};
use std::{
    fs,
    path::Path,
    process::Command,
    sync::Mutex,
    thread::sleep,
    time::{Duration, Instant},
};
use tauri::State;
static DECODER: Mutex<()> = Mutex::new(());

fn seek(duration: f64, position: f64, watched: bool, reveal: bool) -> Option<u64> {
    let limit = if duration > 0. { duration * 0.21 } else { 45. };
    if watched || reveal {
        return Some(limit.min(240.) as u64);
    }
    if position <= 0. {
        return None;
    }
    // Un salto estable, siempre anterior al último minuto reproducido.
    Some(
        [240, 120, 60, 30, 15, 6, 2, 0]
            .into_iter()
            .find(|&n| n as f64 <= limit.min(position * 0.75))
            .unwrap_or_default(),
    )
}
fn extract(path: &Path, dir: &Path, at: u64) -> Result<String> {
    let meta = path.metadata().map_err(err)?;
    let key = id_for((path, meta.len(), meta.modified().ok(), at));
    let name = format!("{key}.jpg");
    let dest = dir.join(&name);
    if dest.is_file() {
        return Ok(name);
    }
    fs::create_dir_all(dir).map_err(err)?;
    let tmp = dir.join(format!("{}.jpg", uuid::Uuid::new_v4()));
    let mut cmd = Command::new(player::executable()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.args([
        "--no-config",
        "--no-terminal",
        // Sin consola mpv activa el perfil de ventana de Windows y espera al terminar.
        "--no-idle",
        "--keep-open=no",
        "--force-window=no",
        "--load-scripts=no",
        "--no-osc",
        "--audio=no",
        "--sub=no",
        "--sub-auto=no",
        "--hwdec=no",
        "--vd-lavc-threads=2",
        "--demuxer-readahead-secs=0",
        "--frames=1",
        "--vf=lavfi=[scale=960:-2:out_range=full,format=yuvj420p]",
        "--ovc=mjpeg",
        "--of=image2",
    ])
    .arg(format!("--start={at}"))
    .arg(format!("--o={}", tmp.display()))
    .arg("--")
    .arg(path);
    let mut job = cmd.spawn().map_err(err)?;
    let start = Instant::now();
    let ok = loop {
        match job.try_wait() {
            Ok(Some(code)) => break code.success(),
            Ok(None) if start.elapsed() < Duration::from_secs(12) => {
                sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = job.kill();
                let _ = job.wait();
                break false;
            }
        }
    };
    if ok
        && tmp
            .metadata()
            .is_ok_and(|m| m.len() > 256 && m.len() < 12_000_000)
        && fs::rename(&tmp, dest).is_ok()
    {
        return Ok(name);
    }
    let _ = fs::remove_file(tmp);
    Err("No hay miniatura disponible.".into())
}
#[tauri::command]
pub async fn episode_frame(
    state: State<'_, Library>,
    id: i64,
    mode: String,
    reveal: bool,
) -> Result<Option<String>> {
    let dir = state.dir().join("frames");
    let playing = state.playing.clone();
    with_db(&state, move |db| {
        if !matches!(mode.as_str(), "always" | "local") {
            return Ok(None);
        }
        let _guard = DECODER.lock().map_err(err)?;
        if playing.load(std::sync::atomic::Ordering::Acquire) {
            return Ok(None);
        }
        let (file, duration, position, watched): (String, f64, f64, bool) = db
            .query_row(
                "SELECT path,duration,position,watched FROM media WHERE id=? AND missing=0",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(err)?;
        let path = Path::new(&file);
        if !path.is_absolute() || !video(path) || (mode != "always" && player::remote(path)) {
            return Ok(None);
        }
        let Some(at) = seek(duration, position, watched, reveal) else {
            return Ok(None);
        };
        extract(path, &dir, at)
            .or_else(|e| {
                if at > 0 {
                    extract(path, &dir, 0)
                } else {
                    Err(e)
                }
            })
            .map(Some)
    })
    .await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn avoid_spoilers() {
        assert_eq!(seek(1440., 0., false, false), None);
        assert_eq!(seek(1440., 0., false, true), Some(240));
        for pos in [0.1, 5., 30., 64., 800.] {
            assert!((seek(1440., pos, false, false).unwrap() as f64) < pos);
        }
    }
    #[test]
    #[ignore = "Requiere un vídeo de prueba local"]
    fn real_frame() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let source = std::env::var("CANDYPLAY_TEST_VIDEO").unwrap();
        let path = Path::new(&source);
        let name = extract(path, &dir, 2).unwrap();
        assert_eq!(extract(path, &dir, 2).unwrap(), name);
        assert!(fs::read(dir.join(name))
            .unwrap()
            .starts_with(&[0xff, 0xd8, 0xff]));
        let _ = fs::remove_dir_all(dir);
    }
}

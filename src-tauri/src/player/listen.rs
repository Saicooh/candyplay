use super::session::Session;
use crate::{
    catalog::{err, Result},
    child::Worker,
    texts::t,
};
use serde_json::json;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    thread::sleep,
    time::{Duration, Instant},
};

/// Decode mono PCM between two timestamps in seconds. Prefer Japanese audio across editions.
pub fn listen(
    base: &Path,
    video: &Path,
    from: f64,
    to: f64,
    rate: u32,
    stop: &AtomicBool,
) -> Result<Vec<i16>> {
    const FILE: &str = "sound.raw";
    if stop.load(Ordering::Relaxed) {
        return Err(t("player.soundStopped"));
    }
    if !video.is_file() {
        return Err(t("scan.videoGone"));
    }
    let session = Session::new(base)?;
    let mut cmd = session.background(&json!({"mute": true}), video)?;
    cmd.args([
        "--ao=pcm",
        "--ao-pcm-waveheader=no",
        "--audio-channels=mono",
        "--audio-format=s16",
        "--untimed",
        "--vid=no",
        "--sid=no",
        "--sub-auto=no",
        "--hr-seek=yes",
        "--alang=ja,jpn",
        "--priority=belownormal",
    ])
    .arg(format!("--ao-pcm-file={FILE}"))
    .arg(format!("--audio-samplerate={rate}"))
    .arg(format!("--start={from:.3}"))
    .arg(format!("--end={to:.3}"));
    // A broken file can report a different length. Leave room for twice the requested samples.
    let limit = ((to - from).max(0.) + 5.) as u64 * u64::from(rate) * 4;
    let mut child = Worker::spawn(cmd.arg("--").arg(video))?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(err)? {
            break status;
        }
        if stop.load(Ordering::Relaxed) || start.elapsed() > Duration::from_secs(180) {
            return Err(t("player.soundStopped"));
        }
        if session.size(FILE) > limit {
            return Err(t("player.noSound"));
        }
        sleep(Duration::from_millis(15));
    };
    if !status.success() {
        return Err(t("player.noSound"));
    }
    let bytes = session
        .bytes(FILE, limit)
        .filter(|data| data.len() >= 2)
        .ok_or_else(|| t("player.noSound"))?;
    Ok(bytes
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn audio_decoder_exits_after_the_sample() {
        if crate::player::executable().is_err() {
            return;
        }
        let base = std::env::temp_dir();
        let path = base.join(format!("{}.wav", uuid::Uuid::new_v4()));
        let stop = AtomicBool::new(false);
        assert!(listen(&base, &path, 0., 1., 8000, &stop).is_err());

        // Two seconds of mono silence at 8 kHz, signed 16-bit PCM.
        let mut wav = b"RIFF".to_vec();
        wav.extend(32036u32.to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes()); // PCM
        wav.extend(1u16.to_le_bytes()); // Channels
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(32000u32.to_le_bytes());
        wav.resize(32044, 0);
        std::fs::write(&path, wav).unwrap();
        let (done, wait) = std::sync::mpsc::channel();
        let result = std::thread::scope(|scope| {
            let decoder = scope.spawn(|| {
                let pcm = listen(&base, &path, 0., 1., 8000, &stop);
                let _ = done.send(());
                pcm
            });
            if wait.recv_timeout(Duration::from_secs(8)).is_err() {
                stop.store(true, Ordering::Relaxed);
            }
            decoder.join().unwrap()
        });
        let _ = std::fs::remove_file(path);
        assert!(result.unwrap().len().abs_diff(8000) <= 1);
    }
}

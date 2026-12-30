//! Episode images for the activity: the catalog's still or, if allowed, a frame of the video.
use super::{ipc, Episode};
use crate::{
    artwork::{episode_still, id_for, upload_frame},
    frames,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        mpsc::{channel, Receiver, TryRecvError},
        Arc, LazyLock, Mutex, Weak,
    },
    thread,
    time::{Duration, Instant},
};

/// The frame is a fifth of the way in, past most openings.
pub(super) const POINT: f64 = 0.2;
const RETRY: Duration = Duration::from_secs(5 * 60);
/// Every host keeps the frames for at least a day.
const KEEP: Duration = Duration::from_secs(12 * 60 * 60);
type Found = HashMap<String, (String, Instant)>;
static FOUND: LazyLock<Mutex<Found>> = LazyLock::new(Mutex::default);

struct Job {
    key: String,
    titles: Vec<String>,
    number: Option<(i64, i64)>,
    video: Option<PathBuf>,
    frames: PathBuf,
    at: u64,
    wanted: Weak<()>,
}

pub(super) struct Thumbs {
    frames: PathBuf,
    upload: bool,
    found: Option<String>,
    pending: Option<Receiver<Option<String>>>,
    retry: Option<Instant>,
    /// Dropped when the activity is hidden, so nothing is uploaded afterwards.
    wanted: Arc<()>,
}

impl Thumbs {
    pub fn new(frames: PathBuf, upload: bool) -> Self {
        Self {
            frames,
            upload,
            found: None,
            pending: None,
            retry: None,
            wanted: Arc::new(()),
        }
    }

    pub fn stop(&mut self) {
        self.pending = None;
        self.wanted = Arc::new(());
    }

    pub fn image(&mut self, e: &Episode, titles: &[String], duration: f64) -> Option<String> {
        if self.found.is_some() {
            return self.found.clone();
        }
        if let Some(pending) = &self.pending {
            match pending.try_recv() {
                Ok(Some(url)) => self.found = Some(url),
                Err(TryRecvError::Empty) => return None,
                _ => self.retry = Some(Instant::now() + RETRY),
            }
            self.pending = None;
            return self.found.clone();
        }
        // Nothing leaves the computer while Discord is closed.
        if duration <= 0. || !ipc::connected() || self.retry.is_some_and(|at| Instant::now() < at) {
            return None;
        }
        let job = self.job(e, titles, duration);
        let (tx, rx) = channel();
        self.pending = Some(rx);
        thread::spawn(move || {
            let _ = tx.send(job.run());
        });
        None
    }

    fn job(&self, e: &Episode, titles: &[String], duration: f64) -> Job {
        Job {
            key: id_for((&e.path, e.season, e.episode, titles, self.upload)),
            titles: titles.to_vec(),
            number: number(e),
            video: self.upload.then(|| PathBuf::from(&e.path)),
            frames: self.frames.clone(),
            at: (duration * POINT).max(1.) as u64,
            wanted: Arc::downgrade(&self.wanted),
        }
    }
}

/// Extras such as openings have a kind and no number that a catalog would know.
fn number(e: &Episode) -> Option<(i64, i64)> {
    (e.kind.is_empty() && e.season > 0 && e.episode > 0).then_some((e.season, e.episode))
}

impl Job {
    fn run(&self) -> Option<String> {
        if let Some((url, at)) = FOUND.lock().ok()?.get(&self.key) {
            if at.elapsed() < KEEP {
                return Some(url.clone());
            }
        }
        let still = self
            .number
            .and_then(|(season, episode)| episode_still(&self.titles, season, episode));
        let url = self.resolve(still, |path| {
            let frame = frame(path, &self.frames, self.at)?;
            upload_frame(&frame, || self.wanted.strong_count() > 0)
        })?;
        if let Ok(mut found) = FOUND.lock() {
            found.retain(|_, (_, at)| at.elapsed() < KEEP);
            found.insert(self.key.clone(), (url.clone(), Instant::now()));
        }
        Some(url)
    }

    fn resolve(
        &self,
        still: Option<String>,
        upload: impl FnOnce(&Path) -> Option<String>,
    ) -> Option<String> {
        still.or_else(|| self.video.as_deref().and_then(upload))
    }
}

/// A small copy without anything else from the file.
fn frame(video: &Path, dir: &Path, at: u64) -> Option<Vec<u8>> {
    let file = frames::still(video, dir, at).ok()?;
    let mut jpeg = std::io::Cursor::new(Vec::new());
    image::open(file)
        .ok()?
        .thumbnail(512, 512)
        .to_rgb8()
        .write_to(&mut jpeg, image::ImageFormat::Jpeg)
        .ok()?;
    Some(jpeg.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog, player::store};

    #[test]
    fn thumbnails_alone_never_provide_a_video_to_the_uploader() {
        let db = catalog::memory();
        let id = catalog::upsert(&db, Path::new("D:/Serie S01E01.mkv"), None).unwrap();
        let e = store::load(&db, id, false).unwrap();
        let titles = vec![e.title.clone()];
        let catalog = Thumbs::new(PathBuf::new(), false).job(&e, &titles, 1440.);
        let allowed = Thumbs::new(PathBuf::new(), true).job(&e, &titles, 1440.);
        assert_eq!(catalog.resolve(None, |_| panic!("unexpected upload")), None);
        assert_eq!(
            allowed
                .resolve(Some("still".into()), |_| panic!("unexpected upload"))
                .as_deref(),
            Some("still")
        );
        assert_eq!(
            allowed
                .resolve(None, |path| {
                    assert_eq!(path, Path::new(&e.path));
                    Some("frame".into())
                })
                .as_deref(),
            Some("frame")
        );
        assert_ne!(catalog.key, allowed.key);
    }

    #[test]
    fn only_numbered_episodes_are_looked_up() {
        let db = catalog::memory();
        let load = |path: &str| {
            let id = catalog::upsert(&db, Path::new(path), None).unwrap();
            store::load(&db, id, false).unwrap()
        };
        assert_eq!(number(&load("D:/Serie S02E07.mkv")), Some((2, 7)));
        assert_eq!(number(&load("D:/Serie/Serie S00E01 - OVA 1.mkv")), None);
    }

    #[test]
    #[ignore = "needs mpv and a video in CANDYPLAY_TEST_VIDEO"]
    fn real_frame_is_small() {
        let clip = PathBuf::from(std::env::var("CANDYPLAY_TEST_VIDEO").unwrap());
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let jpeg = frame(&clip, &dir, 2).unwrap();
        let size = image::load_from_memory(&jpeg).unwrap();
        println!("{} bytes, {}x{}", jpeg.len(), size.width(), size.height());
        assert_eq!(size.width(), 512);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

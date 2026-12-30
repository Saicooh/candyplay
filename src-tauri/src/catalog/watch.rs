//! One OS subscription per opted-in folder. Collapse a burst into one scan,
//! and wait for two identical inventories before importing a copy in progress.
use super::{err, names::video, rows, Result};
use crate::{with_db, Library};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use rusqlite::Connection;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant, SystemTime},
};
use tauri::{Emitter, Manager, State};

#[tauri::command]
pub async fn watch_folder(
    state: State<'_, Library>,
    id: i64,
    enabled: bool,
    since: Option<i64>,
) -> Result<super::Snapshot> {
    with_db(&state, move |db| {
        db.execute(
            "UPDATE folders SET watching=?1 WHERE id=?2",
            rusqlite::params![enabled, id],
        )
        .map_err(err)?;
        super::snapshot_since(db, since)
    })
    .await
}

type Inventory = Vec<(PathBuf, u64, Option<SystemTime>)>;
fn inventory(root: &Path, deep: bool) -> Option<Inventory> {
    let (files, partial) = super::scan::videos(root, deep)?;
    if partial {
        return None;
    }
    let mut result = Vec::new();
    for path in files {
        let info = path.metadata().ok()?;
        result.push((path, info.len(), info.modified().ok()));
    }
    result.sort_unstable();
    Some(result)
}

struct FolderWatch {
    root: PathBuf,
    deep: bool,
    subscription: Option<RecommendedWatcher>,
    dirty: Arc<AtomicBool>,
    sample: Option<Inventory>,
    due: Instant,
    retry: Instant,
}
impl FolderWatch {
    fn new(root: PathBuf, deep: bool) -> Self {
        let now = Instant::now();
        Self {
            root,
            deep,
            subscription: None,
            dirty: Arc::new(AtomicBool::new(true)),
            sample: None,
            due: now,
            retry: now,
        }
    }
    fn subscribe(&mut self) -> notify::Result<()> {
        let dirty = self.dirty.clone();
        let mut watcher =
            notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
                if result.map_or(true, |event| match event.kind {
                    EventKind::Access(_) => false,
                    EventKind::Modify(notify::event::ModifyKind::Data(_)) => {
                        event.paths.iter().any(|p| video(p))
                    }
                    _ => true,
                }) {
                    dirty.store(true, Ordering::Release);
                }
            })?;
        watcher.watch(
            &self.root,
            if self.deep {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            },
        )?;
        self.subscription = Some(watcher);
        Ok(())
    }
    fn ready(&mut self, now: Instant, online: bool) -> bool {
        if now >= self.retry {
            self.retry = now + Duration::from_secs(30);
            if !self.root.is_dir() {
                self.subscription = None;
                self.sample = None;
                self.due = self.retry;
                self.dirty.store(false, Ordering::Release);
                return online;
            }
            if self.subscription.is_none() {
                // Some network drives do not provide change notifications. Retry
                // periodically and use the same stable scan in the meantime.
                let _ = self.subscribe();
                self.dirty.store(true, Ordering::Release);
            }
        }
        if self.dirty.swap(false, Ordering::AcqRel) {
            self.sample = None;
            self.due = now + Duration::from_secs(2);
        }
        if now < self.due {
            return false;
        }
        self.due = now + Duration::from_secs(2);
        let Some(next) = inventory(&self.root, self.deep) else {
            self.subscription = None;
            self.sample = None;
            self.due = self.retry;
            return online && !self.root.is_dir();
        };
        if self.sample.as_ref() != Some(&next) {
            self.sample = Some(next);
            return false;
        }
        self.sample = None;
        self.due = now + Duration::from_secs(300);
        true
    }
}
fn check(db: &mut Connection, watchers: &mut HashMap<i64, FolderWatch>) -> Result<bool> {
    let folders = rows(
        db,
        "SELECT id,path,deep,online FROM folders WHERE watching=1",
        [],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                PathBuf::from(r.get::<_, String>(1)?),
                r.get::<_, bool>(2)?,
                r.get::<_, bool>(3)?,
            ))
        },
    )?;
    watchers.retain(|id, w| {
        folders
            .iter()
            .any(|(i, path, deep, _)| i == id && w.root == *path && w.deep == *deep)
    });
    let before = db.total_changes();
    for (id, path, deep, online) in folders {
        let w = watchers
            .entry(id)
            .or_insert_with(|| FolderWatch::new(path, deep));
        if w.ready(Instant::now(), online) {
            if let Err(e) = super::scan::scan_if_watched(db, &w.root, id, deep) {
                crate::report::note(&e);
                w.dirty.store(true, Ordering::Release);
            }
        }
    }
    Ok(before != db.total_changes())
}

pub fn start(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut watchers = HashMap::new();
        let library = app.state::<Library>();
        let mut next_check = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(if watchers.is_empty() { 5 } else { 1 }));
            if library.closed() {
                watchers.clear();
                continue;
            }
            let now = Instant::now();
            if now < next_check
                && !watchers.values().any(|w: &FolderWatch| {
                    w.dirty.load(Ordering::Acquire) || now >= w.due || now >= w.retry
                })
            {
                continue;
            }
            next_check = now + Duration::from_secs(5);
            if let Ok(mut db) = super::connect(&library.file) {
                if matches!(check(&mut db, &mut watchers), Ok(true)) {
                    let _ = app.emit("folders-changed", ());
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_watcher_sees_a_new_video_in_a_nested_folder() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let nested = root.join("Demo");
        std::fs::create_dir_all(&nested).unwrap();
        let mut watcher = FolderWatch::new(root.clone(), true);
        watcher.subscribe().unwrap();
        watcher.dirty.store(false, Ordering::Release);
        let file = nested.join("Demo - 01.mkv");
        std::fs::write(&file, [0u8]).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !watcher.dirty.load(Ordering::Acquire) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
        }
        let changed = watcher.dirty.load(Ordering::Acquire);
        drop(watcher);
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(nested).unwrap();
        std::fs::remove_dir(root).unwrap();
        assert!(changed);
    }
    #[test]
    fn waits_for_copy_and_never_restores_forgotten_folders() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        let mut db = crate::catalog::memory();
        crate::catalog::scan(&mut db, &root, Some(true), &mut vec![]).unwrap();
        db.execute("UPDATE folders SET watching=1", []).unwrap();
        let mut w = FolderWatch::new(root.clone(), true);
        let file = root.join("Serie - 01.mkv");
        std::fs::write(&file, [1]).unwrap();
        let now = Instant::now();
        w.retry = now + Duration::from_secs(60);
        for tick in [0, 3, 6] {
            if tick == 6 {
                std::fs::write(&file, [1, 2]).unwrap();
            }
            assert!(!w.ready(now + Duration::from_secs(tick), true));
        }
        assert!(w.ready(now + Duration::from_secs(9), true));
        crate::catalog::scan::scan_if_watched(&mut db, &root, 1, true).unwrap();
        assert_eq!(crate::catalog::snapshot(&db).unwrap().items.len(), 1);
        crate::catalog::forget(&mut db, 1).unwrap();
        crate::catalog::scan::scan_if_watched(&mut db, &root, 1, true).unwrap();
        assert!(crate::catalog::snapshot(&db).unwrap().folders.is_empty());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}

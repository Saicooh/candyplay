//! Automatic copies of the library, and the checks that run before opening it.
use crate::{
    catalog::{self, err, Result},
    report,
    texts::t,
};
use rusqlite::{Connection, ErrorCode, OpenFlags};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HOUR: i64 = 3_600_000;
/// Shorter than a day, so opening Candyplay at about the same time still makes a copy.
const DAILY: i64 = 20 * HOUR;
const WEEK: i64 = 7 * 24 * HOUR;

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A later Candyplay changed the library in a way this one does not understand.
    Newer,
    Damaged,
    /// The file is gone, but its copies are still there.
    Missing,
    /// A lock or a full disk. The file may be fine.
    Failed,
}
#[derive(Serialize, Clone, Debug)]
pub struct Trouble {
    pub kind: Kind,
    error: String,
}
impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "library {:?}: {}", self.kind, self.error)
    }
}
impl Trouble {
    fn new(kind: Kind, error: impl std::fmt::Display) -> Self {
        let error = error.to_string();
        Self { kind, error }
    }
}

struct Saved {
    path: PathBuf,
    created: i64,
    /// Made the first time a version opened the library, before it changed anything.
    update: bool,
    version: String,
}
impl Saved {
    fn read(path: PathBuf) -> Option<Self> {
        let name = path.file_stem()?.to_str()?;
        if path.extension()? != "sqlite" {
            return None;
        }
        let mut parts = name.strip_prefix("library-")?.splitn(3, '-');
        let created = parts.next()?.parse().ok()?;
        let update = match parts.next()? {
            "update" => true,
            "day" => false,
            _ => return None,
        };
        let version = parts.next()?.into();
        Some(Self {
            path,
            created,
            update,
            version,
        })
    }
    fn name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into()
    }
}

#[derive(Serialize, Debug)]
pub struct Copy {
    name: String,
    pub created: i64,
    update: bool,
    version: String,
    episodes: i64,
    watched: i64,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}
/// Newest first.
fn saved(dir: &Path) -> Vec<Saved> {
    let mut list: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| Saved::read(entry.ok()?.path()))
        .collect();
    list.sort_by_key(|c| std::cmp::Reverse(c.created));
    list
}

/// Four recent days, one copy from each of the three weeks before them, and three updates.
fn surplus(list: &[Saved]) -> Vec<&Saved> {
    let (updates, days): (Vec<_>, Vec<_>) = list.iter().partition(|c| c.update);
    let mut weeks = vec![];
    let older = days.into_iter().skip(4).filter(|c| {
        let week = c.created / WEEK;
        let spare = weeks.len() == 3 || weeks.contains(&week);
        if !spare {
            weeks.push(week);
        }
        spare
    });
    older.chain(updates.into_iter().skip(3)).collect()
}
fn tidy(dir: &Path) {
    for copy in surplus(&saved(dir)) {
        let _ = fs::remove_file(&copy.path);
    }
    let old = |path: &Path| {
        let changed = fs::metadata(path).and_then(|m| m.modified()).ok();
        changed
            .and_then(|at| at.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(3600))
    };
    // An interrupted copy leaves its unfinished file behind.
    for path in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = path.path();
        if path.extension().is_some_and(|e| e == "part") && old(&path) {
            let _ = fs::remove_file(path);
        }
    }
}

fn save(db: &Connection, dir: &Path, update: bool) -> Result<()> {
    // An empty library would only push out copies worth keeping.
    let used: bool = db
        .query_row("SELECT EXISTS(SELECT 1 FROM media)", [], |r| r.get(0))
        .map_err(err)?;
    if !used {
        return Ok(());
    }
    fs::create_dir_all(dir).map_err(err)?;
    let part = dir.join(format!("{}.part", uuid::Uuid::new_v4()));
    let kind = if update { "update" } else { "day" };
    let name = format!("library-{}-{kind}-{VERSION}.sqlite", now());
    // The copy includes changes still in the WAL file and can be made while the library is in use.
    let done = db
        .execute("VACUUM INTO ?", [part.to_string_lossy()])
        .map_err(err)
        .and_then(|_| fs::rename(&part, dir.join(name)).map_err(err));
    if done.is_err() {
        let _ = fs::remove_file(part);
    } else {
        tidy(dir);
    }
    done
}

/// Copies the library if the last copy is from another day.
pub fn daily(file: &Path, dir: &Path) -> Result<()> {
    let recent = |c: &Saved| (now() - c.created).abs() < DAILY;
    if !file.is_file() || saved(dir).first().is_some_and(recent) {
        return Ok(());
    }
    save(&catalog::connect(file)?, dir, false)
}

fn examine(db: &Connection) -> rusqlite::Result<Option<String>> {
    // Reading the schema first reports a file that is not a database at all.
    db.query_row("SELECT COUNT(*) FROM sqlite_schema", [], |_| Ok(()))?;
    let found: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    Ok((found != "ok").then_some(found))
}
fn broken(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
    )
}

/// Prepares the library, or explains why Candyplay must not touch it.
pub fn open(file: &Path, dir: &Path) -> std::result::Result<(), Trouble> {
    let failed = |e: String| Trouble::new(Kind::Failed, e);
    // SQLite treats an empty file as a new library.
    let there = file.try_exists().map_err(err).map_err(failed)?
        && fs::metadata(file).is_ok_and(|m| m.len() > 0);
    if !there && !saved(dir).is_empty() {
        return Err(Trouble::new(Kind::Missing, ""));
    }
    let db = catalog::open(file).map_err(failed)?;
    if there {
        let kind = |e: &rusqlite::Error| {
            if broken(e) {
                Kind::Damaged
            } else {
                Kind::Failed
            }
        };
        match examine(&db) {
            Err(e) => return Err(Trouble::new(kind(&e), e)),
            Ok(Some(found)) => return Err(Trouble::new(Kind::Damaged, found)),
            Ok(None) => (),
        }
        if catalog::newer(&db).map_err(failed)? {
            return Err(Trouble::new(Kind::Newer, ""));
        }
        let known = saved(dir).iter().any(|c| c.version == VERSION);
        let blank = !db.table_exists(None, "media").unwrap_or(false);
        if !known && !blank {
            // A full disk must not keep the library closed.
            if let Err(error) = save(&db, dir, true) {
                report::note(&error);
            }
        }
    }
    catalog::init(&db).map_err(failed)
}

/// Copies that open correctly, newest first.
pub fn list(dir: &Path) -> Vec<Copy> {
    let read = |c: Saved| {
        let db = Connection::open_with_flags(&c.path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        if catalog::newer(&db).ok()? {
            return None;
        }
        let count = "SELECT COUNT(*),COALESCE(SUM(watched),0) FROM media";
        let (episodes, watched) = db
            .query_row(count, [], |r| Ok((r.get(0)?, r.get(1)?)))
            .ok()?;
        Some(Copy {
            name: c.name(),
            created: c.created,
            update: c.update,
            version: c.version,
            episodes,
            watched,
        })
    };
    saved(dir).into_iter().filter_map(read).collect()
}
pub fn find(dir: &Path, name: &str) -> Result<PathBuf> {
    saved(dir)
        .into_iter()
        .find(|c| c.name() == name)
        .map(|c| c.path)
        .ok_or_else(|| t("library.copyGone"))
}

fn beside(file: &Path, suffix: &str) -> PathBuf {
    let mut path = file.as_os_str().to_owned();
    path.push(suffix);
    path.into()
}
/// Moves the library out of the way without deleting it.
fn set_aside(file: &Path, dir: &Path) -> Result<()> {
    let to = dir.join(format!("damaged-{}.sqlite", now()));
    let mut moved: Vec<(PathBuf, PathBuf)> = vec![];
    // SQLite would replay an old WAL file into the restored library, so it goes first.
    for suffix in ["-wal", "-shm", ""] {
        let (from, to) = (beside(file, suffix), beside(&to, suffix));
        if !from.exists() {
            continue;
        }
        if let Err(error) = fs::rename(&from, &to) {
            for (from, to) in moved.iter().rev() {
                let _ = fs::rename(to, from);
            }
            return Err(format!("{} ({error})", t("library.inUse")));
        }
        moved.push((from, to));
    }
    Ok(())
}
/// Replaces the library with a copy, or with an empty one.
pub fn recover(file: &Path, dir: &Path, name: Option<&str>) -> Result<()> {
    fs::create_dir_all(dir).map_err(err)?;
    let part = dir.join(format!("{}.part", uuid::Uuid::new_v4()));
    let ready = || -> Result<()> {
        if let Some(name) = name {
            fs::copy(find(dir, name)?, &part).map_err(err)?;
            let sound = catalog::open(&part).is_ok_and(|db| matches!(examine(&db), Ok(None)));
            if !sound {
                return Err(t("library.copyDamaged"));
            }
        }
        set_aside(file, dir)?;
        match name {
            Some(_) => fs::rename(&part, file).map_err(err),
            None => catalog::init(&catalog::open(file)?),
        }
    };
    let done = ready();
    let _ = fs::remove_file(part);
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{snapshot, upsert};

    struct Place(PathBuf);
    impl Place {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
        fn file(&self) -> PathBuf {
            self.0.join("library.sqlite")
        }
        fn copies(&self) -> PathBuf {
            self.0.join("backups")
        }
        fn open(&self) -> std::result::Result<(), Trouble> {
            open(&self.file(), &self.copies())
        }
        fn add(&self, name: &str) {
            let db = catalog::connect(&self.file()).unwrap();
            upsert(&db, Path::new(name), None).unwrap();
        }
        fn episodes(&self) -> usize {
            let db = catalog::connect(&self.file()).unwrap();
            snapshot(&db).unwrap().items.len()
        }
        fn kind(&self) -> Kind {
            self.open().unwrap_err().kind
        }
        fn aside(&self) -> usize {
            let names = fs::read_dir(self.copies()).unwrap().flatten();
            names
                .filter(|f| f.file_name().to_string_lossy().starts_with("damaged-"))
                .count()
        }
    }
    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn copy(created: i64, update: bool) -> Saved {
        Saved {
            path: PathBuf::new(),
            created,
            update,
            version: String::new(),
        }
    }

    #[test]
    fn each_version_copies_the_library_before_using_it() {
        let place = Place::new();
        place.open().unwrap();
        assert!(list(&place.copies()).is_empty());
        place.add("D:/Serie - 01.mkv");
        // Versions up to 0.7.0 leave no schema number, and early ones lack some columns.
        let db = catalog::open(&place.file()).unwrap();
        db.execute_batch("PRAGMA user_version=0; ALTER TABLE media DROP COLUMN found;")
            .unwrap();
        drop(db);
        place.open().unwrap();
        place.open().unwrap();
        let copies = list(&place.copies());
        assert_eq!(copies.len(), 1);
        assert!(copies[0].update && copies[0].version == VERSION);
        assert_eq!((copies[0].episodes, copies[0].watched), (1, 0));
        let kept = catalog::open(&find(&place.copies(), &copies[0].name).unwrap()).unwrap();
        let found = "SELECT COUNT(*) FROM pragma_table_info('media') WHERE name='found'";
        let columns: i64 = kept.query_row(found, [], |r| r.get(0)).unwrap();
        assert_eq!(columns, 0);
        // The copy is recent, so today does not need another one.
        daily(&place.file(), &place.copies()).unwrap();
        assert_eq!(saved(&place.copies()).len(), 1);
    }

    #[test]
    fn a_daily_copy_includes_changes_that_are_still_in_the_wal() {
        let place = Place::new();
        place.open().unwrap();
        let open = catalog::connect(&place.file()).unwrap();
        upsert(&open, Path::new("D:/Serie - 01.mkv"), None).unwrap();
        assert!(beside(&place.file(), "-wal").exists());
        daily(&place.file(), &place.copies()).unwrap();
        let copies = list(&place.copies());
        assert_eq!((copies.len(), copies[0].episodes), (1, 1));
        assert!(!copies[0].update);
    }

    #[test]
    fn a_damaged_library_comes_back_from_its_copy() {
        let place = Place::new();
        place.open().unwrap();
        for n in 1..=40 {
            place.add(&format!("D:/Serie - {n:02}.mkv"));
        }
        daily(&place.file(), &place.copies()).unwrap();
        let name = list(&place.copies())[0].name.clone();
        place.add("D:/Serie - 41.mkv");
        let whole = fs::read(place.file()).unwrap();

        let mut torn = whole.clone();
        let middle = torn.len() / 4..torn.len() * 3 / 4;
        torn[middle].fill(0xA5);
        for bytes in [torn, b"no es una base de datos".repeat(400)] {
            fs::write(place.file(), &bytes).unwrap();
            assert_eq!(place.kind(), Kind::Damaged);
            assert_eq!(fs::read(place.file()).unwrap(), bytes);
            let before = place.aside();
            recover(&place.file(), &place.copies(), Some(&name)).unwrap();
            place.open().unwrap();
            assert_eq!(place.episodes(), 40);
            assert_eq!(place.aside(), before + 1);
        }

        // A damaged copy never replaces the library.
        let path = find(&place.copies(), &name).unwrap();
        fs::write(path, b"roto").unwrap();
        assert!(list(&place.copies()).is_empty());
        assert!(recover(&place.file(), &place.copies(), Some(&name)).is_err());
        assert!(recover(&place.file(), &place.copies(), Some("../library.sqlite")).is_err());
        assert_eq!(place.episodes(), 40);
        recover(&place.file(), &place.copies(), None).unwrap();
        assert_eq!(place.episodes(), 0);
    }

    #[test]
    fn a_missing_library_is_not_replaced_without_asking() {
        let place = Place::new();
        place.open().unwrap();
        place.add("D:/Serie - 01.mkv");
        daily(&place.file(), &place.copies()).unwrap();
        fs::remove_file(place.file()).unwrap();
        assert_eq!(place.kind(), Kind::Missing);
        daily(&place.file(), &place.copies()).unwrap();
        assert!(!place.file().exists());
        let name = list(&place.copies())[0].name.clone();
        recover(&place.file(), &place.copies(), Some(&name)).unwrap();
        place.open().unwrap();
        assert_eq!(place.episodes(), 1);
    }

    #[test]
    fn a_newer_library_is_left_as_it_is() {
        let place = Place::new();
        place.open().unwrap();
        place.add("D:/Serie - 01.mkv");
        let db = catalog::open(&place.file()).unwrap();
        db.pragma_update(None, "user_version", 999).unwrap();
        drop(db);
        assert_eq!(place.kind(), Kind::Newer);
        // An older window that was already open must stop writing too.
        assert!(catalog::connect(&place.file()).is_err());
        assert!(!place.copies().exists());
    }

    #[test]
    fn old_copies_are_spread_over_several_weeks() {
        let day = WEEK / 7;
        let start = 2900 * WEEK;
        let mut kept: Vec<Saved> = vec![];
        for n in 0..120 {
            kept.insert(0, copy(start + n * day, false));
            let extra: Vec<_> = surplus(&kept).iter().map(|c| c.created).collect();
            kept.retain(|c| !extra.contains(&c.created));
            assert!(kept.len() <= 7);
        }
        let ages: Vec<_> = kept
            .iter()
            .map(|c| 119 - (c.created - start) / day)
            .collect();
        assert_eq!(ages[..4], [0, 1, 2, 3]);
        assert_eq!(ages.len(), 7);
        assert!((14..=28).contains(&ages[6]), "{ages:?}");
        let updates: Vec<_> = (0..5).rev().map(|n| copy(n, true)).collect();
        assert_eq!(surplus(&updates).len(), 2);
    }
}

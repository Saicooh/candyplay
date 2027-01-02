use super::{err, rows, Result};
use crate::texts::t;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use std::{collections::HashMap, path::Path};

/// Raise this only when an older Candyplay could damage or misread the library.
/// Versions up to 0.7.0 do not check it.
const SCHEMA: i64 = 2;

fn schema(db: &Connection) -> Result<i64> {
    db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(err)
}
pub fn newer(db: &Connection) -> Result<bool> {
    Ok(schema(db)? > SCHEMA)
}
/// Opens the file without checking which version wrote it.
pub fn open(file: &Path) -> Result<Connection> {
    let db = Connection::open(file).map_err(err)?;
    db.pragma_update(None, "foreign_keys", true).map_err(err)?;
    db.busy_timeout(std::time::Duration::from_secs(10))
        .map_err(err)?;
    Ok(db)
}
pub fn connect(file: &Path) -> Result<Connection> {
    let db = open(file)?;
    // Another window can update the library while this one stays open.
    if newer(&db)? {
        return Err(t("library.newer"));
    }
    Ok(db)
}
pub fn init(db: &Connection) -> Result<()> {
    if newer(db)? {
        return Err(t("library.newer"));
    }
    db.execute_batch("PRAGMA journal_mode=WAL;").map_err(err)?;
    let tx = db.unchecked_transaction().map_err(err)?;
    let db = &*tx;
    db.execute_batch("
    CREATE TABLE IF NOT EXISTS folders(id INTEGER PRIMARY KEY, path TEXT UNIQUE COLLATE NOCASE, online INTEGER NOT NULL DEFAULT 1);
    CREATE TABLE IF NOT EXISTS media(
        id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL COLLATE NOCASE, folder INTEGER,
        title TEXT NOT NULL, season INTEGER NOT NULL, episode INTEGER NOT NULL,
        position REAL NOT NULL DEFAULT 0, duration REAL NOT NULL DEFAULT 0,
        watched INTEGER NOT NULL DEFAULT 0, played INTEGER NOT NULL DEFAULT 0,
        missing INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX IF NOT EXISTS by_folder ON media(folder);
    CREATE INDEX IF NOT EXISTS by_episode ON media(title COLLATE NOCASE, season, episode);
    CREATE TABLE IF NOT EXISTS scenes(
        id INTEGER PRIMARY KEY, media INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
        at REAL NOT NULL, thumbnail BLOB NOT NULL, note TEXT NOT NULL DEFAULT ''
    );
    CREATE TABLE IF NOT EXISTS watch_days(
        day TEXT NOT NULL, media INTEGER NOT NULL REFERENCES media(id) ON DELETE CASCADE,
        seconds REAL NOT NULL, PRIMARY KEY(day,media)
    );
    -- Collections and watch orders, as JSON.
    CREATE TABLE IF NOT EXISTS shelves(name TEXT PRIMARY KEY, data TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS tracks(title TEXT PRIMARY KEY, choice TEXT NOT NULL);
    -- Series settings can outlive the last file in the series.
    CREATE TABLE IF NOT EXISTS series(title TEXT PRIMARY KEY COLLATE NOCASE, paused INTEGER NOT NULL DEFAULT 0, cover TEXT);
    CREATE TABLE IF NOT EXISTS seasons(title TEXT COLLATE NOCASE, season INTEGER, total INTEGER NOT NULL, PRIMARY KEY(title,season));
    CREATE TABLE IF NOT EXISTS artwork(title TEXT COLLATE NOCASE, season INTEGER, data TEXT NOT NULL,
        updated INTEGER NOT NULL DEFAULT (unixepoch()), pinned INTEGER NOT NULL, PRIMARY KEY(title,season));
    CREATE TABLE IF NOT EXISTS mal_pending(account INTEGER, title TEXT COLLATE NOCASE, season INTEGER, episode INTEGER,
        PRIMARY KEY(account,title,season,episode));
    CREATE TABLE IF NOT EXISTS anilist_pending(account INTEGER, title TEXT COLLATE NOCASE, season INTEGER, episode INTEGER,
        PRIMARY KEY(account,title,season,episode));
    CREATE TABLE IF NOT EXISTS aliases(name TEXT PRIMARY KEY COLLATE NOCASE, title TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS numbering(title TEXT COLLATE NOCASE, season INTEGER, first INTEGER,
        to_season INTEGER NOT NULL, to_first INTEGER NOT NULL, PRIMARY KEY(title,season,first));
    CREATE TABLE IF NOT EXISTS delays(title TEXT COLLATE NOCASE, edition TEXT COLLATE NOCASE, delay REAL NOT NULL, PRIMARY KEY(title,edition));
    CREATE TABLE IF NOT EXISTS defects(id INTEGER PRIMARY KEY, media INTEGER NOT NULL, at REAL NOT NULL, file TEXT NOT NULL, profile TEXT NOT NULL, created INTEGER NOT NULL);
    ").map_err(err)?;
    for (table, column, kind) in [
        ("media", "episode_id", "INTEGER REFERENCES episode_ids(id)"),
        ("media", "kind", "TEXT NOT NULL DEFAULT ''"),
        ("media", "reviewed", "INTEGER NOT NULL DEFAULT 0"),
        ("media", "seconds", "REAL NOT NULL DEFAULT 0"),
        ("media", "unsure", "INTEGER NOT NULL DEFAULT 0"),
        ("media", "choice", "TEXT"),
        ("media", "sub", "TEXT"),
        ("media", "info", "TEXT"),
        ("media", "intro", "TEXT"),
        ("media", "ending", "TEXT"),
        // Audio-detected spans are stored separately from manual marks.
        ("media", "found", "TEXT"),
        ("media", "delay", "REAL"),
        ("folders", "watching", "INTEGER NOT NULL DEFAULT 0"),
        ("folders", "deep", "INTEGER NOT NULL DEFAULT 1"),
        ("mal_pending", "threshold", "INTEGER NOT NULL DEFAULT 80"),
        (
            "anilist_pending",
            "threshold",
            "INTEGER NOT NULL DEFAULT 80",
        ),
        ("mal_pending", "watched_on", "TEXT"),
        ("anilist_pending", "watched_on", "TEXT"),
    ] {
        let known: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name=?2)",
                [table, column],
                |r| r.get(0),
            )
            .map_err(err)?;
        if !known {
            db.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {kind}"))
                .map_err(err)?;
        }
    }
    repair(db)?;
    super::identity::install(db)?;
    super::revisions::install(db)?;
    if schema(db)? < SCHEMA {
        db.pragma_update(None, "user_version", SCHEMA)
            .map_err(err)?;
    }
    tx.commit().map_err(err)
}
/// Earlier versions restored backups without checking types, and one bad row blocks the library.
fn repair(db: &Connection) -> Result<()> {
    db.execute_batch(
        "
    UPDATE series SET paused=0 WHERE typeof(paused)<>'integer';
    UPDATE series SET cover=NULL WHERE typeof(cover) NOT IN ('text','null');
    DELETE FROM series WHERE typeof(title)<>'text';
    DELETE FROM seasons WHERE typeof(title)<>'text' OR typeof(season)<>'integer' OR typeof(total)<>'integer';
    DELETE FROM aliases WHERE typeof(name)<>'text' OR typeof(title)<>'text';
    DELETE FROM numbering WHERE typeof(title)<>'text' OR typeof(season)<>'integer' OR typeof(first)<>'integer'
        OR typeof(to_season)<>'integer' OR typeof(to_first)<>'integer';
    DELETE FROM delays WHERE typeof(title)<>'text' OR typeof(edition)<>'text' OR typeof(delay)<>'real';
    DELETE FROM tracks WHERE typeof(title)<>'text' OR typeof(choice)<>'text';
    ",
    )
    .map_err(err)
}
#[derive(Serialize)]
pub struct Folder {
    pub id: i64,
    path: String,
    pub online: bool,
    pub deep: bool,
    pub watching: bool,
}
/// Track metadata is fetched on demand to keep library snapshots small.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Media {
    pub series_id: Option<i64>,
    pub episode_id: Option<i64>,
    pub kind: String,
    pub id: i64,
    pub path: String,
    folder: Option<i64>,
    pub title: String,
    pub season: i64,
    pub episode: i64,
    pub position: f64,
    duration: f64,
    pub watched: bool,
    pub played: i64,
    pub missing: bool,
    pub reviewed: i64,
    seconds: f64,
    pub unsure: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    choice: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sub: Option<String>,
}
#[derive(Serialize)]
pub struct SeriesNote {
    pub title: String,
    pub paused: bool,
    /// A new filename invalidates the cached cover after each manual change.
    cover: Option<String>,
}
#[derive(Serialize)]
pub struct SeasonNote {
    title: String,
    season: i64,
    total: i64,
}
#[derive(Serialize)]
pub struct Snapshot {
    pub revision: i64,
    pub base: Option<i64>,
    pub metadata: bool,
    pub removed: Vec<i64>,
    pub items: Vec<Media>,
    pub folders: Vec<Folder>,
    choices: HashMap<String, Value>,
    pub series: Vec<SeriesNote>,
    seasons: Vec<SeasonNote>,
    pub opened: Option<i64>,
    pub warnings: Vec<String>,
}
fn json(text: Option<String>) -> Option<Value> {
    serde_json::from_str(&text?).ok().filter(Value::is_object)
}
pub fn snapshot(db: &Connection) -> Result<Snapshot> {
    snapshot_since(db, None)
}

fn media_since(db: &Connection, base: Option<i64>) -> Result<Vec<Media>> {
    let filter = if base.is_some() {
        "WHERE m.id IN (SELECT file_id FROM catalog_changes WHERE revision>?1)"
    } else {
        ""
    };
    rows(
        db,
        &format!("SELECT m.id,path,folder,title,m.season,m.episode,position,duration,
            watched,played,missing,reviewed,unsure,choice,sub,seconds,e.series_id,m.episode_id,m.kind
         FROM media m LEFT JOIN episode_ids e ON e.id=m.episode_id {filter} ORDER BY m.id"),
        rusqlite::params_from_iter(base),
        |r| {
            Ok(Media {
                series_id: r.get(16)?,
                episode_id: r.get(17)?,
                kind: r.get(18)?,
                id: r.get(0)?,
                path: r.get(1)?,
                folder: r.get(2)?,
                title: r.get(3)?,
                season: r.get(4)?,
                episode: r.get(5)?,
                position: r.get(6)?,
                duration: r.get(7)?,
                watched: r.get(8)?,
                played: r.get(9)?,
                missing: r.get(10)?,
                reviewed: r.get(11)?,
                unsure: r.get(12)?,
                choice: json(r.get(13)?),
                sub: r.get(14)?,
                seconds: r.get(15)?,
            })
        },
    )
}

pub fn snapshot_since(db: &Connection, since: Option<i64>) -> Result<Snapshot> {
    // A concurrent writer must not advance the cursor between reading rows.
    let _read = if db.is_autocommit() {
        Some(db.unchecked_transaction().map_err(err)?)
    } else {
        None
    };
    let (revision, base, metadata) = super::revisions::range(db, since)?;
    let removed = if let Some(n) = base {
        rows(db,
            "SELECT DISTINCT file_id FROM catalog_changes
            WHERE revision>? AND file_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM media WHERE id=file_id)",
            [n], |r| r.get(0))?
    } else {
        vec![]
    };
    Ok(Snapshot {
        revision,
        base,
        metadata,
        removed,
        items: media_since(db, base)?,
        folders: if metadata {
            rows(
                db,
                "SELECT id,path,online,deep,watching FROM folders ORDER BY id",
                [],
                |r| {
                    Ok(Folder {
                        id: r.get(0)?,
                        path: r.get(1)?,
                        online: r.get(2)?,
                        deep: r.get(3)?,
                        watching: r.get(4)?,
                    })
                },
            )?
        } else {
            Default::default()
        },
        choices: if metadata {
            rows(db, "SELECT title,choice FROM tracks", [], |r| {
                Ok((r.get(0)?, r.get::<_, String>(1)?))
            })?
            .into_iter()
            .filter_map(|(title, choice): (String, String)| Some((title, json(Some(choice))?)))
            .collect()
        } else {
            Default::default()
        },
        series: if metadata {
            rows(
                db,
                "SELECT title,paused,cover FROM series WHERE paused OR cover IS NOT NULL",
                [],
                |r| {
                    Ok(SeriesNote {
                        title: r.get(0)?,
                        paused: r.get(1)?,
                        cover: r.get(2)?,
                    })
                },
            )?
        } else {
            Default::default()
        },
        seasons: if metadata {
            rows(db, "SELECT title,season,total FROM seasons", [], |r| {
                Ok(SeasonNote {
                    title: r.get(0)?,
                    season: r.get(1)?,
                    total: r.get(2)?,
                })
            })?
        } else {
            Default::default()
        },
        opened: None,
        warnings: vec![],
    })
}

#[derive(Serialize)]
pub struct Info {
    info: Option<Value>,
    duration: f64,
}
pub fn info(db: &Connection, id: i64) -> Result<Info> {
    db.query_row("SELECT info,duration FROM media WHERE id=?", [id], |r| {
        Ok(Info {
            info: json(r.get(0)?),
            duration: r.get(1)?,
        })
    })
    .map_err(err)
}
impl Info {
    pub fn known(&self) -> bool {
        self.info.is_some()
    }
}
pub fn path_of(db: &Connection, id: i64) -> Result<String> {
    db.query_row("SELECT path FROM media WHERE id=?", [id], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or_else(|| t("episode.gone"))
}
#[cfg(test)]
pub fn memory() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    init(&db).unwrap();
    db
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upgrade() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE folders(id INTEGER PRIMARY KEY, path TEXT UNIQUE COLLATE NOCASE, online INTEGER NOT NULL DEFAULT 1);
             CREATE TABLE media(id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL COLLATE NOCASE, folder INTEGER,
               title TEXT NOT NULL, season INTEGER NOT NULL, episode INTEGER NOT NULL, position REAL NOT NULL DEFAULT 0,
               duration REAL NOT NULL DEFAULT 0, watched INTEGER NOT NULL DEFAULT 0, played INTEGER NOT NULL DEFAULT 0,
               missing INTEGER NOT NULL DEFAULT 0);
             INSERT INTO folders(path) VALUES('D:\\Anime');
             INSERT INTO media(path,folder,title,season,episode,position,played) VALUES('D:\\Anime\\a.mkv',1,'A',1,3,42,9);",
        )
        .unwrap();
        init(&db).unwrap();
        init(&db).unwrap();
        let snap = snapshot(&db).unwrap();
        assert_eq!((snap.items[0].position, snap.items[0].played), (42., 9));
        assert!(snap.folders[0].deep && !snap.items[0].unsure);
    }
}

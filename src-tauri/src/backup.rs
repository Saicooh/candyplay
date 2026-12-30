use crate::{
    catalog::{
        err, init,
        names::{filename, infer, kind},
        rows, snapshot, Corrections, Result,
    },
    texts::t,
};
use rusqlite::{params, types::Value, Connection};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::Read, path::Path};

const APP: &str = "candyplay";
/// Far above the backup of a library with tens of thousands of episodes.
const LIMIT: u64 = 64 << 20;

#[derive(Serialize, Deserialize)]
struct Episode {
    #[serde(default)]
    kind: Option<String>,
    title: String,
    season: i64,
    episode: i64,
    file: String,
    position: f64,
    duration: f64,
    watched: bool,
    played: i64,
    reviewed: i64,
    choice: Option<String>,
    intro: Option<String>,
    #[serde(default)]
    ending: Option<String>,
    delay: Option<f64>,
}
impl Episode {
    fn started(&self) -> bool {
        self.watched || self.position > 0. || self.played > 0
    }
    fn same_progress(&self, other: &Self) -> bool {
        self.watched == other.watched && (self.position - other.position).abs() < 1.
    }
    fn further(&self, other: &Self) -> bool {
        (self.watched, self.position) > (other.watched, other.position)
    }
    fn kind(&self) -> &'static str {
        match self.kind.as_deref() {
            Some("NCOP") => "NCOP",
            Some("NCED") => "NCED",
            Some("OVA") => "OVA",
            Some("OAD") => "OAD",
            Some("") => "",
            _ => kind(Path::new(&self.file), self.season),
        }
    }
    fn same_place(&self, other: &Self) -> bool {
        self.season == other.season
            && self.episode == other.episode
            && self.kind() == other.kind()
            && (self.title == other.title
                || self.title.to_lowercase() == other.title.to_lowercase())
    }

    fn corrected(&self) -> bool {
        let g = infer(Path::new(&self.file));
        g.unsure
            || (g.title.as_str(), g.season, g.episode) != (&self.title, self.season, self.episode)
    }
    fn name(&self) -> String {
        filename(Path::new(&self.file)).to_lowercase()
    }
}

const TABLES: &[(&str, &[&str])] = &[
    ("series", &["title", "paused"]),
    ("seasons", &["title", "season", "total"]),
    ("aliases", &["name", "title"]),
    (
        "numbering",
        &["title", "season", "first", "to_season", "to_first"],
    ),
    ("delays", &["title", "edition", "delay"]),
    ("tracks", &["title", "choice"]),
];
/// SQLite accepts text in a numeric column, and reading it back would fail on every start.
fn fits(column: &str, value: &Value) -> bool {
    match column {
        "title" | "name" | "edition" | "choice" => matches!(value, Value::Text(_)),
        "delay" => matches!(value, Value::Integer(_) | Value::Real(_)),
        _ => matches!(value, Value::Integer(_)),
    }
}
#[derive(Serialize, Deserialize)]
struct Copy {
    app: String,
    version: u32,
    created: i64,
    episodes: Vec<Episode>,
    tables: HashMap<String, Vec<Vec<serde_json::Value>>>,
}

fn episodes(db: &Connection) -> Result<Vec<(i64, Episode)>> {
    rows(
        db,
        "SELECT id,title,season,episode,path,position,duration,watched,played,reviewed,choice,intro,delay,ending,kind
         FROM media WHERE unsure=0 ORDER BY id",
        [],
        |r| {
            Ok((
                r.get(0)?,
                Episode {
                    title: r.get(1)?,
                    season: r.get(2)?,
                    episode: r.get(3)?,
                    file: r.get(4)?,
                    position: r.get(5)?,
                    duration: r.get(6)?,
                    watched: r.get(7)?,
                    played: r.get(8)?,
                    reviewed: r.get(9)?,
                    choice: r.get(10)?,
                    intro: r.get(11)?,
                    delay: r.get(12)?,
                    ending: r.get(13)?,
                    kind:r.get(14)?,
                },
            ))
        },
    )
}

fn millis(time: std::time::SystemTime) -> Result<i64> {
    let since = time.duration_since(std::time::UNIX_EPOCH).map_err(err)?;
    Ok(since.as_millis() as i64)
}
fn gather(db: &Connection, created: i64) -> Result<Copy> {
    let episodes: Vec<_> = episodes(db)?
        .into_iter()
        .map(|(_, e)| e)
        .filter(|e| {
            e.started()
                || e.choice.is_some()
                || e.intro.is_some()
                || e.ending.is_some()
                || e.delay.is_some()
                || e.corrected()
        })
        .collect();
    let mut tables = HashMap::new();
    for (table, columns) in TABLES {
        let list = rows(
            db,
            &format!("SELECT {} FROM {table}", columns.join(",")),
            [],
            |r| {
                (0..columns.len())
                    .map(|i| {
                        Ok(match r.get(i)? {
                            rusqlite::types::Value::Integer(n) => n.into(),
                            rusqlite::types::Value::Real(n) => n.into(),
                            rusqlite::types::Value::Text(s) => s.into(),
                            _ => serde_json::Value::Null,
                        })
                    })
                    .collect()
            },
        )?;
        tables.insert(table.to_string(), list);
    }
    Ok(Copy {
        app: APP.into(),
        version: 1,
        created,
        episodes,
        tables,
    })
}

pub fn save(db: &Connection, path: &Path) -> Result<usize> {
    let copy = gather(db, millis(std::time::SystemTime::now())?)?;
    fs::write(path, serde_json::to_vec_pretty(&copy).map_err(err)?)
        .map_err(|_| t("backup.saveFailed"))?;
    Ok(copy.episodes.len())
}
/// Reads an automatic copy in memory, because an earlier version could have made it.
fn load_library(path: &Path) -> Result<Copy> {
    let mut db = Connection::open_in_memory().map_err(err)?;
    let created = fs::metadata(path).and_then(|m| m.modified()).map_err(err)?;
    db.restore("main", path, None::<fn(rusqlite::backup::Progress)>)
        .and_then(|_| db.query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0)))
        .ok()
        .filter(|found| found == "ok")
        .ok_or_else(|| t("library.copyDamaged"))?;
    init(&db)?;
    gather(&db, millis(created)?)
}
fn load(path: &Path) -> Result<Copy> {
    if path.extension().is_some_and(|e| e == "sqlite") {
        return load_library(path);
    }
    let mut bytes = vec![];
    fs::File::open(path)
        .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|_| t("backup.readFailed"))?;
    if bytes.len() as u64 > LIMIT {
        return Err(t("backup.invalid"));
    }
    serde_json::from_slice::<Copy>(&bytes)
        .ok()
        .filter(|c| c.app == APP && c.version == 1)
        .ok_or_else(|| t("backup.invalid"))
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Keep {
    Furthest,
    Mine,
    Copy,
}
#[derive(Serialize)]
struct Conflict {
    title: String,
    season: i64,
    episode: i64,
    mine: (f64, bool),
    copy: (f64, bool),
}

#[derive(Serialize)]
pub struct Comparison {
    path: String,
    created: i64,
    total: usize,
    fresh: usize,
    absent: usize,
    conflicts: usize,
    examples: Vec<Conflict>,
}
/// Backup entry paired with its local match before restoration.
type Pair<'a> = (Episode, Option<&'a (i64, Episode)>);
fn matched(mine: &[(i64, Episode)], copy: Vec<Episode>) -> Vec<Pair<'_>> {
    let place = |e: &Episode| (e.title.to_lowercase(), e.season, e.episode, e.kind());
    let by_name: HashMap<_, _> = mine.iter().map(|m| (m.1.name(), m)).collect();
    let by_place: HashMap<_, _> = mine.iter().map(|m| (place(&m.1), m)).collect();
    copy.into_iter()
        .map(|e| {
            let found = by_name
                .get(&e.name())
                // Unrelated series can both have a file named 01.mkv.
                .filter(|(_, m)| {
                    m.same_place(&e) || (m.kind() == e.kind() && !m.corrected() && e.corrected())
                })
                .or_else(|| by_place.get(&place(&e)))
                .copied();
            (e, found)
        })
        .collect()
}
pub fn compare(db: &Connection, path: &Path) -> Result<Comparison> {
    let copy = load(path)?;
    let mut res = Comparison {
        path: path.to_string_lossy().into(),
        created: copy.created,
        total: copy.episodes.len(),
        fresh: 0,
        absent: 0,
        conflicts: 0,
        examples: vec![],
    };
    let local = episodes(db)?;
    for (e, mine) in matched(&local, copy.episodes) {
        match mine {
            None => res.absent += 1,
            Some((_, m)) if !m.started() && e.started() => res.fresh += 1,
            Some((_, m)) if e.started() && !e.same_progress(m) => {
                res.conflicts += 1;
                if res.examples.len() < 3 {
                    res.examples.push(Conflict {
                        title: e.title,
                        season: e.season,
                        episode: e.episode,
                        mine: (m.position, m.watched),
                        copy: (e.position, e.watched),
                    });
                }
            }
            _ => {}
        }
    }
    Ok(res)
}
fn restore_episodes(tx: &Connection, list: Vec<Pair<'_>>, keep: Keep) -> Result<()> {
    let mut insert = tx.prepare(
        "INSERT OR IGNORE INTO media(path,title,season,episode,position,duration,watched,played,reviewed,choice,intro,ending,delay,kind,missing)
         VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,1)",
    ).map_err(err)?;
    let mut rename = tx
        .prepare("UPDATE media SET title=?,season=?,episode=?,kind=? WHERE id=?")
        .map_err(err)?;
    let mut progress = tx.prepare(
        "UPDATE media SET position=?,watched=?,played=?,reviewed=?,duration=MAX(duration,?) WHERE id=?",
    ).map_err(err)?;
    let first = |a: &str| match keep {
        Keep::Copy => format!("{a}=COALESCE(?,{a})"),
        _ => format!("{a}=COALESCE({a},?)"),
    };
    let mut options = tx
        .prepare(&format!(
            "UPDATE media SET {},{},{},{} WHERE id=?",
            first("choice"),
            first("intro"),
            first("ending"),
            first("delay")
        ))
        .map_err(err)?;
    for (e, mine) in list {
        let Some((id, m)) = mine else {
            // Keep the progress on a missing entry until a scan finds its file.
            insert
                .execute(params![
                    e.file,
                    e.title,
                    e.season,
                    e.episode,
                    e.position,
                    e.duration,
                    e.watched,
                    e.played,
                    e.reviewed,
                    e.choice,
                    e.intro,
                    e.ending,
                    e.delay,
                    e.kind()
                ])
                .map_err(err)?;
            continue;
        };
        if !m.same_place(&e) {
            rename
                .execute(params![e.title, e.season, e.episode, e.kind(), id])
                .map_err(err)?;
        }
        let theirs = e.started()
            && (!m.started()
                || match keep {
                    Keep::Furthest => e.further(m),
                    Keep::Mine => false,
                    Keep::Copy => true,
                });
        if theirs {
            progress
                .execute(params![
                    e.position, e.watched, e.played, e.reviewed, e.duration, id
                ])
                .map_err(err)?;
        }
        if e.choice.is_some() || e.intro.is_some() || e.ending.is_some() || e.delay.is_some() {
            options
                .execute(params![e.choice, e.intro, e.ending, e.delay, id])
                .map_err(err)?;
        }
    }
    Ok(())
}
pub fn restore(db: &mut Connection, path: &Path, keep: Keep) -> Result<()> {
    let mut copy = load(path)?;
    let local = episodes(db)?;
    let list = matched(&local, copy.episodes);
    let tx = db.transaction().map_err(err)?;
    restore_episodes(&tx, list, keep)?;
    let verb = if keep == Keep::Copy {
        "REPLACE"
    } else {
        "IGNORE"
    };
    for (table, columns) in TABLES {
        let Some(rows) = copy.tables.remove(*table) else {
            continue;
        };
        let mut insert = tx
            .prepare(&format!(
                "INSERT OR {verb} INTO {table}({}) VALUES({})",
                columns.join(","),
                vec!["?"; columns.len()].join(",")
            ))
            .map_err(err)?;
        for row in rows {
            if row.len() != columns.len() {
                continue;
            }
            let values = row.into_iter().map(|v| match v {
                serde_json::Value::Number(n) => match n.as_i64() {
                    Some(n) => Value::Integer(n),
                    None => Value::Real(n.as_f64().unwrap_or_default()),
                },
                serde_json::Value::String(s) => Value::Text(s),
                _ => Value::Null,
            });
            let values: Vec<_> = values.collect();
            if !columns.iter().zip(&values).all(|(c, v)| fits(c, v)) {
                continue;
            }
            insert
                .execute(rusqlite::params_from_iter(values))
                .map_err(err)?;
        }
    }
    // Everything read at startup must still load before the changes become permanent.
    snapshot(&tx)?;
    Corrections::load(&tx)?;
    tx.commit().map_err(err)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{change, import, memory, progress, upsert, Change};
    fn add(db: &Connection, path: &str) -> i64 {
        upsert(db, Path::new(path), None).unwrap()
    }
    #[test]
    fn options_and_series_follow_the_selected_copy() {
        let file = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let source = memory();
        add(&source, "D:/Serie - 01.mkv");
        add(&source, "D:/Serie - 02.mkv");
        source.execute_batch(
            "UPDATE media SET choice='copia',ending='final',delay=0.5,played=1,position=40 WHERE episode=1;
             UPDATE media SET played=1,position=20 WHERE episode=2;
             INSERT INTO tracks VALUES('Serie','copia');
             INSERT INTO delays VALUES('Serie','A',0.5),('Serie','B',1.25);",
        ).unwrap();
        assert_eq!(save(&source, &file).unwrap(), 2);
        for keep in [Keep::Mine, Keep::Furthest, Keep::Copy] {
            let mut db = memory();
            add(&db, "E:/Serie - 01.mkv");
            add(&db, "E:/Serie - 02.mkv");
            db.execute_batch(
                "UPDATE media SET choice='local', intro='inicio', played=2, position=30;
                 INSERT INTO tracks VALUES('Serie','local');",
            )
            .unwrap();
            restore(&mut db, &file, keep).unwrap();
            let picked = if keep == Keep::Copy { "copia" } else { "local" };
            let first: (String, String, String, f64, f64) = db
                .query_row(
                    "SELECT choice,intro,ending,delay,position FROM media WHERE episode=1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .unwrap();
            let position = if keep == Keep::Mine { 30. } else { 40. };
            assert_eq!(first.0, picked);
            assert_eq!(first.1, "inicio");
            assert_eq!(first.2, "final");
            assert_eq!((first.3, first.4), (0.5, position));
            let second: String = db
                .query_row("SELECT choice FROM media WHERE episode=2", [], |r| r.get(0))
                .unwrap();
            assert_eq!(second, "local");
            let track: String = db
                .query_row("SELECT choice FROM tracks", [], |r| r.get(0))
                .unwrap();
            assert_eq!(track, picked);
            let total: f64 = db
                .query_row("SELECT SUM(delay) FROM delays", [], |r| r.get(0))
                .unwrap();
            assert_eq!(total, 1.75);
        }
        fs::remove_file(file).unwrap();
    }
    #[test]
    fn wrong_types_never_reach_the_library() {
        let file = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let tables = serde_json::json!({
            "series": [["Serie", "sí"], [7, 1], ["Buena", 1]],
            "seasons": [["Serie", "x", "y"], ["Serie", 1, null], ["Buena", 1, 12]],
            "aliases": [["a", 1], ["b", "Buena"]],
            "numbering": [["Serie", 1, "x", 2, 1], ["Buena", 1, 13, 2, 1.5], ["Buena", 1, 13, 2, 1]],
            "delays": [["Serie", "", "x"], ["Buena", "", 1]],
            "tracks": [["Serie", 5], ["Buena", "{}"]],
        });
        let copy = serde_json::json!({
            "app": APP, "version": 1, "created": 0, "episodes": [], "tables": tables
        });
        fs::write(&file, copy.to_string()).unwrap();
        let count = |db: &Connection, table: &str| -> i64 {
            let sql = format!("SELECT COUNT(*) FROM {table}");
            db.query_row(&sql, [], |r| r.get(0)).unwrap()
        };
        for keep in [Keep::Mine, Keep::Copy] {
            let mut db = memory();
            restore(&mut db, &file, keep).unwrap();
            for (table, _) in TABLES {
                assert_eq!(count(&db, table), 1, "{table}");
            }
            assert!(snapshot(&db).is_ok() && Corrections::load(&db).is_ok());
        }
        fs::remove_file(file).unwrap();

        // Earlier versions could store these rows.
        let db = memory();
        db.execute_batch(
            "INSERT INTO series(title,paused,cover) VALUES('Serie','sí','a.jpg');
             INSERT INTO seasons VALUES('Serie','x','y'),('Buena',1,12);
             INSERT INTO aliases VALUES('a',x'00'),('b','Buena');
             INSERT INTO numbering VALUES('Serie',1,'x',2,1),('Buena',1,13,2,1);
             INSERT INTO delays VALUES('Serie','','x'),('Buena','',1);
             INSERT INTO tracks VALUES('Serie',x'00'),('Buena','{}');",
        )
        .unwrap();
        assert!(snapshot(&db).is_err());
        init(&db).unwrap();
        for (table, _) in TABLES {
            assert_eq!(count(&db, table), 1, "{table}");
        }
        assert!(snapshot(&db).is_ok() && Corrections::load(&db).is_ok());
    }
    #[test]
    fn automatic_copies_restore_the_history_like_a_saved_one() {
        let file = std::env::temp_dir().join(format!("{}.sqlite", uuid::Uuid::new_v4()));
        let source = memory();
        let one = add(&source, "D:/Serie - 01.mkv");
        progress(&source, one, 300., 1400., false).unwrap();
        source
            .execute_batch("INSERT INTO seasons VALUES('Serie',1,12); PRAGMA user_version=0;")
            .unwrap();
        // Earlier versions did not have this column.
        source
            .execute_batch("ALTER TABLE media DROP COLUMN ending")
            .unwrap();
        source
            .execute("VACUUM INTO ?", [file.to_string_lossy()])
            .unwrap();
        let bytes = fs::read(&file).unwrap();

        let mut db = memory();
        add(&db, "E:/Serie - 01.mkv");
        let found = compare(&db, &file).unwrap();
        assert_eq!((found.total, found.fresh, found.absent), (1, 1, 0));
        restore(&mut db, &file, Keep::Furthest).unwrap();
        let snap = snapshot(&db).unwrap();
        assert_eq!((snap.items.len(), snap.items[0].position), (1, 300.));
        assert_eq!(snap.items[0].path, "E:/Serie - 01.mkv");
        assert_eq!(fs::read(&file).unwrap(), bytes);

        fs::write(&file, b"roto").unwrap();
        assert!(compare(&db, &file).is_err());
        fs::remove_file(file).unwrap();
    }
    #[test]
    fn restoring_an_opening_does_not_update_the_ending() {
        let original = memory();
        let opening = add(&original, "D:/Serie NCOP1.mkv");
        progress(&original, opening, 36., 90., false).unwrap();
        let copy = gather(&original, 1).unwrap();
        let local = memory();
        let ending = add(&local, "D:/Serie NCED1.mkv");
        let mine = episodes(&local).unwrap();
        restore_episodes(&local, matched(&mine, copy.episodes), Keep::Copy).unwrap();
        let restored = snapshot(&local).unwrap();
        assert_eq!(restored.items.len(), 2);
        assert_eq!(restored.items[0].id, ending);
        assert_eq!(restored.items[0].position, 0.);
        assert_eq!(restored.items[1].position, 36.);
        assert_eq!(restored.items[1].kind, "NCOP");
    }

    #[test]
    fn copies() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let file = dir.join("copia.json");
        let mut a = memory();
        let one = add(&a, "D:/Serie - 01.mkv");
        let two = add(&a, "D:/Serie - 02.mkv");
        add(&a, "D:/Serie - 03.mkv");
        let odd = add(&a, "D:/raro - 07.mkv");
        let edit = Change::Edit {
            title: "Serie".into(),
            season: 2,
            episode: 1,
            following: false,
        };
        change(&mut a, odd, edit).unwrap();
        change(&mut a, one, Change::Pause { on: true }).unwrap();
        a.execute("UPDATE series SET paused=1", []).unwrap();
        progress(&a, two, 300., 1400., false).unwrap();
        let ending = r#"{"from":1290,"to":1380}"#;
        a.execute("UPDATE media SET ending=? WHERE id=?", params![ending, two])
            .unwrap();
        change(&mut a, one, Change::Watched).unwrap();
        a.execute("UPDATE series SET paused=1", []).unwrap();
        assert_eq!(save(&a, &file).unwrap(), 3);

        let mut b = memory();
        let mine = add(&b, "E:/Anime/Serie - 01.mkv");
        add(&b, "E:/Anime/Serie - 02.mkv");
        add(&b, "E:/Anime/raro - 07.mkv");
        progress(&b, mine, 700., 1400., false).unwrap();
        let c = compare(&b, &file).unwrap();
        assert_eq!((c.total, c.fresh, c.conflicts, c.absent), (3, 1, 1, 0));
        restore(&mut b, &file, Keep::Mine).unwrap();
        let snap = snapshot(&b).unwrap();
        assert_eq!(snap.items.len(), 3);
        assert!(!snap.items[0].watched && snap.items[0].position == 700.);
        assert_eq!(snap.items[1].position, 300.);
        let kept: String = b
            .query_row("SELECT ending FROM media WHERE episode=2", [], |r| r.get(0))
            .unwrap();
        assert_eq!(kept, ending);
        assert_eq!(
            (snap.items[2].title.as_str(), snap.items[2].season),
            ("Serie", 2)
        );
        assert!(snap.series[0].paused);
        restore(&mut b, &file, Keep::Furthest).unwrap();
        assert!(snapshot(&b).unwrap().items[0].watched);
        assert_eq!(compare(&b, &file).unwrap().conflicts, 0);

        let mut c = memory();
        restore(&mut c, &file, Keep::Furthest).unwrap();
        assert!(snapshot(&c).unwrap().items.iter().all(|m| m.missing));
        for f in ["Serie - 01.mkv", "Serie - 02.mkv"] {
            fs::write(dir.join(f), []).unwrap();
        }
        let snap = import(&mut c, vec![dir.clone()], true).unwrap();
        assert_eq!(snap.items.len(), 3);
        let m = snap.items.iter().find(|m| m.episode == 2).unwrap();
        assert_eq!((m.position, m.missing), (300., false));
        fs::write(&file, "{}").unwrap();
        assert!(compare(&c, &file).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}

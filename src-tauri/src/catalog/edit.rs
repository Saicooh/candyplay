use super::{
    err,
    names::{infer, Guess},
    rows, Result,
};
use crate::texts::t;
use rusqlite::{params, Connection, Transaction, TransactionBehavior};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

/// A file and the place chosen for it when several are identified together.
#[derive(Deserialize)]
pub struct Placed {
    id: i64,
    season: u32,
    episode: u32,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum Change {
    Watched,
    Reset,
    /// Remove from history while retaining the resume position and watched flag.
    Unlist,
    Remove,
    #[serde(rename_all = "camelCase")]
    Edit {
        title: String,
        season: u32,
        episode: u32,
        /// Apply the offset to later episodes, including future imports.
        #[serde(default)]
        following: bool,
    },
    Link {
        target: i64,
    },
    /// Renaming to an existing title merges the two series.
    Rename {
        title: String,
    },
    Pause {
        on: bool,
    },
    /// A total of zero clears the manual episode count.
    Total {
        season: u32,
        total: u32,
    },
}
/// Match all versions of an identified episode, or just the selected file if unidentified.
const SAME: &str = "(id=?1 OR episode_id=(SELECT episode_id FROM media WHERE id=?1))";

fn named(title: &str) -> Result<&str> {
    let title = title.trim();
    if title.is_empty() || title.len() > 500 {
        return Err(t("episode.badName"));
    }
    Ok(title)
}
fn title_of(db: &Connection, id: i64) -> Result<String> {
    db.query_row("SELECT title FROM media WHERE id=?", [id], |r| r.get(0))
        .map_err(err)
}
pub fn change(db: &mut Connection, id: i64, change: Change) -> Result<()> {
    match change {
        Change::Watched => mark_watched(db, id),
        Change::Reset => db.execute(
            &format!("UPDATE media SET watched=0,position=0,played=0,reviewed=0 WHERE {SAME}"),
            [id],
        ),
        Change::Unlist => db.execute(
            &format!("UPDATE media SET played=0,reviewed=0 WHERE {SAME}"),
            [id],
        ),
        Change::Remove => db.execute("DELETE FROM media WHERE id=?", [id]),
        Change::Edit {
            title,
            season,
            episode,
            following,
        } => {
            let title = named(&title)?;
            return if following {
                renumber(db, id, title, season, episode)
            } else {
                identify(db, id, title, season, episode)
            };
        }
        Change::Link { target } => return link(db, id, target),
        Change::Rename { title } => return rename(db, id, named(&title)?),
        Change::Pause { on } => db.execute(
            "INSERT INTO series(title,paused) VALUES(?1,?2) ON CONFLICT(title) DO UPDATE SET paused=?2",
            params![title_of(db, id)?, on],
        ),
        Change::Total { season, total: 0 } => db.execute(
            "DELETE FROM seasons WHERE title=?1 AND season=?2",
            params![title_of(db, id)?, season],
        ),
        Change::Total { season, total } => db.execute(
            "INSERT OR REPLACE INTO seasons(title,season,total) VALUES(?1,?2,?3)",
            params![title_of(db, id)?, season, total],
        ),
    }
    .map_err(err)?;
    Ok(())
}

// The receipt stays in memory. A reused row ID, rescan, rematch or subsequent playback
// must never turn an undo into a reset of someone else's progress.
pub struct Imported {
    title: String,
    season: u32,
    anilist: u64,
    files: Vec<ImportedFile>,
}

struct ImportedFile {
    id: i64,
    episode: u32,
    path: String,
    duration: f64,
    seconds: f64,
    reviewed: i64,
}

pub fn undo_import(db: &mut Connection, receipt: &Imported) -> Result<()> {
    let tx = begin_edit(db)?;
    if crate::artwork::anilist_id(&tx, &receipt.title, receipt.season)? != Some(receipt.anilist) {
        return Err(t("tracking.changed"));
    }
    for file in &receipt.files {
        let changed = tx.execute(
            "UPDATE media SET watched=0,position=0 WHERE id=? AND episode=? AND title=? COLLATE NOCASE
             AND season=? AND path=? AND duration=? AND seconds=? AND reviewed=?
             AND NOT unsure AND watched AND position=duration AND played=0",
            params![file.id, file.episode, receipt.title, receipt.season, file.path,
                file.duration, file.seconds, file.reviewed],
        ).map_err(err)?;
        if changed != 1 {
            return Err(t("tracking.changed"));
        }
    }
    tx.commit().map_err(err)
}

/// Import just the previewed files. Never invent dates, enqueue writes or erase a resume point.
pub fn import_progress(
    db: &mut Connection,
    title: &str,
    season: u32,
    anilist: u64,
    episodes: &[(i64, u32)],
) -> Result<Imported> {
    let tx = begin_edit(db)?;
    if season == 0
        || episodes.is_empty()
        || crate::artwork::anilist_id(&tx, title, season)? != Some(anilist)
    {
        return Err(t("tracking.changed"));
    }
    let mut files = Vec::new();
    for &(id, episode) in episodes {
        let file = tx
            .query_row(
                "UPDATE media SET watched=1,position=duration
                 WHERE id=? AND title=? COLLATE NOCASE AND season=? AND episode=?
                 AND NOT unsure AND NOT watched AND position=0 AND played=0
                 RETURNING path,duration,seconds,reviewed",
                params![id, title, season, episode],
                |r| {
                    Ok(ImportedFile {
                        id,
                        episode,
                        path: r.get(0)?,
                        duration: r.get(1)?,
                        seconds: r.get(2)?,
                        reviewed: r.get(3)?,
                    })
                },
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => t("tracking.changed"),
                _ => err(e),
            })?;
        files.push(file);
    }
    tx.commit().map_err(err)?;
    Ok(Imported {
        title: title.into(),
        season,
        anilist,
        files,
    })
}

/// Mark the episode and the earlier ones in its season as watched.
/// Only the chosen episode gets a date. Nobody knows when the others were watched.
pub fn watched_through(db: &mut Connection, id: i64) -> Result<()> {
    let tx = begin_edit(db)?;
    tx.execute(
        "UPDATE media SET watched=1,position=duration
         WHERE NOT unsure AND NOT watched AND episode_id IN (
            SELECT e.id FROM episode_ids e JOIN episode_ids current
            ON e.series_id=current.series_id AND e.season=current.season AND e.kind=current.kind
            WHERE current.id=(SELECT episode_id FROM media WHERE id=?1))
         AND episode<(SELECT episode FROM media WHERE id=?1)",
        [id],
    )
    .map_err(err)?;
    let done: bool = tx
        .query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM media WHERE watched AND {SAME})"),
            [id],
            |r| r.get(0),
        )
        .map_err(err)?;
    if !done {
        mark_watched(&tx, id).map_err(err)?;
    }
    tx.commit().map_err(err)
}
fn mark_watched(db: &Connection, id: i64) -> rusqlite::Result<usize> {
    db.execute(
        &format!(
            "UPDATE media SET watched=1,position=duration,
             played=CAST(unixepoch('subsec')*1000 AS INTEGER)-(id<>?1) WHERE {SAME}"
        ),
        [id],
    )
}

/// Original episode, destination season and first episode in that season.
type NumberingRule = (i64, i64, i64);
pub struct Corrections {
    aliases: HashMap<String, String>,
    numbering: HashMap<(String, i64), Vec<NumberingRule>>,
}
impl Corrections {
    pub fn load(db: &Connection) -> Result<Self> {
        let mut numbering: HashMap<_, Vec<_>> = HashMap::new();
        for (key, rule) in rows(
            db,
            "SELECT title,season,first,to_season,to_first FROM numbering ORDER BY first",
            [],
            |r| {
                Ok((
                    (r.get::<_, String>(0)?.to_lowercase(), r.get(1)?),
                    (r.get(2)?, r.get(3)?, r.get(4)?),
                ))
            },
        )? {
            numbering.entry(key).or_default().push(rule);
        }
        Ok(Self {
            aliases: rows(db, "SELECT name,title FROM aliases", [], |r| {
                Ok((r.get::<_, String>(0)?.to_lowercase(), r.get(1)?))
            })?
            .into_iter()
            .collect(),
            numbering,
        })
    }
    pub fn guess(&self, path: &Path) -> Guess {
        let mut g = infer(path);
        if g.unsure {
            return g;
        }
        if let Some(title) = self.aliases.get(&g.title.to_lowercase()) {
            g.title = title.clone();
        }
        let rules = self.numbering.get(&(g.title.to_lowercase(), g.season));
        if let Some((first, season, to)) = rules
            .into_iter()
            .flatten()
            .rfind(|(first, ..)| g.episode >= *first)
        {
            g.season = *season;
            g.episode += to - first;
        }
        g
    }
}
/// Reserve the write lock before selecting the rows to edit.
fn begin_edit(db: &mut Connection) -> Result<Transaction<'_>> {
    db.transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(err)
}
/// Renumber in order when a missing source entry could receive another episode's file.
fn may_link(db: &Connection, from: &str, to: &str) -> Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM media WHERE title COLLATE NOCASE IN (?1,?2) AND missing=1)",
        [from, to],
        |r| r.get(0),
    )
    .map_err(err)
}

fn renumber(db: &mut Connection, id: i64, title: &str, season: u32, episode: u32) -> Result<()> {
    let tx = begin_edit(db)?;
    let db = &tx;
    let (old, from, first, path): (String, i64, i64, String) = db
        .query_row(
            "SELECT title,season,episode,path FROM media WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(err)?;
    // Future scans start from the episode number in the filename.
    let g = infer(Path::new(&path));
    if !g.unsure {
        if g.title.to_lowercase() != title.to_lowercase() {
            alias(db, &g.title, title)?;
        }
        db.execute(
            "INSERT OR REPLACE INTO numbering(title,season,first,to_season,to_first) VALUES(?,?,?,?,?)",
            params![title, g.season, g.episode, season, episode],
        )
        .map_err(err)?;
    }
    super::stage_numbers(db, &old, from, first)?;
    if may_link(db, &old, title)? {
        let list = rows(
            db,
            "SELECT id,episode FROM media WHERE unsure=0 AND title=?1 COLLATE NOCASE AND season=?2 AND episode>=?3 AND id<>?4
             ORDER BY episode",
            params![old, from, first, id],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )?;
        identify_in(db, id, title, season, episode)?;
        for (other, n) in list {
            let to = u32::try_from(i128::from(n) - i128::from(first) + i128::from(episode))
                .map_err(err)?;
            identify_in(db, other, title, season, to)?;
        }
    } else {
        // Reading each returned number as u32 enforces the same range as individual edits.
        let mut update = db
            .prepare(
                "UPDATE media SET title=?5,season=?6,episode=episode-?3+?7,unsure=0,
                    kind=CASE WHEN ?6=0 THEN kind ELSE '' END
                 WHERE id=?4 OR (unsure=0 AND title=?1 COLLATE NOCASE AND season=?2 AND episode>=?3)
                 RETURNING episode",
            )
            .map_err(err)?;
        let mut changed = update
            .query(params![old, from, first, id, title, season, episode])
            .map_err(err)?;
        while let Some(row) = changed.next().map_err(err)? {
            row.get::<_, u32>(0).map_err(err)?;
        }
    }
    super::finish_numbers(db)?;
    tx.commit().map_err(err)
}
fn alias(db: &Connection, name: &str, title: &str) -> Result<()> {
    db.execute(
        "UPDATE aliases SET title=?2 WHERE title=?1 COLLATE NOCASE",
        [name, title],
    )
    .and_then(|_| {
        db.execute(
            "INSERT OR REPLACE INTO aliases(name,title) VALUES(?,?)",
            [name, title],
        )
    })
    .and_then(|_| db.execute("DELETE FROM aliases WHERE name=title COLLATE NOCASE", []))
    .map_err(err)?;
    Ok(())
}

fn rename(db: &mut Connection, id: i64, to: &str) -> Result<()> {
    let tx = begin_edit(db)?;
    let db = &tx;
    let from = title_of(db, id)?;
    let from = from.as_str();
    if from == to {
        return Ok(());
    }
    let same = from.to_lowercase() == to.to_lowercase();
    db.execute(
        "UPDATE OR IGNORE series_ids SET title=?2 WHERE title=?1",
        [from, to],
    )
    .map_err(err)?;
    if !same && may_link(db, from, to)? {
        let list = rows(
            db,
            "SELECT id,season,episode FROM media WHERE unsure=0 AND title=? COLLATE NOCASE ORDER BY id",
            [from],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        for (id, season, episode) in list {
            identify_in(db, id, to, season, episode)?;
        }
    } else {
        db.execute(
            "UPDATE media SET title=?2 WHERE title=?1 COLLATE NOCASE AND unsure=0",
            [from, to],
        )
        .map_err(err)?;
    }
    if !same {
        alias(db, from, to)?;
        for table in [
            "series",
            "seasons",
            "delays",
            "tracks",
            "numbering",
            "artwork",
            "mal_pending",
            "anilist_pending",
        ] {
            db.execute(
                &format!("UPDATE OR IGNORE {table} SET title=?2 WHERE title=?1 COLLATE NOCASE"),
                [from, to],
            )
            .and_then(|_| {
                db.execute(
                    &format!("DELETE FROM {table} WHERE title=? COLLATE NOCASE"),
                    [from],
                )
            })
            .map_err(err)?;
        }
    } else {
        db.execute(
            "UPDATE OR IGNORE tracks SET title=?2 WHERE title=?1",
            [from, to],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)
}
/// The target inherits the source file's progress when its own `played` timestamp is zero.
pub fn link(db: &mut Connection, from: i64, to: i64) -> Result<()> {
    if from == to {
        return Ok(());
    }
    let tx = begin_edit(db)?;
    link_in(&tx, from, to)?;
    tx.commit().map_err(err)
}
fn link_in(tx: &Transaction<'_>, from: i64, to: i64) -> Result<()> {
    let (path, folder): (String, Option<i64>) = tx
        .query_row("SELECT path,folder FROM media WHERE id=?", [from], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(err)?;
    tx.execute(
        "UPDATE media SET (position,duration,watched,played)=
           (SELECT position,duration,watched,played FROM media WHERE id=?1)
         WHERE id=?2 AND played=0",
        [from, to],
    )
    .map_err(err)?;
    tx.execute(
        "UPDATE scenes SET media=?2 WHERE media=?1",
        params![from, to],
    )
    .map_err(err)?;
    tx.execute(
        "INSERT INTO watch_days SELECT day,?2,seconds FROM watch_days WHERE media=?1
      ON CONFLICT(day,media) DO UPDATE SET seconds=seconds+excluded.seconds",
        params![from, to],
    )
    .map_err(err)?;
    tx.execute("DELETE FROM watch_days WHERE media=?", [from])
        .map_err(err)?;
    tx.execute("DELETE FROM media WHERE id=?", [from])
        .map_err(err)?;
    tx.execute(
        "UPDATE media SET path=?1,folder=?2,missing=0,unsure=0,info=NULL,found=NULL WHERE id=?3",
        params![path, folder, to],
    )
    .map_err(err)?;
    Ok(())
}

pub fn identify(
    db: &mut Connection,
    id: i64,
    title: &str,
    season: u32,
    episode: u32,
) -> Result<()> {
    let tx = begin_edit(db)?;
    identify_in(&tx, id, title, season, episode)?;
    tx.commit().map_err(err)
}
/// Identify several files at once. If one fails, none of them change.
pub fn identify_all(db: &mut Connection, title: &str, files: &[Placed]) -> Result<()> {
    let title = named(title)?;
    let tx = begin_edit(db)?;
    for &Placed {
        id,
        season,
        episode,
    } in files
    {
        // A missing entry keeps its own history when it gets its file back.
        let lost: Option<i64> = tx
            .query_row(
                "SELECT (SELECT id FROM media WHERE id<>?1 AND missing=1 AND unsure=0 AND season=?3
                 AND episode=?4 AND kind=CASE WHEN ?3=0 THEN (SELECT kind FROM media WHERE id=?1) ELSE '' END
                 AND title=?2 COLLATE NOCASE ORDER BY played DESC LIMIT 1)",
                params![id, title, season, episode],
                |r| r.get(0),
            )
            .map_err(err)?;
        match lost {
            Some(to) => link_in(&tx, id, to)?,
            None => identify_in(&tx, id, title, season, episode)?,
        }
    }
    tx.commit().map_err(err)
}
fn identify_in(
    db: &Transaction<'_>,
    id: i64,
    title: &str,
    season: u32,
    episode: u32,
) -> Result<()> {
    let absent: Option<i64> = db
        .prepare_cached(
            "SELECT CASE WHEN played=0 THEN (
                SELECT id FROM media WHERE id<>?1 AND missing=1 AND unsure=0 AND season=?3 AND episode=?4
                AND kind=CASE WHEN ?3=0 THEN (SELECT kind FROM media WHERE id=?1) ELSE '' END
                AND title=?2 COLLATE NOCASE ORDER BY played DESC LIMIT 1
             ) END FROM media WHERE id=?1",
        )
        .and_then(|mut q| q.query_row(params![id, title, season, episode], |r| r.get(0)))
        .map_err(err)?;
    if let Some(to) = absent {
        return link_in(db, id, to);
    }
    db.prepare_cached(
        "UPDATE media SET title=?1,season=?2,episode=?3,unsure=0,
        kind=CASE WHEN ?2=0 THEN kind ELSE '' END WHERE id=?4",
    )
    .and_then(|mut q| q.execute(params![title, season, episode, id]))
    .map_err(err)?;
    Ok(())
}

/// Returns true if no version of this episode was marked watched before this update.
pub fn record_progress(
    db: &Connection,
    id: i64,
    position: f64,
    duration: f64,
    complete: bool,
    elapsed: f64,
) -> Result<bool> {
    if [position, duration, elapsed]
        .iter()
        .any(|s| !s.is_finite() || *s < 0.)
    {
        return Err(t("episode.badTime"));
    }
    let first = !db
        .query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM media WHERE watched AND {SAME})"),
            [id],
            |r| r.get::<_, bool>(0),
        )
        .map_err(err)?;
    let tx = db.unchecked_transaction().map_err(err)?;
    if elapsed > 0. {
        db.execute("INSERT INTO watch_days(day,media,seconds) SELECT date('now','localtime'),id,?2 FROM media WHERE id=?1
            ON CONFLICT(day,media) DO UPDATE SET seconds=seconds+excluded.seconds",params![id,elapsed]).map_err(err)?;
    }
    // Rewatching updates the history date while preserving the original resume position.
    db.execute(
        "UPDATE media SET duration=CASE WHEN ?2>0 THEN ?2 ELSE duration END,
         position=CASE WHEN watched THEN position ELSE ?1 END,
         played=CASE WHEN watched THEN played ELSE CAST(unixepoch('subsec')*1000 AS INTEGER) END,
         reviewed=CASE WHEN watched THEN CAST(unixepoch('subsec')*1000 AS INTEGER) ELSE reviewed END,
         watched=MAX(watched,?3), seconds=seconds+?5 WHERE id=?4",
        params![position, duration, complete, id, elapsed],
    )
    .map_err(err)?;
    db.execute(
        "UPDATE series SET paused=0 WHERE paused AND title=(SELECT title FROM media WHERE id=?)",
        [id],
    )
    .map_err(err)?;
    tx.commit().map_err(err)?;
    Ok(first)
}

#[cfg(test)]
pub fn progress(
    db: &Connection,
    id: i64,
    position: f64,
    duration: f64,
    complete: bool,
) -> Result<bool> {
    record_progress(db, id, position, duration, complete, 0.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{scan::upsert, snapshot, store::memory};
    use std::path::Path;
    fn add(db: &Connection, path: &str) -> i64 {
        upsert(db, Path::new(path), None).unwrap()
    }
    #[test]
    fn reviewing() {
        let db = memory();
        let id = add(&db, "D:/Serie - 01.mkv");
        progress(&db, id, 99., 100., true).unwrap();
        let first = snapshot(&db).unwrap().items[0].played;
        std::thread::sleep(std::time::Duration::from_millis(5));
        progress(&db, id, 12., 100., false).unwrap();
        let m = &snapshot(&db).unwrap().items[0];
        assert!(m.watched && m.reviewed > first);
        assert_eq!((m.position, m.played), (99., first));
    }
    #[test]
    fn identifying() {
        let mut db = memory();
        let old = add(&db, "D:/Frieren S02E09.mkv");
        progress(&db, old, 80., 1400., false).unwrap();
        db.execute("UPDATE media SET missing=1", []).unwrap();
        let found = add(&db, "D:/Sin clasificar/T02E09.mkv");
        identify(&mut db, found, "frieren", 2, 9).unwrap();
        let snap = snapshot(&db).unwrap();
        assert_eq!(snap.items.len(), 1);
        let m = &snap.items[0];
        assert_eq!((m.id, m.position, m.missing), (old, 80., false));
        assert!(m.path.ends_with("T02E09.mkv"));
        identify(&mut db, old, "Otra", 1, 4).unwrap();
        add(&db, "D:/Sin clasificar/T02E09.mkv");
        assert_eq!(snapshot(&db).unwrap().items[0].title, "Otra");
    }
    #[test]
    fn identifying_several_files_keeps_history_and_changes_all_or_none() {
        let mut db = memory();
        let old = add(&db, "D:/Frieren S02E02.mkv");
        progress(&db, old, 80., 1400., false).unwrap();
        db.execute("UPDATE media SET missing=1", []).unwrap();
        let files: Vec<_> = (1..=3)
            .map(|n| Placed {
                id: add(&db, &format!("D:/Sin clasificar/{n:02}.mkv")),
                season: 2,
                episode: n,
            })
            .collect();
        assert!(identify_all(&mut db, "  ", &files).is_err());
        let bad = [
            Placed { ..files[0] },
            Placed {
                id: -5,
                season: 2,
                episode: 2,
            },
        ];
        assert!(identify_all(&mut db, "Frieren", &bad).is_err());
        assert!(snapshot(&db)
            .unwrap()
            .items
            .iter()
            .any(|m| m.unsure && m.id == files[0].id));
        identify_all(&mut db, "Frieren", &files).unwrap();
        assert_eq!(list(&db), [1, 2, 3].map(|n| ("Frieren".to_string(), 2, n)));
        let snap = snapshot(&db).unwrap();
        let back = snap.items.iter().find(|m| m.id == old).unwrap();
        assert_eq!((back.position, back.missing), (80., false));
        assert!(back.path.ends_with("02.mkv"));
    }

    #[test]
    fn marking_through_an_episode_does_not_invent_dates_or_reach_other_seasons() {
        let mut db = memory();
        let ids: Vec<_> = (1..=4)
            .map(|n| add(&db, &format!("D:/Serie S02E{n:02}.mkv")))
            .collect();
        for path in ["D:/Serie S01E01.mkv", "D:/Otra S02E01.mkv"] {
            add(&db, path);
        }
        progress(&db, ids[0], 30., 100., false).unwrap();
        db.execute("UPDATE media SET played=5 WHERE id=?", [ids[0]])
            .unwrap();
        watched_through(&mut db, ids[2]).unwrap();
        let state = |db: &Connection| {
            rows(
                db,
                "SELECT id,played FROM media WHERE watched ORDER BY episode",
                [],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
            )
            .unwrap()
        };
        let first = state(&db);
        assert_eq!(first[..2], [(ids[0], 5), (ids[1], 0)]);
        assert!(first.len() == 3 && first[2].0 == ids[2] && first[2].1 > 5);
        // An episode that was already watched keeps its date.
        watched_through(&mut db, ids[2]).unwrap();
        assert_eq!(state(&db), first);
    }
    fn list(db: &Connection) -> Vec<(String, i64, i64)> {
        let mut l: Vec<_> = snapshot(db)
            .unwrap()
            .items
            .into_iter()
            .map(|m| (m.title, m.season, m.episode))
            .collect();
        l.sort();
        l
    }
    fn edit(title: &str, season: u32, episode: u32) -> Change {
        Change::Edit {
            title: title.into(),
            season,
            episode,
            following: true,
        }
    }
    #[test]
    fn numbering() {
        let mut db = memory();
        add(&db, "D:/Serie - 13.mkv");
        let id = add(&db, "D:/Serie - 14.mkv");
        let next = add(&db, "D:/Serie - 15.mkv");
        progress(&db, next, 80., 1400., false).unwrap();
        change(&mut db, id, edit("Serie", 2, 1)).unwrap();
        let s = |a, b| ("Serie".to_string(), a, b);
        assert_eq!(list(&db), [s(1, 13), s(2, 1), s(2, 2)]);
        let snap = snapshot(&db).unwrap();
        let m = snap.items.iter().find(|m| m.id == next).unwrap();
        assert_eq!((m.position, m.path.as_str()), (80., "D:/Serie - 15.mkv"));
        add(&db, "D:/Serie - 16.mkv");
        assert_eq!(list(&db)[3], s(2, 3));
    }
    #[test]
    fn numbering_versions() {
        let mut db = memory();
        let id = add(&db, "D:/[A] Serie - 13.mkv");
        add(&db, "D:/[B] Serie - 13.mkv");
        add(&db, "D:/Serie - 14.mkv");
        add(&db, "D:/Serie - 15.mkv");
        add(&db, "D:/Serie S02E13.mkv");
        db.execute("UPDATE media SET unsure=1 WHERE id=? OR episode=15", [id])
            .unwrap();
        change(&mut db, id, edit("Nueva", 3, 1)).unwrap();
        let s = |title: &str, season, episode| (title.to_string(), season, episode);
        assert_eq!(
            list(&db),
            [
                s("Nueva", 3, 1),
                s("Nueva", 3, 1),
                s("Nueva", 3, 2),
                s("Serie", 1, 15),
                s("Serie", 2, 13),
            ]
        );
        let snap = snapshot(&db).unwrap();
        assert!(!snap.items[0].unsure && snap.items[3].unsure);
    }
    #[test]
    fn numbering_rolls_back_alias_and_rule_on_overflow() {
        let mut db = memory();
        let id = add(&db, "D:/Serie - 13.mkv");
        add(&db, "D:/Serie - 14.mkv");
        let before = list(&db);
        assert!(change(&mut db, id, edit("Nueva", 2, u32::MAX)).is_err());
        assert_eq!(list(&db), before);
        let known = Corrections::load(&db).unwrap();
        assert!(known.aliases.is_empty() && known.numbering.is_empty());
    }
    #[test]
    fn bulk_changes_reconnect_missing_without_losing_progress() {
        for renumber in [false, true] {
            let mut db = memory();
            let old = add(&db, "D:/Nueva - 01.mkv");
            let missing = add(&db, "D:/Nueva - 02.mkv");
            progress(&db, old, 75., 100., false).unwrap();
            db.execute("UPDATE media SET missing=1", []).unwrap();
            let from = add(&db, "E:/Serie - 01.mkv");
            let other = add(&db, "E:/Serie - 02.mkv");
            progress(&db, other, 22., 100., false).unwrap();
            let action = if renumber {
                edit("Nueva", 1, 1)
            } else {
                Change::Rename {
                    title: "Nueva".into(),
                }
            };
            change(&mut db, from, action).unwrap();
            let snap = snapshot(&db).unwrap();
            assert_eq!(snap.items.len(), 3);
            assert!(snap.items.iter().all(|m| m.title == "Nueva"));
            let first = &snap.items[0];
            assert_eq!((first.id, first.position, first.missing), (old, 75., false));
            assert_eq!(first.path, "E:/Serie - 01.mkv");
            assert!(snap.items[1].id == missing && snap.items[1].missing);
            assert_eq!((snap.items[2].id, snap.items[2].position), (other, 22.));
        }
    }
    #[test]
    fn renaming() {
        let mut db = memory();
        let id = add(&db, "D:/Sousou no Frieren - 01.mkv");
        add(&db, "D:/Frieren - 02.mkv");
        change(&mut db, id, Change::Pause { on: true }).unwrap();
        change(
            &mut db,
            id,
            Change::Rename {
                title: "Frieren".into(),
            },
        )
        .unwrap();
        add(&db, "D:/Sousou no Frieren - 03.mkv");
        let f = |e| ("Frieren".to_string(), 1, e);
        assert_eq!(list(&db), [f(1), f(2), f(3)]);
        assert!(snapshot(&db).unwrap().series[0].paused);
        progress(&db, id, 5., 100., false).unwrap();
        assert!(snapshot(&db).unwrap().series.is_empty());
    }
    #[test]
    fn editions() {
        let mut db = memory();
        let a = add(&db, "D:/[A] Serie - 04.mkv");
        add(&db, "D:/[B] Serie - 04.mkv");
        add(&db, "D:/Serie - 05.mkv");
        change(&mut db, a, Change::Watched).unwrap();
        let seen = |db: &Connection| {
            snapshot(db)
                .unwrap()
                .items
                .iter()
                .filter(|m| m.watched)
                .count()
        };
        assert_eq!(seen(&db), 2);
        change(&mut db, a, Change::Unlist).unwrap();
        assert_eq!((seen(&db), snapshot(&db).unwrap().items[0].played), (2, 0));
        change(&mut db, a, Change::Reset).unwrap();
        assert_eq!(seen(&db), 0);
    }
}

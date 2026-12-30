//! A file, an episode and a series have separate lifetimes. Keep the mapping in
//! SQLite so scans, corrections, imports and other windows share the same rules.
use super::{err, names, rows, Result};
use rusqlite::{params, Connection};
use std::path::Path;

pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS series_ids(
            id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT UNIQUE NOT NULL COLLATE NOCASE);
        CREATE TABLE IF NOT EXISTS episode_ids(
            id INTEGER PRIMARY KEY AUTOINCREMENT, series_id INTEGER NOT NULL REFERENCES series_ids,
            season INTEGER NOT NULL, episode INTEGER NOT NULL, kind TEXT NOT NULL,
            UNIQUE(series_id,season,episode,kind));
        CREATE INDEX IF NOT EXISTS editions ON media(episode_id);
    ",
    )
    .map_err(err)?;
    for (event, action) in [
        ("insert", "INSERT"),
        ("edit", "UPDATE OF title,season,episode,kind,unsure"),
    ] {
        // A correction moves the logical episode if all versions move together.
        // Splitting a version gets a new id. Merging reuses the destination id.
        let relocate = if event == "edit" {
            "UPDATE episode_ids SET series_id=(SELECT id FROM series_ids WHERE title=new.title),
                    season=new.season,episode=new.episode,kind=new.kind
             WHERE id=old.episode_id AND new.unsure=0
               AND (season<0 OR NOT EXISTS(SELECT 1 FROM media WHERE episode_id=old.episode_id AND id<>new.id))
               AND NOT EXISTS(SELECT 1 FROM episode_ids e JOIN series_ids s ON s.id=e.series_id
                    WHERE s.title=new.title AND e.season=new.season AND e.episode=new.episode AND e.kind=new.kind);"
        } else {
            ""
        };
        db.execute_batch(&format!(
            "
            CREATE TRIGGER IF NOT EXISTS identity_{event} AFTER {action} ON media BEGIN
                INSERT INTO series_ids(title) SELECT new.title WHERE new.unsure=0
                    ON CONFLICT(title) DO NOTHING;
                {relocate}
                INSERT INTO episode_ids(series_id,season,episode,kind)
                    SELECT id,new.season,new.episode,new.kind FROM series_ids
                    WHERE title=new.title AND new.unsure=0 ON CONFLICT DO NOTHING;
                UPDATE media SET episode_id=(
                    SELECT e.id FROM episode_ids e JOIN series_ids s ON s.id=e.series_id
                    WHERE new.unsure=0 AND s.title=new.title AND e.season=new.season
                      AND e.episode=new.episode AND e.kind=new.kind
                ) WHERE id=new.id;
            END;
        "
        ))
        .map_err(err)?;
    }
    // Never reinterpret manual corrections or detach settings from a title.
    let legacy = rows(
        db,
        "SELECT id,path,title,season,episode FROM media
        WHERE episode_id IS NULL AND unsure=0",
        [],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        },
    )?;
    let mut migrate = db
        .prepare(
            "UPDATE media SET kind=?2,title=CASE WHEN title=?3
        OR EXISTS(SELECT 1 FROM aliases WHERE name=media.title OR title=media.title COLLATE NOCASE)
        OR EXISTS(SELECT 1 FROM numbering WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM series WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM seasons WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM artwork WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM tracks WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM delays WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM mal_pending WHERE title=media.title)
        OR EXISTS(SELECT 1 FROM anilist_pending WHERE title=media.title)
        THEN title ELSE ?3 END WHERE id=?1",
        )
        .map_err(err)?;
    for (id, path, title, season, episode) in legacy {
        let p = Path::new(&path);
        let title = names::upgrade_title(p, title, season, episode);
        migrate
            .execute(params![id, names::kind(p, season), title])
            .map_err(err)?;
    }
    db.execute_batch("CREATE TABLE IF NOT EXISTS catalog_updates(name TEXT PRIMARY KEY);")
        .map_err(err)?;
    if db
        .execute(
            "INSERT OR IGNORE INTO catalog_updates VALUES ('compound-episodes')",
            [],
        )
        .map_err(err)?
        != 0
    {
        revise_numbers(db)?;
    }
    Ok(())
}

// Runs once in the library upgrade transaction. Keep each file's own progress:
// a saved watched flag cannot tell us whether it came from a manual batch edit.
fn revise_numbers(db: &Connection) -> Result<()> {
    let mut query = db.prepare("SELECT id,path,title,season,episode FROM media
        WHERE unsure=0 AND kind=''
        AND NOT EXISTS(SELECT 1 FROM numbering WHERE title=media.title)
        AND NOT EXISTS(SELECT 1 FROM aliases WHERE title=media.title COLLATE NOCASE OR name=media.title)").map_err(err)?;
    let mut cursor = query.query([]).map_err(err)?;
    let mut updates = Vec::new();
    while let Some(row) = cursor.next().map_err(err)? {
        let path: String = row.get(1).map_err(err)?;
        let title: String = row.get(2).map_err(err)?;
        let p = Path::new(&path);
        if let Some(g) = names::revised(
            p,
            &title,
            row.get(3).map_err(err)?,
            row.get(4).map_err(err)?,
        ) {
            updates.push((
                row.get::<_, i64>(0).map_err(err)?,
                names::kind(p, g.season),
                g,
            ));
        }
    }
    for (id, kind, g) in updates {
        db.execute(
            "UPDATE media SET title=?,season=?,episode=?,kind=?,unsure=? WHERE id=?",
            params![g.title, g.season, g.episode, kind, g.unsure, id],
        )
        .map_err(err)?;
    }
    Ok(())
}

/// Free overlapping source numbers inside the transaction, before moving any
/// files. A negative season only exists while the affected rows are in flight.
pub(crate) fn stage_numbers(
    tx: &rusqlite::Transaction<'_>,
    title: &str,
    season: i64,
    first: i64,
) -> Result<()> {
    tx.execute("UPDATE episode_ids SET season=-id WHERE id IN (
        SELECT episode_id FROM media WHERE title=?1 COLLATE NOCASE AND season=?2 AND episode>=?3 AND unsure=0
    )",params![title,season,first]).map_err(err)?;
    Ok(())
}
/// Call this after `stage_numbers`, in the same transaction.
pub(crate) fn finish_numbers(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    // A merge may have left an unused id behind. Foreign keys guard against
    // committing a partially moved group of files.
    tx.execute("DELETE FROM episode_ids WHERE season<0", [])
        .map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{change, init, memory, snapshot, upsert, Change};

    fn ids(db: &Connection) -> Vec<(i64, i64)> {
        snapshot(db)
            .unwrap()
            .items
            .iter()
            .map(|m| (m.series_id.unwrap(), m.episode_id.unwrap()))
            .collect()
    }

    #[test]
    fn correcting_a_special_as_a_regular_episode_rejoins_its_editions() {
        for following in [true, false] {
            let mut db = memory();
            let extra = upsert(&db, Path::new("Serie OVA 1.mkv"), None).unwrap();
            upsert(&db, Path::new("Serie - 01.mkv"), None).unwrap();
            let regular = ids(&db)[1];
            change(
                &mut db,
                extra,
                Change::Edit {
                    title: "Serie".into(),
                    season: 1,
                    episode: 1,
                    following,
                },
            )
            .unwrap();
            assert_eq!(ids(&db), [regular, regular]);
            assert!(snapshot(&db).unwrap().items[0].kind.is_empty());
        }
    }

    #[test]
    fn review_compound_files_without_sharing_history() {
        let mut db = memory();
        for name in [
            "Serie - 12.mkv",
            "Serie - 12.5.mkv",
            "Serie S01E12-E13.mkv",
            "Serie - 12v2 [1080p].mkv",
            "Serie - OP1.mkv",
            "Serie - ED1.mkv",
        ] {
            upsert(&db, Path::new(name), None).unwrap();
        }
        change(&mut db, 1, Change::Watched).unwrap();
        let items = snapshot(&db).unwrap().items;
        assert!(items[0].watched && items[3].watched);
        for m in &items[1..3] {
            assert!(m.unsure && !m.watched && m.episode_id.is_none());
        }
        assert_eq!((&*items[4].kind, &*items[5].kind), ("OP", "ED"));
        assert_ne!(items[4].episode_id, items[5].episode_id);
        // Simulate older guesses, including a manually corrected file.
        db.execute_batch(
            "DELETE FROM catalog_updates;
            UPDATE media SET title='Serie',episode=12,unsure=0,position=55 WHERE id=2;
            UPDATE media SET title='Otro',episode=7,unsure=0 WHERE id=3;",
        )
        .unwrap();
        init(&db).unwrap();
        let items = snapshot(&db).unwrap().items;
        assert!(items[1].unsure && items[1].episode_id.is_none());
        assert_eq!(items[1].position, 55.);
        assert!(!items[2].unsure && items[2].episode == 7);
        db.execute_batch("UPDATE media SET title='Serie',episode=12,unsure=0 WHERE id=2;")
            .unwrap();
        init(&db).unwrap();
        assert!(!snapshot(&db).unwrap().items[1].unsure);
    }
    #[test]
    fn splits_extras_but_keeps_editions_and_history_together() {
        let mut db = memory();
        for name in [
            "Serie NCOP1.mkv",
            "Serie NCED1.mkv",
            "Serie OVA 1.mkv",
            "Serie NCOP1 [1080p].mkv",
            "Serie (2008) - 01.mkv",
            "Serie (2024) - 01.mkv",
            "Serie/Part 2/01.mkv",
            "Otra/Part 2/01.mkv",
        ] {
            upsert(&db, Path::new(name), None).unwrap();
        }
        let before = ids(&db);
        assert_eq!(before[0], before[3]);
        assert_eq!(before[0].0, before[1].0);
        assert_ne!(before[0].1, before[1].1);
        assert_ne!(before[1].1, before[2].1);
        assert_ne!(before[4].0, before[5].0);
        assert_ne!(before[6].0, before[7].0);
        change(&mut db, 1, Change::Watched).unwrap();
        let watched: Vec<_> = snapshot(&db)
            .unwrap()
            .items
            .into_iter()
            .filter(|m| m.watched)
            .map(|m| m.id)
            .collect();
        assert_eq!(watched, [1, 4]);
        change(
            &mut db,
            1,
            Change::Rename {
                title: "Nueva".into(),
            },
        )
        .unwrap();
        init(&db).unwrap();
        assert_eq!(before, ids(&db));
    }

    #[test]
    fn renumbering_moves_both_editions_without_reusing_the_next_id() {
        let mut db = memory();
        for name in ["[A] Serie - 01.mkv", "[B] Serie - 01.mkv", "Serie - 02.mkv"] {
            upsert(&db, Path::new(name), None).unwrap();
        }
        let before = ids(&db);
        change(
            &mut db,
            1,
            Change::Edit {
                title: "Serie".into(),
                season: 1,
                episode: 2,
                following: true,
            },
        )
        .unwrap();
        assert_eq!(before, ids(&db));
        assert_eq!(snapshot(&db).unwrap().items[2].episode, 3);
        change(
            &mut db,
            1,
            Change::Edit {
                title: "Serie".into(),
                season: 1,
                episode: 9,
                following: false,
            },
        )
        .unwrap();
        let split = ids(&db);
        assert_ne!(split[0], split[1]);
        assert_eq!(split[1], before[1]);
    }

    #[test]
    fn migration_recovers_automatic_names_and_preserves_manual_edits() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA user_version=1;
        CREATE TABLE media(id INTEGER PRIMARY KEY,path TEXT UNIQUE COLLATE NOCASE,folder INTEGER,
            title TEXT,season INTEGER,episode INTEGER,position REAL DEFAULT 0,duration REAL DEFAULT 0,
            watched INTEGER DEFAULT 0,played INTEGER DEFAULT 0,missing INTEGER DEFAULT 0);
        INSERT INTO media(path,title,season,episode,position,played) VALUES
            ('Serie (2008) - 01.mkv','Serie',1,1,13,7),
            ('Serie (2024) - 01.mkv','Serie',1,1,22,8),
            ('Otra (2015) - 01.mkv','Mi nombre',3,4,99,9);").unwrap();
        init(&db).unwrap();
        let before = ids(&db);
        init(&db).unwrap();
        assert_eq!(ids(&db), before);
        assert_ne!(before[0].0, before[1].0);
        let items = snapshot(&db).unwrap().items;
        assert_eq!((items[0].position, items[1].played), (13., 8));
        assert_eq!(
            (items[2].title.as_str(), items[2].episode, items[2].position),
            ("Mi nombre", 4, 99.)
        );
    }
}

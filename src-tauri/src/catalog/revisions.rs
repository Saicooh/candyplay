//! The journal lives in the same transaction as each edit. Readers from any
//! connection can catch up, including after playback, without a per-window queue.
use super::{err, Result};
use rusqlite::Connection;

const RETAIN: i64 = 4096;

pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch(&format!(
        "
        CREATE TABLE IF NOT EXISTS catalog_changes (
            revision INTEGER PRIMARY KEY AUTOINCREMENT, file_id INTEGER
        );
        CREATE TRIGGER IF NOT EXISTS trim_changes AFTER INSERT ON catalog_changes
        WHEN new.revision % 256=0 BEGIN
            DELETE FROM catalog_changes WHERE revision<=new.revision-{RETAIN};
        END;
    "
    ))
    .map_err(err)?;
    for table in ["media", "series", "tracks", "folders", "seasons"] {
        for event in ["INSERT", "UPDATE", "DELETE"] {
            // NULL invalidates the small set of folder and series preferences.
            let id = match (table, event) {
                ("media", "DELETE") => "old.id",
                ("media", _) => "new.id",
                _ => "NULL",
            };
            let guard = if table == "media" && event == "UPDATE" {
                // Ignore no-op scans, internal id assignment and track probe data.
                "WHEN (new.path COLLATE BINARY,new.folder,new.title,new.season,new.episode,new.kind,new.position,
                    new.duration,new.watched,new.played,new.missing,new.reviewed,new.unsure,new.choice,new.sub,new.seconds)
                 IS NOT (old.path,old.folder,old.title,old.season,old.episode,old.kind,old.position,
                    old.duration,old.watched,old.played,old.missing,old.reviewed,old.unsure,old.choice,old.sub,old.seconds)"
            } else {
                ""
            };
            db.execute_batch(&format!(
                "CREATE TRIGGER IF NOT EXISTS changes_{table}_{event} AFTER {event} ON {table}
                {guard} BEGIN INSERT INTO catalog_changes(file_id) VALUES({id}); END;"
            ))
            .map_err(err)?;
        }
    }
    Ok(())
}

pub(super) fn range(db: &Connection, since: Option<i64>) -> Result<(i64, Option<i64>, bool)> {
    let revision: i64 = db
        .query_row(
            "SELECT COALESCE(MAX(revision),0) FROM catalog_changes",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    let base = since.filter(|n| (0..=revision).contains(n) && revision - n <= RETAIN);
    let metadata = match base {
        None => true,
        Some(n) => db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM catalog_changes WHERE revision>? AND file_id IS NULL)",
                [n],
                |r| r.get(0),
            )
            .map_err(err)?,
    };
    Ok((revision, base, metadata))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{
        change, connect, init, memory, open, progress, snapshot, snapshot_since, upsert, Change,
    };
    use std::path::Path;

    #[test]
    fn deltas_include_other_connections_deletes_and_series_changes() {
        let path = std::env::temp_dir().join(format!("{}.sqlite", uuid::Uuid::new_v4()));
        let a = open(&path).unwrap();
        init(&a).unwrap();
        let mut b = connect(&path).unwrap();
        let mut first = 0;
        for n in 1..=100 {
            let id = upsert(&a, Path::new(&format!("Test - {n:02}.mkv")), None).unwrap();
            if n == 1 {
                first = id
            }
        }
        let full = snapshot(&a).unwrap();
        progress(&b, first, 12., 200., false).unwrap();
        progress(&b, first, 23., 200., false).unwrap();
        let delta = snapshot_since(&a, Some(full.revision)).unwrap();
        assert_eq!(delta.base, Some(full.revision));
        assert!(!delta.metadata);
        assert_eq!(delta.items.len(), 1);
        assert_eq!(delta.items[0].position, 23.);
        assert!(
            serde_json::to_vec(&delta).unwrap().len() * 20
                < serde_json::to_vec(&full).unwrap().len()
        );
        change(&mut b, first, Change::Pause { on: true }).unwrap();
        change(&mut b, first, Change::Remove).unwrap();
        let next = snapshot_since(&a, Some(delta.revision)).unwrap();
        assert!(next.items.is_empty() && next.metadata && next.series[0].paused);
        assert_eq!(next.removed, [first]);
        let tx = b.transaction().unwrap();
        tx.execute("DELETE FROM media", []).unwrap();
        tx.rollback().unwrap();
        assert_eq!(snapshot(&a).unwrap().revision, next.revision);
        drop((a, b));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn expired_or_invalid_cursor_returns_a_full_snapshot() {
        let db = memory();
        upsert(&db, Path::new("Test - 01.mkv"), None).unwrap();
        db.execute(
            "WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM seq WHERE i<?)
            INSERT INTO catalog_changes(file_id) SELECT 1 FROM seq",
            [RETAIN + 512],
        )
        .unwrap();
        for cursor in [0, -1, i64::MAX] {
            let update = snapshot_since(&db, Some(cursor)).unwrap();
            assert!(update.base.is_none() && update.metadata && update.items.len() == 1);
        }
        let count: i64 = db
            .query_row("SELECT count(*) FROM catalog_changes", [], |r| r.get(0))
            .unwrap();
        assert!(count < RETAIN + 256);
    }
}

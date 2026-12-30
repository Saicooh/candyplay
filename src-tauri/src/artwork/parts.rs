use super::*;
use crate::catalog::{self, names::infer};
use rusqlite::TransactionBehavior;
use std::collections::BTreeSet;

#[derive(Deserialize)]
pub struct Part {
    id: u64,
    season: u32,
    start: u32,
    end: u32,
}

#[derive(Deserialize)]
pub struct Plan {
    title: String,
    season: u32,
    linked: u64,
    files: Vec<(i64, u32)>,
    parts: Vec<Part>,
}

#[tauri::command]
pub async fn apply_parts(state: State<'_, Library>, plan: Plan) -> Result<catalog::Snapshot> {
    let dir = state.dir().join("artwork");
    with_db(&state, move |db| {
        let mut entries = Vec::new();
        if plan.parts.is_empty() || plan.parts.len() > 20 {
            return Err(t("artwork.noMatch"));
        }
        for p in &plan.parts {
            let mut anime = providers::selected(&Selection {
                source: "anilist".into(),
                id: p.id,
            })?;
            if anime.selection.id != p.id
                || p.start == 0
                || p.end < p.start
                || anime.episodes != Some(u64::from(p.end - p.start + 1))
            {
                return Err(t("artwork.noMatch"));
            }
            download(&dir, &mut anime);
            entries.push(anime);
        }
        apply(db, plan, entries)?;
        catalog::snapshot(db)
    })
    .await
}

// Keep identity, progress and aliases intact. Install every mapping and its pinned entry
// together so the player never sees a partially renumbered series.
fn apply(db: &mut Connection, mut plan: Plan, entries: Vec<Anime>) -> Result<()> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(err)?;
    let error = || t("tracking.changed");
    let title = &plan.title;
    if plan.season == 0 || anilist_id(&tx, title, plan.season)? != Some(plan.linked) {
        return Err(error());
    }
    let files = rows(
        &tx,
        "SELECT id,episode,path FROM media WHERE title=? COLLATE NOCASE AND season=? AND NOT unsure ORDER BY id",
        params![title, plan.season],
        |r| Ok((r.get::<_,i64>(0)?,r.get::<_,u32>(1)?,r.get::<_,String>(2)?))
    )?;
    plan.files.sort_unstable();
    if files.is_empty() || !files.iter().map(|f| (f.0, f.1)).eq(plan.files) {
        return Err(error());
    }
    let mut last = 0;
    let mut targets = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for p in &plan.parts {
        if p.start <= last
            || p.season < plan.season
            || !targets.insert(p.season)
            || !ids.insert(p.id)
            || (p.season == plan.season && p.id != plan.linked)
        {
            return Err(error());
        }
        last = p.end;
        if p.season != plan.season {
            let conflict: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM media WHERE title=?1 COLLATE NOCASE AND season=?2
                    UNION ALL SELECT 1 FROM artwork WHERE title=?1 AND season=?2 AND pinned
                    UNION ALL SELECT 1 FROM seasons WHERE title=?1 AND season=?2)",
                    params![title, p.season],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if conflict {
                return Err(error());
            }
        }
    }
    // Never let a pending update silently switch to another remote entry.
    targets.insert(plan.season);
    for season in targets {
        let waiting: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM mal_pending WHERE title=?1 AND season=?2
             UNION ALL SELECT 1 FROM anilist_pending WHERE title=?1 AND season=?2)",
                params![title, season],
                |r| r.get(0),
            )
            .map_err(err)?;
        if waiting {
            return Err(t("artwork.pendingParts"));
        }
    }
    if let Some(part) = plan
        .parts
        .iter()
        .find(|p| p.season != plan.season || p.start != 1)
    {
        catalog::stage_numbers(&tx, title, i64::from(plan.season), i64::from(part.start))?;
    }
    let mut rules = BTreeSet::new();
    for (file, n, path) in files {
        let part = plan
            .parts
            .iter()
            .find(|p| p.start <= n && n <= p.end)
            .ok_or_else(error)?;
        if part.season == plan.season && part.start == 1 {
            continue;
        }
        let g = infer(Path::new(&path));
        let number = n - part.start + 1;
        if !g.unsure {
            let origin = g.episode - i64::from(number) + 1;
            if origin > 0 && rules.insert((g.season, origin, part.season)) {
                if g.title.to_lowercase() != title.to_lowercase() {
                    let known:bool=tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM aliases WHERE name=? AND title=? COLLATE NOCASE)",
                        params![g.title,title],|r|r.get(0)
                    ).map_err(err)?;
                    if !known {
                        return Err(error());
                    }
                }
                tx.execute(
                    "INSERT OR REPLACE INTO numbering(title,season,first,to_season,to_first) VALUES(?,?,?,?,1)",
                    params![title,g.season,origin,part.season]
                ).map_err(err)?;
            }
        }
        tx.execute(
            "UPDATE media SET season=?,episode=? WHERE id=?",
            params![part.season, number, file],
        )
        .map_err(err)?;
    }
    catalog::finish_numbers(&tx)?;
    for (part, entry) in plan.parts.iter().zip(entries) {
        if part.season != plan.season {
            save(&tx, title, part.season, &Some(entry), true, false)?;
        }
    }
    tx.commit().map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_preserves_progress_and_routes_new_files_to_the_right_entry() {
        let mut db = catalog::memory();
        let anime = |id| Anime {
            selection: Selection {
                source: "anilist".into(),
                id,
            },
            mal_id: Some(id + 100),
            ..Default::default()
        };
        save(&db, "Serie", 1, &Some(anime(1)), true, false).unwrap();
        let first = catalog::upsert(&db, Path::new("D:/Serie - 12.mkv"), None).unwrap();
        let part = catalog::upsert(&db, Path::new("D:/Serie - 13.mkv"), None).unwrap();
        catalog::progress(&db, part, 23., 100., false).unwrap();
        let plan = || Plan {
            title: "Serie".into(),
            season: 1,
            linked: 1,
            files: vec![(first, 12), (part, 13)],
            parts: vec![
                Part {
                    id: 1,
                    season: 1,
                    start: 1,
                    end: 12,
                },
                Part {
                    id: 2,
                    season: 2,
                    start: 13,
                    end: 24,
                },
            ],
        };
        for (table, season) in [("mal_pending", 1), ("anilist_pending", 2)] {
            db.execute(
                &format!(
                    "INSERT INTO {table}(account,title,season,episode) VALUES(1,'Serie',?,13)"
                ),
                [season],
            )
            .unwrap();
            assert!(apply(&mut db, plan(), vec![anime(1), anime(2)]).is_err());
            assert_eq!(anilist_id(&db, "Serie", 2).unwrap(), None);
            db.execute(&format!("DELETE FROM {table}"), []).unwrap();
        }
        let mut stale = plan();
        stale.files.pop();
        assert!(apply(&mut db, stale, vec![anime(1), anime(2)]).is_err());
        apply(&mut db, plan(), vec![anime(1), anime(2)]).unwrap();
        let later = catalog::upsert(&db, Path::new("D:/Serie - 14.mkv"), None).unwrap();
        let snapshot = catalog::snapshot(&db).unwrap();
        let m = snapshot.items.iter().find(|m| m.id == part).unwrap();
        assert_eq!((m.season, m.episode, m.position), (2, 1, 23.));
        let m = snapshot.items.iter().find(|m| m.id == later).unwrap();
        assert_eq!((m.season, m.episode), (2, 2));
        assert_eq!(anilist_id(&db, "Serie", 2).unwrap(), Some(2));
    }
}

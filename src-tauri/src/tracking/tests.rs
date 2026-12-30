use super::*;
use crate::catalog::{change, memory, progress, upsert, Change};
use serde_json::json;
use std::path::Path;

pub(super) fn played(episode: u32) -> Playback {
    Playback {
        episode,
        first_on: (episode == 1).then(|| "2026-04-06".into()),
        watched_on: Some("2026-04-06".into()),
    }
}

#[test]
fn manual_approval_is_scoped_to_the_preview() {
    let db = memory();
    match_season(&db);
    let id = upsert(&db, Path::new("D:/Serie S02E05.mkv"), None).unwrap();
    progress(&db, id, 90., 100., false).unwrap();
    assert!(Mal.enqueue(&db, 1, id, 80).unwrap());
    let mut approval = Approval {
        account: 1,
        title: "Serie".into(),
        season: 2,
        episode: 4,
        discard: false,
    };
    let check = |a: &Approval| {
        Mal.send_pending(&db, 1, &mut Changes::default(), Some(a), |_, _| {
            panic!("unexpected upload")
        })
        .unwrap();
        Mal.pending(&db, 1).unwrap().len()
    };
    assert_eq!(check(&approval), 1);
    approval.episode = 5;
    approval.account = 2;
    assert_eq!(check(&approval), 1);
    approval.account = 1;
    approval.discard = true;
    assert_eq!(check(&approval), 0);
}

#[test]
fn import_keeps_dates_and_rolls_back_when_playback_started() {
    let mut db = memory();
    match_season(&db);
    let first = upsert(&db, Path::new("D:/Serie S02E01.mkv"), None).unwrap();
    let second = upsert(&db, Path::new("D:/Serie S02E02.mkv"), None).unwrap();
    progress(&db, second, 30., 100., false).unwrap();
    let import = |db: &mut Connection, items: &[(i64, u32)]| {
        catalog::import_progress(db, "Serie", 2, 17, items)
    };
    assert!(import(&mut db, &[(first, 1), (second, 2)]).is_err());
    assert!(!catalog::snapshot(&db)
        .unwrap()
        .items
        .iter()
        .any(|m| m.watched));
    let receipt = import(&mut db, &[(first, 1)]).unwrap();
    let snapshot = catalog::snapshot(&db).unwrap();
    let item = snapshot.items.iter().find(|m| m.id == first).unwrap();
    assert!(item.watched);
    assert_eq!(item.played, 0);
    assert!(Mal.pending(&db, 1).unwrap().is_empty());
    catalog::undo_import(&mut db, &receipt).unwrap();
    assert!(catalog::undo_import(&mut db, &receipt).is_err());
    let third = upsert(&db, Path::new("D:/Serie S02E03.mkv"), None).unwrap();
    let receipt = import(&mut db, &[(first, 1), (third, 3)]).unwrap();
    progress(&db, third, 42., 100., false).unwrap();
    assert!(catalog::undo_import(&mut db, &receipt).is_err());
    assert!(
        catalog::snapshot(&db)
            .unwrap()
            .items
            .iter()
            .find(|m| m.id == first)
            .unwrap()
            .watched
    );
}

#[test]
fn offline_updates_keep_the_threshold_used_during_playback() {
    let db = memory();
    match_season(&db);
    let id = upsert(&db, Path::new("D:/Serie S02E05.mkv"), None).unwrap();
    progress(&db, id, 60., 100., false).unwrap();
    assert_eq!(threshold(None), 80);
    assert_eq!(threshold(Some(101)), 80);
    assert!(!Mal.enqueue(&db, 1, id, 61).unwrap());
    assert!(Mal.enqueue(&db, 1, id, 60).unwrap());
    assert!(Mal.drain(&db, 1, |_, _| Err("offline".into())).is_err());
    let mut sent = Vec::new();
    Mal.drain(&db, 1, |code, playback| {
        sent.push(playback.episode);
        Ok(activity::Activity {
            media_id: code,
            status: None,
            progress: 0,
            total: Some(12),
            details: Default::default(),
            revision: None,
        }
        .advance(playback))
    })
    .unwrap();
    assert_eq!(sent, [5]);
    let receipts = serde_json::to_value(undo::recent(Mal, 1)).unwrap();
    let key = receipts[0]["key"].as_u64().unwrap();
    assert_eq!(receipts[0]["after"]["progress"], 5);
    assert!(undo::lookup(AniList, 1, key).is_err());
    assert!(undo::lookup(Mal, 2, key).is_err());
    assert!(undo::lookup(Mal, 1, key).is_ok());
    undo::forget(Mal, 1, Some(901));
    assert!(undo::lookup(Mal, 1, key).is_err());
}

fn finish(db: &Connection, n: u32) -> i64 {
    let id = upsert(db, Path::new(&format!("D:/Serie S02E{n:02}.mkv")), None).unwrap();
    assert!(progress(db, id, 100., 100., true).unwrap());
    id
}

fn match_season(db: &Connection) {
    let data = json!({"selection":{"source":"anilist","id":17},"malId":901});
    db.execute(
        "INSERT INTO artwork(title,season,data,pinned) VALUES('Serie',2,?,1)",
        [data.to_string()],
    )
    .unwrap();
}

#[test]
fn upgrading_an_undated_queue_does_not_invent_a_viewing_date() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE mal_pending(account INTEGER, title TEXT COLLATE NOCASE, season INTEGER,
            episode INTEGER, threshold INTEGER, PRIMARY KEY(account,title,season,episode));
         INSERT INTO mal_pending VALUES(1,'Serie',2,1,75);",
    )
    .unwrap();
    crate::catalog::init(&db).unwrap();
    let pending = Mal.pending(&db, 1).unwrap();
    let playback = &pending[0].playback;
    assert_eq!(playback.episode, 1);
    assert!(playback.first_on.is_none() && playback.watched_on.is_none());
}

#[test]
fn marking_a_season_queues_its_last_episode_without_dates() {
    let mut db = memory();
    match_season(&db);
    let mut last = 0;
    for n in 1..=12 {
        last = upsert(&db, Path::new(&format!("D:/Serie S02E{n:02}.mkv")), None).unwrap();
    }
    crate::catalog::watched_through(&mut db, last).unwrap();
    assert!(AniList.queue(&db, 1, last, 100, false).unwrap());
    let mut sent = 0;
    AniList
        .drain(&db, 1, |_, playback| {
            sent += 1;
            assert_eq!(playback.episode, 12);
            assert!(playback.first_on.is_none() && playback.watched_on.is_none());
            Ok(Outcome::Unchanged)
        })
        .unwrap();
    assert_eq!(sent, 1);
}

#[test]
fn offline_sync_keeps_local_dates_for_the_first_and_final_episodes() {
    let db = memory();
    match_season(&db);
    for (episode, local_time) in [
        (1, "2026-04-06 23:55:00"),
        (12, "2026-04-14 00:10:00"),
        (7, "2026-04-15 10:00:00"),
    ] {
        let id = finish(&db, episode);
        db.execute(
            "UPDATE media SET played=unixepoch(?,'utc')*1000 WHERE id=?",
            params![local_time, id],
        )
        .unwrap();
        for provider in PROVIDERS {
            assert!(provider.enqueue(&db, 1, id, 80).unwrap());
        }
        db.execute("UPDATE media SET played=unixepoch()*1000 WHERE id=?", [id])
            .unwrap();
        for provider in PROVIDERS {
            assert!(!provider.enqueue(&db, 1, id, 80).unwrap());
        }
    }
    for provider in PROVIDERS {
        assert!(provider
            .drain(&db, 1, |_, _| Err("offline".into()))
            .is_err());
        assert_eq!(
            serde_json::to_value(provider.pending(&db, 1).unwrap()).unwrap(),
            json!([{"title":"Serie","season":2,"episode":12}])
        );
        let mut sent = 0;
        provider
            .drain(&db, 1, |media_id, playback| {
                sent += 1;
                let current = activity::Activity {
                    media_id,
                    status: Some(activity::WatchState::Pending),
                    progress: 0,
                    total: Some(12),
                    details: Default::default(),
                    revision: None,
                };
                let Outcome::Set(update) = current.advance(playback) else {
                    panic!("expected a completion");
                };
                assert_eq!(update.after.details.start, "2026-04-06");
                assert_eq!(update.after.details.finish, "2026-04-14");
                Ok(Outcome::Unchanged)
            })
            .unwrap();
        assert_eq!(sent, 1);
    }
}

#[test]
fn an_episode_is_queued_at_80_percent_and_dropped_if_reset() {
    let mut db = memory();
    match_season(&db);
    let id = upsert(&db, Path::new("D:/Serie S02E05.mkv"), None).unwrap();
    progress(&db, id, 0., 0., false).unwrap();
    assert!(!Mal.enqueue(&db, 1, id, 80).unwrap());
    progress(&db, id, 1151., 1440., false).unwrap();
    assert!(!Mal.enqueue(&db, 1, id, 80).unwrap());
    progress(&db, id, 1152., 1440., false).unwrap();
    assert!(Mal.enqueue(&db, 1, id, 80).unwrap());
    assert!(Mal.drain(&db, 1, |_, _| Err("offline".into())).is_err());
    assert_eq!(Mal.pending(&db, 1).unwrap().len(), 1);
    let mut sent = Vec::new();
    Mal.drain(&db, 1, |id, playback| {
        sent.push((id, playback.episode));
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert_eq!(sent, [(901, 5)]);
    assert!(Mal.enqueue(&db, 1, id, 80).unwrap());
    change(&mut db, id, Change::Reset).unwrap();
    Mal.drain(&db, 1, |_, _| panic!()).unwrap();
    assert!(Mal.pending(&db, 1).unwrap().is_empty());
}

#[test]
fn retry_is_scoped_to_account_and_season() {
    let mut db = memory();
    let first = finish(&db, 3);
    assert!(Mal.enqueue(&db, 1, first, 80).unwrap());
    assert!(!Mal.enqueue(&db, 1, first, 80).unwrap());
    assert!(Mal.enqueue(&db, 1, finish(&db, 4), 80).unwrap());
    assert!(Mal.enqueue(&db, 2, finish(&db, 5), 80).unwrap());
    assert!(Mal.drain(&db, 1, |_, _| panic!()).unwrap().is_some());
    match_season(&db);
    assert!(Mal.drain(&db, 1, |_, _| Err("offline".into())).is_err());
    change(
        &mut db,
        first,
        Change::Rename {
            title: "Nueva".into(),
        },
    )
    .unwrap();
    assert_eq!(Mal.pending(&db, 1).unwrap()[0].title, "Nueva");
    let mut sent = vec![];
    Mal.drain(&db, 1, |id, playback| {
        sent.push((id, playback.episode));
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert_eq!(sent, [(901, 4)]);
    assert!(Mal.pending(&db, 1).unwrap().is_empty());
    assert_eq!(Mal.pending(&db, 2).unwrap()[0].playback.episode, 5);
    Mal.drain(&db, 2, |_, _| Ok(Outcome::Unchanged)).unwrap();
    assert!(Mal.pending(&db, 2).unwrap().is_empty());
}

#[test]
fn an_unmatched_season_does_not_block_another() {
    let db = memory();
    match_season(&db);
    Mal.enqueue(&db, 1, finish(&db, 2), 80).unwrap();
    let id = upsert(&db, Path::new("D:/Another S01E01.mkv"), None).unwrap();
    progress(&db, id, 100., 100., true).unwrap();
    Mal.enqueue(&db, 1, id, 80).unwrap();
    db.execute(
        "INSERT INTO artwork(title,season,data,pinned) VALUES('Another',1,?,1)",
        [json!({"selection":{"source":"anilist","id":33},"malId":7}).to_string()],
    )
    .unwrap();
    let result = Mal
        .drain(&db, 1, |id, _| {
            Ok(if id == 7 {
                Outcome::Missing
            } else {
                Outcome::Unchanged
            })
        })
        .unwrap();
    assert!(result.is_some());
    let remaining = Mal.pending(&db, 1).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].title, "Another");
}

#[test]
fn corrections_and_local_only_are_respected() {
    let mut db = memory();
    match_season(&db);
    let id = finish(&db, 3);
    assert!(Mal.enqueue(&db, 1, id, 80).unwrap());
    assert!(Mal
        .drain(&db, 1, |_, _| Ok(Outcome::OutOfRange))
        .unwrap()
        .is_some());
    assert_eq!(Mal.pending(&db, 1).unwrap().len(), 1);
    change(&mut db, id, Change::Reset).unwrap();
    Mal.drain(&db, 1, |_, _| panic!()).unwrap();
    assert!(Mal.pending(&db, 1).unwrap().is_empty());
    let id = finish(&db, 4);
    db.execute("UPDATE artwork SET data='null'", []).unwrap();
    assert!(!Mal.enqueue(&db, 1, id, 80).unwrap());
    db.execute("DELETE FROM artwork", []).unwrap();
    for field in ["unsure=1", "unsure=0,episode=0", "episode=4,season=0"] {
        db.execute(&format!("UPDATE media SET {field} WHERE id=?"), [id])
            .unwrap();
        assert!(!Mal.enqueue(&db, 1, id, 80).unwrap());
    }
}

#[test]
fn a_newer_completion_survives_an_in_flight_update() {
    let db = memory();
    match_season(&db);
    Mal.enqueue(&db, 1, finish(&db, 3), 80).unwrap();
    Mal.drain(&db, 1, |_, playback| {
        assert_eq!(playback.episode, 3);
        Mal.enqueue(&db, 1, finish(&db, 4), 80)?;
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert_eq!(Mal.pending(&db, 1).unwrap()[0].playback.episode, 4);
}

#[test]
fn the_same_user_number_has_independent_lists_and_media_ids() {
    let db = memory();
    match_season(&db);
    let episode = finish(&db, 3);
    for provider in PROVIDERS {
        assert!(provider.enqueue(&db, 7, episode, 80).unwrap());
    }
    assert!(AniList.drain(&db, 7, |_, _| Err("offline".into())).is_err());
    Mal.drain(&db, 7, |id, playback| {
        assert_eq!((id, playback.episode), (901, 3));
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert!(Mal.pending(&db, 7).unwrap().is_empty());
    assert_eq!(AniList.pending(&db, 7).unwrap().len(), 1);
    AniList
        .drain(&db, 7, |id, playback| {
            assert_eq!((id, playback.episode), (17, 3));
            Ok(Outcome::Unchanged)
        })
        .unwrap();
    assert!(AniList.pending(&db, 7).unwrap().is_empty());
}

#[test]
fn a_shared_poster_is_not_a_season_match_but_anilist_does_not_require_a_mal_id() {
    let db = memory();
    let id = finish(&db, 2);
    assert!(AniList.enqueue(&db, 1, id, 80).unwrap());
    let entry = |source: &str, alias: &str| {
        json!({
            "selection":{"source":source,"id":17}, "aliases":[alias], "format":"TV"
        })
    };
    for (source, alias, pinned) in [
        ("anilist", "Serie", false),
        ("tv", "Serie 2nd Season", true),
    ] {
        db.execute(
            "INSERT OR REPLACE INTO artwork(title,season,data,pinned) VALUES('Serie',2,?,?)",
            params![entry(source, alias).to_string(), pinned],
        )
        .unwrap();
        assert!(AniList.drain(&db, 1, |_, _| panic!()).unwrap().is_some());
    }
    db.execute(
        "UPDATE artwork SET data=?,pinned=0",
        [entry("anilist", "Serie 2nd Season").to_string()],
    )
    .unwrap();
    AniList
        .drain(&db, 1, |id, playback| {
            assert_eq!((id, playback.episode), (17, 2));
            Ok(Outcome::Unchanged)
        })
        .unwrap();
    assert!(AniList.pending(&db, 1).unwrap().is_empty());
}

#[cfg(windows)]
#[test]
fn anilist_session_renewal_and_disconnect_only_affect_its_own_queue() {
    let db = memory();
    let account = |id| Account {
        id,
        name: "Test".into(),
        client_id: "123".into(),
        token: "test-credential".into(),
    };
    let episode = finish(&db, 3);
    Mal.enqueue(&db, 7, episode, 80).unwrap();
    AniList.connect(&db, account(7)).unwrap();
    assert!(AniList.record(&db, episode, 80).unwrap());
    let status = AniList.connect(&db, account(7)).unwrap();
    assert_eq!(status.pending.len(), 1);
    assert_eq!(serde_json::to_value(&status).unwrap()["accountId"], 7);
    assert_eq!(AniList.activity_account(7).unwrap().id, 7);
    assert!(!serde_json::to_string(&status)
        .unwrap()
        .contains("test-credential"));
    assert!(AniList.connect(&db, account(8)).unwrap().pending.is_empty());
    assert!(AniList.activity_account(7).is_err());
    assert!(AniList.pending(&db, 7).unwrap().is_empty());
    assert!(AniList.record(&db, episode, 80).unwrap());
    assert!(AniList.disconnect(&db).unwrap().user.is_none());
    assert!(AniList.activity_account(8).is_err());
    assert!(AniList.pending(&db, 8).unwrap().is_empty());
    assert_eq!(Mal.pending(&db, 7).unwrap().len(), 1);
    assert!(!AniList.record(&db, episode, 80).unwrap());
}

use super::*;
use crate::catalog::{change, memory, progress, upsert, Change};
use serde_json::json;
use std::path::Path;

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
    Mal.drain(&db, 1, |code, episode| {
        sent.push(episode);
        Ok(activity::Activity {
            media_id: code,
            status: None,
            progress: 0,
            total: Some(12),
            details: Default::default(),
            revision: None,
        }
        .advance(episode))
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
    Mal.drain(&db, 1, |id, n| {
        sent.push((id, n));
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
    Mal.drain(&db, 1, |id, n| {
        sent.push((id, n));
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert_eq!(sent, [(901, 4)]);
    assert!(Mal.pending(&db, 1).unwrap().is_empty());
    assert_eq!(Mal.pending(&db, 2).unwrap()[0].episode, 5);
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
    Mal.drain(&db, 1, |_, n| {
        assert_eq!(n, 3);
        Mal.enqueue(&db, 1, finish(&db, 4), 80)?;
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert_eq!(Mal.pending(&db, 1).unwrap()[0].episode, 4);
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
    Mal.drain(&db, 7, |id, n| {
        assert_eq!((id, n), (901, 3));
        Ok(Outcome::Unchanged)
    })
    .unwrap();
    assert!(Mal.pending(&db, 7).unwrap().is_empty());
    assert_eq!(AniList.pending(&db, 7).unwrap().len(), 1);
    AniList
        .drain(&db, 7, |id, n| {
            assert_eq!((id, n), (17, 3));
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
        .drain(&db, 1, |id, n| {
            assert_eq!((id, n), (17, 2));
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

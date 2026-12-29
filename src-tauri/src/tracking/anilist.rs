use super::{
    activity::{Activity, Change, WatchState},
    auth::Grant,
    Account, Outcome,
};
use crate::{
    artwork::{authenticated_graphql, interactive_graphql},
    catalog::Result,
    texts::t,
};
use serde::Deserialize;
use serde_json::{json, Value};

const VIEWER: &str = "query { Viewer { id name } }";
const MEDIA: &str = "query($id: Int!) {
    Viewer { id }
    Media(id: $id, type: ANIME, isAdult: false) {
        id episodes nextAiringEpisode { episode } mediaListEntry { id status progress }
    }
}";
const SAVE: &str = "mutation($entry: Int, $id: Int!, $progress: Int!, $status: MediaListStatus!) {
    SaveMediaListEntry(id: $entry, mediaId: $id, progress: $progress, status: $status) {
        mediaId status progress
    }
}";
const SAVE_STATUS: &str = "mutation($entry: Int, $id: Int!, $status: MediaListStatus!) {
    SaveMediaListEntry(id: $entry, mediaId: $id, status: $status) {
        mediaId status progress
    }
}";

fn invalid() -> String {
    t("anilist.failed")
}

pub fn login(grant: Grant) -> Result<Account> {
    let result = authenticated_graphql(&grant.value, json!({"query": VIEWER}))?;
    let viewer = &result["data"]["Viewer"];
    let id = viewer["id"]
        .as_u64()
        .filter(|&n| n > 0)
        .ok_or_else(invalid)?;
    let name = viewer["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(invalid)?;
    Ok(Account {
        id,
        name: name.into(),
        client_id: grant.client_id,
        token: grant.value,
    })
}

#[derive(Deserialize)]
struct Entry {
    id: u64,
    status: String,
    progress: u32,
}

struct Media {
    total: u32,
    next: Option<u64>,
    entry: Option<Entry>,
}

fn read_media(user: u64, id: u64, result: Value) -> Result<Option<Media>> {
    if result.is_null() {
        return Ok(None);
    }
    let data = &result["data"];
    if data["Viewer"]["id"] != user {
        return Err(t("anilist.expired"));
    }
    let media = &data["Media"];
    if media["id"] != id {
        return Err(invalid());
    }
    // A null total is valid for an ongoing series. Missing fields indicate a partial response.
    let total =
        serde_json::from_value::<Option<u32>>(media.get("episodes").ok_or_else(invalid)?.clone())
            .map_err(|_| invalid())?
            .unwrap_or(0);
    let next = media["nextAiringEpisode"]["episode"]
        .as_u64()
        .filter(|_| total == 0);
    let entry: Option<Entry> =
        serde_json::from_value(media.get("mediaListEntry").ok_or_else(invalid)?.clone())
            .map_err(|_| invalid())?;
    if entry.as_ref().is_some_and(|entry| entry.id == 0) {
        return Err(invalid());
    }
    Ok(Some(Media { total, next, entry }))
}

// AniList rejects a null entry ID, so leave it out when adding an anime.
fn save(entry: Option<&Entry>, id: u64, status: &str, progress: Option<u32>) -> Value {
    let mut variables = json!({"id": id, "status": status});
    if let Some(entry) = entry {
        variables["entry"] = json!(entry.id);
    }
    if let Some(progress) = progress {
        variables["progress"] = json!(progress);
    }
    let query = if progress.is_some() {
        SAVE
    } else {
        SAVE_STATUS
    };
    json!({"query": query, "variables": variables})
}

const STATES: [(WatchState, &str); 6] = [
    (WatchState::Pending, "PLANNING"),
    (WatchState::Watching, "CURRENT"),
    (WatchState::Paused, "PAUSED"),
    (WatchState::Dropped, "DROPPED"),
    (WatchState::Finished, "COMPLETED"),
    (WatchState::Rewatching, "REPEATING"),
];

pub(super) fn activity(account: &Account, id: u64, change: Option<Change>) -> Result<Activity> {
    edit(account.id, id, change, |body| {
        interactive_graphql(&account.token, body)
    })
}

fn edit(
    user: u64,
    id: u64,
    change: Option<Change>,
    mut request: impl FnMut(Value) -> Result<Value>,
) -> Result<Activity> {
    let result = request(json!({"query": MEDIA, "variables": {"id": id}}))?;
    let media = read_media(user, id, result)?.ok_or_else(|| t("tracking.missing"))?;
    let status = media
        .entry
        .as_ref()
        .map(|e| {
            STATES
                .iter()
                .find(|(_, value)| *value == e.status)
                .map(|&(state, _)| state)
                .ok_or_else(invalid)
        })
        .transpose()?;
    let current = Activity {
        media_id: id,
        status,
        progress: media.entry.as_ref().map_or(0, |e| e.progress),
        total: (media.total > 0).then_some(media.total),
    };
    let Some(target) = current.requested(change)? else {
        return Ok(current);
    };
    let (_, value) = STATES
        .iter()
        .find(|(state, _)| *state == target)
        .ok_or_else(invalid)?;
    // Leave score, dates and repeat count to the service.
    // Finishing an anime sends its total so the entry does not keep a partial count.
    let total = (target == WatchState::Finished)
        .then_some(current.total)
        .flatten();
    let saved = request(save(media.entry.as_ref(), id, value, total))?;
    let list = &saved["data"]["SaveMediaListEntry"];
    if list["mediaId"] != id || list["status"] != *value {
        return Err(invalid());
    }
    let progress = serde_json::from_value(list["progress"].clone()).map_err(|_| invalid())?;
    Ok(Activity {
        status: Some(target),
        progress,
        ..current
    })
}

pub fn advance(account: &Account, id: u64, episode: u32) -> Result<Outcome> {
    update(account.id, id, episode, |body| {
        authenticated_graphql(&account.token, body)
    })
}

fn update(
    user: u64,
    id: u64,
    episode: u32,
    mut request: impl FnMut(Value) -> Result<Value>,
) -> Result<Outcome> {
    let result = request(json!({"query": MEDIA, "variables": {"id": id}}))?;
    let Some(Media { total, next, entry }) = read_media(user, id, result)? else {
        return Ok(Outcome::Missing);
    };
    // Without a total, a wrong number in a file name could mark episodes that have not aired.
    let last = next
        .map(|n| n.saturating_sub(1))
        .or((total > 0).then_some(u64::from(total)));
    if episode == 0 || last.is_some_and(|last| u64::from(episode) > last) {
        return Ok(Outcome::OutOfRange);
    }
    if let Some(list) = &entry {
        if list.progress >= episode || matches!(list.status.as_str(), "COMPLETED" | "REPEATING") {
            return Ok(Outcome::Unchanged);
        }
        if !matches!(
            list.status.as_str(),
            "CURRENT" | "PAUSED" | "DROPPED" | "PLANNING"
        ) {
            return Err(invalid());
        }
    }
    let status = if total == episode {
        "COMPLETED"
    } else {
        "CURRENT"
    };
    let saved = request(save(entry.as_ref(), id, status, Some(episode)))?;
    let list = &saved["data"]["SaveMediaListEntry"];
    if list["mediaId"] != id || list["progress"] != episode || list["status"] != status {
        return Err(invalid());
    }
    Ok(Outcome::Set(status))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(episodes: Value, entry: Value) -> Value {
        json!({"data": {"Viewer":{"id":7}, "Media": {
            "id":17, "episodes":episodes, "mediaListEntry":entry
        }}})
    }

    #[test]
    fn list_activity_reads_and_writes_status_without_sending_progress() {
        for (target, value) in [
            (WatchState::Pending, "PLANNING"),
            (WatchState::Watching, "CURRENT"),
            (WatchState::Paused, "PAUSED"),
            (WatchState::Dropped, "DROPPED"),
            (WatchState::Finished, "COMPLETED"),
            (WatchState::Rewatching, "REPEATING"),
        ] {
            let entry = json!({"id":99,"status":value,"progress":3});
            let current = edit(7, 17, None, |body| {
                assert_eq!(body["query"], MEDIA);
                Ok(response(json!(12), entry.clone()))
            })
            .unwrap();
            assert_eq!(current.status, Some(target));
            assert_eq!(current.progress, 3);
            let empty = edit(7, 17, None, |_| Ok(response(Value::Null, Value::Null))).unwrap();
            assert_eq!((empty.status, empty.total, empty.progress), (None, None, 0));
            let change = Some(Change {
                before: empty,
                status: target,
            });
            let mut calls = Vec::new();
            let saved = edit(7, 17, change, |body| {
                calls.push(body);
                Ok(if calls.len() == 1 {
                    response(Value::Null, Value::Null)
                } else {
                    json!({"data":{"SaveMediaListEntry":{"mediaId":17,"status":value,"progress":0}}})
                })
            }).unwrap();
            assert_eq!(saved.status, Some(target));
            assert_eq!(
                calls,
                [
                    json!({"query":MEDIA, "variables":{"id":17}}),
                    json!({"query":SAVE_STATUS, "variables":{"id":17, "status":value}})
                ]
            );
            assert!(!SAVE_STATUS.contains("progress:"));
        }
    }

    #[test]
    fn finishing_an_anime_sends_its_known_total() {
        let entry = json!({"id":99,"status":"CURRENT","progress":5});
        let read = || response(json!(12), entry.clone());
        let change = Some(Change {
            before: edit(7, 17, None, |_| Ok(read())).unwrap(),
            status: WatchState::Finished,
        });
        let saved = edit(7, 17, change, |body| {
            if body["query"] == MEDIA {
                return Ok(read());
            }
            assert_eq!(
                body,
                json!({"query":SAVE, "variables":{"entry":99, "id":17, "status":"COMPLETED", "progress":12}})
            );
            Ok(json!({"data":{"SaveMediaListEntry":{"mediaId":17,"status":"COMPLETED","progress":12}}}))
        })
        .unwrap();
        assert_eq!(
            (saved.status, saved.progress),
            (Some(WatchState::Finished), 12)
        );
    }

    #[test]
    fn editing_rechecks_progress_and_rejects_wrong_or_incomplete_entries() {
        let reading = |n| response(json!(12), json!({"id":99,"status":"CURRENT","progress":n}));
        let change = || {
            Some(Change {
                before: Activity {
                    media_id: 17,
                    status: Some(WatchState::Watching),
                    progress: 5,
                    total: Some(12),
                },
                status: WatchState::Paused,
            })
        };
        for result in [
            reading(6),
            response(json!(12), Value::Null),
            response(json!(12), json!({"id":99,"status":"UNKNOWN","progress":5})),
            response(json!(12), json!({"id":99,"status":"DROPPED","progress":5})),
            response(json!(12), json!({"id":0,"status":"CURRENT","progress":5})),
            Value::Null,
        ] {
            assert!(edit(7, 17, change(), |body| {
                assert_eq!(body["query"], MEDIA);
                Ok(result.clone())
            })
            .is_err());
        }
        for (media_id, status, progress, ok) in [
            (17, "PAUSED", json!(5), true),
            (17, "PAUSED", Value::Null, false),
            (17, "CURRENT", json!(5), false),
            (18, "PAUSED", json!(5), false),
        ] {
            let result = edit(7, 17, change(), |body| {
                if body["query"] == MEDIA {
                    return Ok(reading(5));
                }
                assert_eq!(
                    body["variables"],
                    json!({"id":17,"entry":99,"status":"PAUSED"})
                );
                Ok(
                    json!({"data":{"SaveMediaListEntry":{"mediaId":media_id,"status":status,"progress":progress}}}),
                )
            });
            assert_eq!(result.is_ok(), ok);
        }
    }

    #[test]
    fn creates_and_advances_by_absolute_episode_number() {
        for (episodes, entry, episode, status) in [
            (Value::Null, Value::Null, 8, "CURRENT"),
            (
                json!(12),
                json!({"id":99, "status":"CURRENT", "progress":10}),
                12,
                "COMPLETED",
            ),
            (
                json!(12),
                json!({"id":99, "status":"PLANNING", "progress":0}),
                4,
                "CURRENT",
            ),
        ] {
            let mut variables = json!({"id":17, "progress":episode, "status":status});
            if !entry.is_null() {
                variables["entry"] = entry["id"].clone();
            }
            let mut calls = Vec::new();
            let outcome = update(7,17,episode, |body| {
                calls.push(body);
                Ok(if calls.len() == 1 {
                    response(episodes.clone(), entry.clone())
                } else {
                    json!({"data":{"SaveMediaListEntry": {"mediaId":17, "progress":episode, "status":status}}})
                })
            }).unwrap();
            assert_eq!(outcome, Outcome::Set(status));
            assert_eq!(
                calls,
                [
                    json!({"query":MEDIA, "variables":{"id":17}}),
                    json!({"query":SAVE, "variables":variables}),
                ]
            );
        }
    }

    #[test]
    fn never_overwrites_existing_progress_or_a_rewatch() {
        for (status, n) in [
            ("CURRENT", 5),
            ("CURRENT", 7),
            ("COMPLETED", 0),
            ("REPEATING", 1),
        ] {
            let result = update(7, 17, 5, |body| {
                assert_eq!(body["query"], MEDIA);
                Ok(response(
                    json!(12),
                    json!({"id":99, "status":status, "progress":n}),
                ))
            })
            .unwrap();
            assert_eq!(result, Outcome::Unchanged);
        }
        assert_eq!(
            update(7, 17, 13, |_| Ok(response(json!(12), Value::Null))).unwrap(),
            Outcome::OutOfRange
        );
        let mut airing = response(Value::Null, Value::Null);
        airing["data"]["Media"]["nextAiringEpisode"] = json!({"episode": 9});
        for episode in [9, 9999] {
            assert_eq!(
                update(7, 17, episode, |_| Ok(airing.clone())).unwrap(),
                Outcome::OutOfRange
            );
        }
        assert_eq!(
            update(7, 17, 1, |_| Ok(Value::Null)).unwrap(),
            Outcome::Missing
        );
    }

    #[test]
    fn rejects_partial_reads_wrong_users_and_unconfirmed_writes() {
        for result in [
            json!({"data":{"Viewer":{"id":7}, "Media":{"id":17,"episodes":12}}}),
            json!({"data":{"Viewer":{"id":8}, "Media":{"id":17,"episodes":12,"mediaListEntry":null}}}),
            json!({"data":{"Viewer":{"id":7}, "Media":{"id":18,"episodes":12,"mediaListEntry":null}}}),
            response(json!(12), json!({"id":99, "progress":2})),
        ] {
            assert!(update(7, 17, 5, |body| {
                assert_eq!(body["query"], MEDIA);
                Ok(result.clone())
            })
            .is_err());
        }
        for result in [
            Value::Null,
            json!({"data":{"SaveMediaListEntry":{"mediaId":17,"progress":2,"status":"CURRENT"}}}),
        ] {
            assert!(update(7, 17, 5, |body| {
                if body["query"] == MEDIA {
                    Ok(response(json!(12), Value::Null))
                } else {
                    Ok(result.clone())
                }
            })
            .is_err());
        }
    }
}

use super::{auth::Grant, Account, Outcome};
use crate::{artwork::authenticated_graphql, catalog::Result, texts::t};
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
    if result.is_null() {
        return Ok(Outcome::Missing);
    }
    let data = &result["data"];
    if data["Viewer"]["id"] != user {
        return Err(t("anilist.expired"));
    }
    let media = &data["Media"];
    if media["id"] != id {
        return Err(invalid());
    }
    // A null episode count is valid for an ongoing series. A missing field indicates a bad response.
    let total = media.get("episodes").ok_or_else(invalid)?;
    let total = if total.is_null() {
        0
    } else {
        total.as_u64().ok_or_else(invalid)?
    };
    // Without a total, a wrong number in a file name could mark episodes that have not aired.
    let next = media["nextAiringEpisode"]["episode"]
        .as_u64()
        .filter(|_| total == 0);
    let last = next
        .map(|n| n.saturating_sub(1))
        .or((total > 0).then_some(total));
    if episode == 0 || last.is_some_and(|last| u64::from(episode) > last) {
        return Ok(Outcome::OutOfRange);
    }
    let entry: Option<Entry> =
        serde_json::from_value(media.get("mediaListEntry").ok_or_else(invalid)?.clone())
            .map_err(|_| invalid())?;
    if let Some(list) = &entry {
        if list.progress >= episode || matches!(list.status.as_str(), "COMPLETED" | "REPEATING") {
            return Ok(Outcome::Unchanged);
        }
        if list.id == 0
            || !matches!(
                list.status.as_str(),
                "CURRENT" | "PAUSED" | "DROPPED" | "PLANNING"
            )
        {
            return Err(invalid());
        }
    }
    let status = if total == u64::from(episode) {
        "COMPLETED"
    } else {
        "CURRENT"
    };
    let saved = request(json!({"query": SAVE, "variables": {
        "entry": entry.map(|e| e.id), "id": id, "progress": episode, "status": status
    }}))?;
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
                    json!({"query":SAVE, "variables":{"id":17, "entry":entry["id"], "progress":episode, "status":status}}),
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

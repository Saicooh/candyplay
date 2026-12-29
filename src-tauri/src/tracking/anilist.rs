use super::{
    activity::{Activity, Request, Scale, WatchState},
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
    Viewer { id mediaListOptions { scoreFormat } }
    Media(id: $id, type: ANIME, isAdult: false) {
        id episodes nextAiringEpisode { episode }
        mediaListEntry { id status progress score updatedAt }
    }
}";
const SAVE: &str = "mutation($entry: Int, $id: Int!, $status: MediaListStatus, $progress: Int, $score: Float) {
    SaveMediaListEntry(id: $entry, mediaId: $id, status: $status, progress: $progress, score: $score) {
        id mediaId status progress score updatedAt
    }
}";
const REMOVE: &str = "mutation($id: Int!) { DeleteMediaListEntry(id: $id) { deleted } }";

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

const STATES: [(WatchState, &str); 6] = [
    (WatchState::Pending, "PLANNING"),
    (WatchState::Watching, "CURRENT"),
    (WatchState::Paused, "PAUSED"),
    (WatchState::Dropped, "DROPPED"),
    (WatchState::Finished, "COMPLETED"),
    (WatchState::Rewatching, "REPEATING"),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: u64,
    status: String,
    progress: u32,
    score: f64,
    updated_at: u64,
}

struct Media {
    current: Activity,
    entry: Option<u64>,
    next: Option<u64>,
}

impl Media {
    fn read(&mut self, value: &Value) -> Result<()> {
        let list: Entry = serde_json::from_value(value.clone()).map_err(|_| invalid())?;
        if list.id == 0
            || self.entry.is_some_and(|id| id != list.id)
            || !self.current.scale.accepts(list.score)
        {
            return Err(invalid());
        }
        self.entry = Some(list.id);
        self.current.revision = Some(format!("{}:{}", list.id, list.updated_at));
        self.current.status = Some(
            STATES
                .iter()
                .find(|(_, value)| *value == list.status)
                .ok_or_else(invalid)?
                .0,
        );
        self.current.progress = list.progress;
        self.current.score = list.score;
        Ok(())
    }

    fn save(
        mut self,
        target: &Activity,
        request: &mut impl FnMut(Value) -> Result<Value>,
    ) -> Result<Activity> {
        let Some(status) = target.status else {
            let id = self.entry.ok_or_else(invalid)?;
            let result = request(json!({"query":REMOVE,"variables":{"id":id}}))?;
            if result["data"]["DeleteMediaListEntry"]["deleted"] != true {
                return Err(invalid());
            }
            return Ok(target.clone());
        };
        // Omit untouched variables. In particular, a score-only edit must not send progress.
        let mut variables = json!({"id": self.current.media_id});
        if let Some(entry) = self.entry {
            variables["entry"] = json!(entry);
        }
        if target.status != self.current.status {
            let value = STATES
                .iter()
                .find(|(state, _)| *state == status)
                .ok_or_else(invalid)?
                .1;
            variables["status"] = json!(value);
        }
        if target.progress != self.current.progress {
            variables["progress"] = json!(target.progress);
        }
        if target.score != self.current.score {
            variables["score"] = json!(target.score);
        }
        let saved = request(json!({"query":SAVE,"variables":variables}))?;
        let list = &saved["data"]["SaveMediaListEntry"];
        if list["mediaId"] != self.current.media_id {
            return Err(invalid());
        }
        self.read(list)?;
        if self.current.status != target.status
            || self.current.progress != target.progress
            || self.current.score != target.score
        {
            return Err(invalid());
        }
        Ok(self.current)
    }
}

fn read_media(
    user: u64,
    id: u64,
    request: &mut impl FnMut(Value) -> Result<Value>,
) -> Result<Option<Media>> {
    let result = request(json!({"query":MEDIA,"variables":{"id":id}}))?;
    if result.is_null() {
        return Ok(None);
    }
    let data = &result["data"];
    if data["Viewer"]["id"] != user {
        return Err(t("anilist.expired"));
    }
    let scale: Scale =
        serde_json::from_value(data["Viewer"]["mediaListOptions"]["scoreFormat"].clone())
            .map_err(|_| invalid())?;
    let media = &data["Media"];
    if media["id"] != id {
        return Err(invalid());
    }
    // A null total is valid for an ongoing series. Missing fields indicate a partial response.
    let total =
        serde_json::from_value::<Option<u32>>(media.get("episodes").ok_or_else(invalid)?.clone())
            .map_err(|_| invalid())?
            .unwrap_or(0);
    let mut state = Media {
        current: Activity::new(id, total, scale),
        entry: None,
        next: media["nextAiringEpisode"]["episode"].as_u64(),
    };
    let entry = media.get("mediaListEntry").ok_or_else(invalid)?;
    if !entry.is_null() {
        state.read(entry)?;
    }
    Ok(Some(state))
}

pub(super) fn activity(account: &Account, id: u64, action: Request) -> Result<Activity> {
    edit(account.id, id, action, |body| {
        interactive_graphql(&account.token, body)
    })
}

fn edit(
    user: u64,
    id: u64,
    action: Request,
    mut request: impl FnMut(Value) -> Result<Value>,
) -> Result<Activity> {
    let media = read_media(user, id, &mut request)?.ok_or_else(|| t("tracking.missing"))?;
    let Some(target) = media.current.requested(action)? else {
        return Ok(media.current);
    };
    if target.progress > media.current.progress
        && media.next.is_some_and(|n| u64::from(target.progress) >= n)
    {
        return Err(t("tracking.invalidEdit"));
    }
    media.save(&target, &mut request)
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
    let Some(media) = read_media(user, id, &mut request)? else {
        return Ok(Outcome::Missing);
    };
    if media.next.is_some_and(|next| u64::from(episode) >= next) {
        return Ok(Outcome::OutOfRange);
    }
    let mut outcome = media.current.advance(episode);
    if let Outcome::Set(change) = &mut outcome {
        change.after = media.save(&change.after, &mut request)?;
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::super::activity::Change;
    use super::*;

    fn response(episodes: Value, mut entry: Value) -> Value {
        if !entry.is_null() {
            entry["updatedAt"] = json!(1);
            entry["score"] = json!(0);
        }
        json!({"data": {"Viewer":{"id":7,"mediaListOptions":{"scoreFormat":"POINT_10_DECIMAL"}}, "Media": {
            "id":17, "episodes":episodes, "mediaListEntry":entry
        }}})
    }

    #[test]
    fn decimal_score_and_progress_can_be_edited_together() {
        let reading = || response(json!(12), json!({"id":99,"status":"CURRENT","progress":8}));
        let before = edit(7, 17, Request::Read, |_| Ok(reading())).unwrap();
        let action = Request::Edit(Change {
            before,
            status: WatchState::Watching,
            progress: Some(6),
            score: Some(8.7),
        });
        let result = edit(7,17,action,|body| {
            if body["query"] == MEDIA {return Ok(reading());}
            assert_eq!(body["variables"], json!({"id":17,"entry":99,"progress":6,"score":8.7}));
            Ok(json!({"data":{"SaveMediaListEntry":{"id":99,"mediaId":17,"status":"CURRENT","progress":6,"score":8.7,"updatedAt":3}}}))
        }).unwrap();
        assert_eq!((result.progress, result.score), (6, 8.7));
    }

    #[test]
    fn undo_checks_the_revision_and_removes_only_new_entries() {
        let read = || response(json!(12), json!({"id":99,"status":"CURRENT","progress":5}));
        let after = edit(7, 17, Request::Read, |_| Ok(read())).unwrap();
        let before = Activity::new(17, 12, Scale::Decimal);
        let undo = || {
            Request::Undo(super::super::undo::Update {
                before: before.clone(),
                after: after.clone(),
            })
        };
        assert!(edit(7, 17, undo(), |body| {
            assert_eq!(body["query"], MEDIA);
            let mut changed = read();
            changed["data"]["Media"]["mediaListEntry"]["updatedAt"] = json!(2);
            Ok(changed)
        })
        .is_err());
        assert_eq!(
            edit(7, 17, undo(), |body| {
                if body["query"] == MEDIA {
                    return Ok(read());
                }
                assert_eq!(body, json!({"query":REMOVE,"variables":{"id":99}}));
                Ok(json!({"data":{"DeleteMediaListEntry":{"deleted":true}}}))
            })
            .unwrap(),
            before
        );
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
            let current = edit(7, 17, Request::Read, |body| {
                assert_eq!(body["query"], MEDIA);
                Ok(response(json!(12), entry.clone()))
            })
            .unwrap();
            assert_eq!(current.status, Some(target));
            assert_eq!(current.progress, 3);
            let empty = edit(7, 17, Request::Read, |_| {
                Ok(response(Value::Null, Value::Null))
            })
            .unwrap();
            assert_eq!((empty.status, empty.total, empty.progress), (None, None, 0));
            let change = Request::Edit(Change {
                before: empty,
                progress: None,
                score: None,
                status: target,
            });
            let mut calls = Vec::new();
            let saved = edit(7, 17, change, |body| {
                calls.push(body);
                Ok(if calls.len() == 1 {
                    response(Value::Null, Value::Null)
                } else {
                    json!({"data":{"SaveMediaListEntry":{"id":99,"updatedAt":2,"score":0,"mediaId":17,"status":value,"progress":0}}})
                })
            }).unwrap();
            assert_eq!(saved.status, Some(target));
            assert_eq!(
                calls,
                [
                    json!({"query":MEDIA, "variables":{"id":17}}),
                    json!({"query":SAVE, "variables":{"id":17, "status":value}})
                ]
            );
            assert!(calls[1]["variables"].get("progress").is_none());
        }
    }

    #[test]
    fn finishing_an_anime_sends_its_known_total() {
        let entry = json!({"id":99,"status":"CURRENT","progress":5});
        let read = || response(json!(12), entry.clone());
        let change = Request::Edit(Change {
            before: edit(7, 17, Request::Read, |_| Ok(read())).unwrap(),
            status: WatchState::Finished,
            progress: None,
            score: None,
        });
        let saved = edit(7, 17, change, |body| {
            if body["query"] == MEDIA {
                return Ok(read());
            }
            assert_eq!(
                body,
                json!({"query":SAVE, "variables":{"entry":99, "id":17, "status":"COMPLETED", "progress":12}})
            );
            Ok(json!({"data":{"SaveMediaListEntry":{"id":99,"updatedAt":2,"score":0,"mediaId":17,"status":"COMPLETED","progress":12}}}))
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
            Request::Edit(Change {
                before: Activity {
                    media_id: 17,
                    status: Some(WatchState::Watching),
                    progress: 5,
                    total: Some(12),
                    score: 0.,
                    scale: Scale::Decimal,
                    revision: Some("99:1".into()),
                },
                status: WatchState::Paused,
                progress: None,
                score: None,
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
                    json!({"data":{"SaveMediaListEntry":{"id":99,"updatedAt":2,"score":0,"mediaId":media_id,"status":status,"progress":progress}}}),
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
            let mut variables = json!({"id":17, "progress":episode});
            if entry["status"] != status {
                variables["status"] = json!(status);
            }
            if !entry.is_null() {
                variables["entry"] = entry["id"].clone();
            }
            let mut calls = Vec::new();
            let outcome = update(7,17,episode, |body| {
                calls.push(body);
                Ok(if calls.len() == 1 {
                    response(episodes.clone(), entry.clone())
                } else {
                    json!({"data":{"SaveMediaListEntry": {"id":99,"updatedAt":2,"score":0,"mediaId":17, "progress":episode, "status":status}}})
                })
            }).unwrap();
            let Outcome::Set(change) = outcome else {
                panic!()
            };
            assert_eq!(change.after.progress, episode);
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
            json!({"data":{"SaveMediaListEntry":{"id":99,"updatedAt":2,"score":0,"mediaId":17,"progress":2,"status":"CURRENT"}}}),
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

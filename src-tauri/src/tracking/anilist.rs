use super::{
    activity::{date, Action, Activity, Details, Fields, Request, WatchState},
    auth::Grant,
    collection::{Item, Page},
    Account, Outcome, Playback,
};
use crate::{
    artwork::{authenticated_graphql, interactive_graphql},
    catalog::Result,
    texts::t,
};
use serde::Deserialize;
use serde_json::{json, Value};

const VIEWER: &str = "query { Viewer { id name } }";
const REMOVE: &str = "mutation($id: Int!) { DeleteMediaListEntry(id: $id) { deleted } }";
const READ: &str = "query($id: Int!) {
    Viewer { id mediaListOptions { scoreFormat } }
    Media(id: $id, type: ANIME, isAdult: false) {
        id episodes nextAiringEpisode { episode }
        mediaListEntry { id updatedAt status progress score repeat notes startedAt { year month day } completedAt { year month day } }
    }
}";
const PAGE: &str = "query($user: Int!, $page: Int!) {
    Viewer { id mediaListOptions { scoreFormat } }
    Page(page: $page, perPage: 50) {
        pageInfo { hasNextPage }
        mediaList(userId: $user, type: ANIME, sort: UPDATED_TIME_DESC) {
            mediaId status progress score updatedAt
            media { id idMal isAdult title { romaji english native } format episodes duration genres
                startDate { year } coverImage { extraLarge large } }
        }
    }
}";
const EDIT: &str = "mutation($entry: Int, $id: Int!, $status: MediaListStatus, $progress: Int, $score: Float,
    $repeat: Int, $notes: String, $start: FuzzyDateInput, $finish: FuzzyDateInput) {
    SaveMediaListEntry(id: $entry, mediaId: $id, status: $status, progress: $progress, score: $score,
        repeat: $repeat, notes: $notes, startedAt: $start, completedAt: $finish) {
        id updatedAt mediaId status progress score repeat notes startedAt { year month day } completedAt { year month day }
    }
}";
const SAVE: &str = "mutation($entry: Int, $id: Int!, $progress: Int!, $status: MediaListStatus!) {
    SaveMediaListEntry(id: $entry, mediaId: $id, progress: $progress, status: $status) {
        id updatedAt mediaId status progress score repeat notes startedAt { year month day } completedAt { year month day }
    }
}";
const SAVE_STATUS: &str = "mutation($entry: Int, $id: Int!, $status: MediaListStatus!) {
    SaveMediaListEntry(id: $entry, mediaId: $id, status: $status) {
        id updatedAt mediaId status progress score repeat notes startedAt { year month day } completedAt { year month day }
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
    current: Activity,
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
    let format = data["Viewer"]["mediaListOptions"]["scoreFormat"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let list = &media["mediaListEntry"];
    let current = Activity {
        media_id: id,
        revision: revision(list),
        details: details(list, format),
        status: entry.as_ref().map(|e| state(&e.status)).transpose()?,
        progress: entry.as_ref().map_or(0, |e| e.progress),
        total: (total > 0).then_some(total),
    };
    Ok(Some(Media {
        current,
        next,
        entry,
    }))
}

fn revision(list: &Value) -> Option<String> {
    let entry = list["id"].as_u64().filter(|&id| id > 0)?;
    let updated = list["updatedAt"].as_u64()?;
    Some(format!("{entry}:{updated}"))
}

// Omit unchanged fields. A null can clear user data, and AniList rejects a null entry ID.
fn save(entry: Option<&Entry>, id: u64, status: Option<&str>, fields: &Fields) -> Result<Value> {
    let mut variables = json!({"id": id});
    if let Some(entry) = entry {
        variables["entry"] = json!(entry.id);
    }
    if let Some(status) = status {
        variables["status"] = json!(status);
    }
    if let Some(progress) = fields.progress {
        variables["progress"] = json!(progress);
    }
    if let Some(n) = fields.score {
        variables["score"] = json!(n);
    }
    if let Some(n) = fields.repeat {
        variables["repeat"] = json!(n);
    }
    if let Some(s) = &fields.notes {
        variables["notes"] = json!(s);
    }
    for (key, v) in [("start", &fields.start), ("finish", &fields.finish)] {
        if let Some(s) = v {
            let [year, month, day] = if s.is_empty() {
                [0; 3] // Undo a newly added date.
            } else {
                date(s).ok_or_else(invalid)?
            };
            variables[key] = json!({"year":year,"month":month,"day":day});
        }
    }
    let query = if status.is_none()
        || fields.score.is_some()
        || fields.notes.is_some()
        || fields.repeat.is_some()
        || fields.start.is_some()
        || fields.finish.is_some()
    {
        EDIT
    } else if fields.progress.is_some() {
        SAVE
    } else {
        SAVE_STATUS
    };
    Ok(json!({"query": query, "variables": variables}))
}

const STATES: [(WatchState, &str); 6] = [
    (WatchState::Pending, "PLANNING"),
    (WatchState::Watching, "CURRENT"),
    (WatchState::Paused, "PAUSED"),
    (WatchState::Dropped, "DROPPED"),
    (WatchState::Finished, "COMPLETED"),
    (WatchState::Rewatching, "REPEATING"),
];

fn state(value: &str) -> Result<WatchState> {
    STATES
        .iter()
        .find(|(_, code)| *code == value)
        .map(|&(s, _)| s)
        .ok_or_else(invalid)
}

fn cover_url(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|v| {
            v.starts_with("https://s4.anilist.co/") || v.starts_with("https://s.anilist.co/")
        })
        .map(String::from)
}

pub(super) fn page(account: &Account, page: u32) -> Result<Page> {
    let result = interactive_graphql(
        &account.token,
        json!({"query":PAGE,"variables":{"user":account.id,"page":page}}),
    )?;
    read_page(account.id, &result)
}

fn read_page(user: u64, result: &Value) -> Result<Page> {
    let data = &result["data"];
    if data["Viewer"]["id"] != user {
        return Err(t("anilist.expired"));
    }
    let format = data["Viewer"]["mediaListOptions"]["scoreFormat"]
        .as_str()
        .ok_or_else(invalid)?
        .to_string();
    let rows = data["Page"]["mediaList"].as_array().ok_or_else(invalid)?;
    let more = !rows.is_empty()
        && data["Page"]["pageInfo"]["hasNextPage"]
            .as_bool()
            .ok_or_else(invalid)?;
    let mut items = Vec::new();
    for row in rows {
        let m = &row["media"];
        if m["isAdult"] != false {
            continue;
        }
        let id = m["id"]
            .as_u64()
            .filter(|&n| n > 0 && row["mediaId"] == n)
            .ok_or_else(invalid)?;
        let titles = &m["title"];
        items.push(Item {
            id,
            mal_id: m["idMal"].as_u64().filter(|&n| n > 0),
            title: titles["romaji"]
                .as_str()
                .or_else(|| titles["english"].as_str())
                .ok_or_else(invalid)?
                .into(),
            english: titles["english"].as_str().map(String::from),
            native: titles["native"].as_str().map(String::from),
            cover: cover_url(&m["coverImage"]["extraLarge"]),
            thumbnail: cover_url(&m["coverImage"]["large"]),
            genres: m["genres"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(String::from))
                .collect(),
            format: m["format"].as_str().map(String::from),
            year: m["startDate"]["year"].as_u64().map(|v| v as u32),
            total: m["episodes"].as_u64().filter(|&n| n > 0).map(|v| v as u32),
            minutes: m["duration"].as_u64().map(|v| v as u32),
            status: state(row["status"].as_str().ok_or_else(invalid)?)?,
            score: row["score"].as_f64().unwrap_or_default(),
            progress: row["progress"].as_u64().ok_or_else(invalid)? as u32,
            updated: row["updatedAt"].as_u64().unwrap_or(0).to_string(),
        });
    }
    Ok(Page {
        items,
        more,
        format,
    })
}

fn details(entry: &Value, format: String) -> Details {
    let iso = |v: &Value| {
        let parts = ["year", "month", "day"].map(|k| v[k].as_u64().unwrap_or(0));
        let [year, month, day] = parts;
        if parts == [0; 3] {
            String::new()
        } else {
            format!("{year:04}-{month:02}-{day:02}")
        }
    };
    Details {
        format,
        score: entry["score"].as_f64().unwrap_or_default(),
        repeat: entry["repeat"].as_u64().unwrap_or_default() as u32,
        notes: entry["notes"].as_str().unwrap_or_default().into(),
        start: iso(&entry["startedAt"]),
        finish: iso(&entry["completedAt"]),
    }
}

pub(super) fn activity(account: &Account, id: u64, change: Request) -> Result<Activity> {
    edit(account.id, id, change, |body| {
        interactive_graphql(&account.token, body)
    })
}

fn edit(
    user: u64,
    id: u64,
    change: Request,
    mut request: impl FnMut(Value) -> Result<Value>,
) -> Result<Activity> {
    let result = request(json!({"query": READ, "variables": {"id": id}}))?;
    let media = read_media(user, id, result)?.ok_or_else(|| t("tracking.missing"))?;
    let current = media.current;
    let status = current.status;
    let review = change.review();
    let change = match current.resolve(change)? {
        Action::Read => return Ok(current),
        Action::Save(change) => change,
        Action::Remove(before) => {
            let id = media.entry.ok_or_else(invalid)?.id;
            let result = request(json!({"query":REMOVE,"variables":{"id":id}}))?;
            if result["data"]["DeleteMediaListEntry"]["deleted"] != true {
                return Err(invalid());
            }
            return Ok(before);
        }
    };
    let target = change.status;
    let (_, value) = STATES
        .iter()
        .find(|(state, _)| *state == target)
        .ok_or_else(invalid)?;
    let fields = change.fields;
    let new_status = (status != Some(target)).then_some(*value);
    let body = save(media.entry.as_ref(), id, new_status, &fields)?;
    let saved = request(body)?;
    let list = &saved["data"]["SaveMediaListEntry"];
    if list["mediaId"] != id || list["status"] != *value {
        return Err(invalid());
    }
    let progress = serde_json::from_value(list["progress"].clone()).map_err(|_| invalid())?;
    let result = Activity {
        revision: revision(list),
        details: details(list, current.details.format),
        status: Some(target),
        progress,
        ..current
    };
    if !fields.matches(&result) {
        return Err(invalid());
    }
    if let Some(review) = review {
        review.record(super::AniList, user, change.before, &result);
    }
    Ok(result)
}

pub fn advance(account: &Account, id: u64, playback: &Playback) -> Result<Outcome> {
    update(account.id, id, playback, |body| {
        authenticated_graphql(&account.token, body)
    })
}

fn update(
    user: u64,
    id: u64,
    playback: &Playback,
    mut request: impl FnMut(Value) -> Result<Value>,
) -> Result<Outcome> {
    let result = request(json!({"query": READ, "variables": {"id": id}}))?;
    let Some(Media {
        current,
        next,
        entry,
    }) = read_media(user, id, result)?
    else {
        return Ok(Outcome::Missing);
    };
    // Without a known total, never mark an unaired episode as watched.
    if next.is_some_and(|n| u64::from(playback.episode) >= n) {
        return Ok(Outcome::OutOfRange);
    }
    let mut outcome = current.advance(playback);
    if let Outcome::Set(update) = &mut outcome {
        let status = if update.after.status == Some(WatchState::Finished) {
            "COMPLETED"
        } else {
            "CURRENT"
        };
        let fields = Fields::playback(&current, &update.after);
        let saved = request(save(entry.as_ref(), id, Some(status), &fields)?)?;
        let list = &saved["data"]["SaveMediaListEntry"];
        if list["mediaId"] != id || list["progress"] != playback.episode || list["status"] != status
        {
            return Err(invalid());
        }
        update.after.revision = revision(list);
        update.after.details = details(list, current.details.format);
        if !fields.matches(&update.after) {
            return Err(invalid());
        }
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::super::{activity::Change, tests::played};
    use super::*;

    #[test]
    fn lists_keep_both_cover_sizes_and_validate_them_separately() {
        let small = "https://s4.anilist.co/file/anilistcdn/media/anime/cover/medium/a.jpg";
        let full = "https://s4.anilist.co/file/anilistcdn/media/anime/cover/large/a.jpg";
        let mut data = json!({"data":{
            "Viewer":{"id":7,"mediaListOptions":{"scoreFormat":"POINT_10"}},
            "Page":{"pageInfo":{"hasNextPage":false},"mediaList":[{
                "mediaId":8,"progress":1,"status":"CURRENT",
                "media":{"id":8,"isAdult":false,"title":{"romaji":"Serie"},"genres":["Action"],
                    "coverImage":{"large":small,"extraLarge":full}}
            }]}
        }});
        let page = read_page(7, &data).unwrap();
        assert_eq!(page.items[0].cover.as_deref(), Some(full));
        assert_eq!(page.items[0].genres, ["Action"]);
        assert_eq!(page.items[0].thumbnail.as_deref(), Some(small));
        data["data"]["Page"]["mediaList"][0]["media"]["coverImage"]["extraLarge"] =
            json!("https://s4.anilist.co.example.org/image.jpg");
        let page = read_page(7, &data).unwrap();
        assert!(page.items[0].cover.is_none());
        assert_eq!(page.items[0].thumbnail.as_deref(), Some(small));
    }

    fn response(episodes: Value, entry: Value) -> Value {
        json!({"data": {"Viewer":{"id":7}, "Media": {
            "id":17, "episodes":episodes, "mediaListEntry":entry
        }}})
    }

    #[test]
    fn undo_checks_the_revision_and_removes_only_new_entries() {
        let read = |rev| {
            response(
                json!(12),
                json!({"id":99,"updatedAt":rev,"status":"CURRENT","progress":5,"notes":"keep"}),
            )
        };
        let after = edit(7, 17, Request::Read, |_| Ok(read(1))).unwrap();
        let before = edit(7, 17, Request::Read, |_| {
            Ok(response(json!(12), Value::Null))
        })
        .unwrap();
        let undo = |before| {
            Request::Undo(Box::new(super::super::undo::Update {
                before,
                after: after.clone(),
            }))
        };
        assert!(edit(7, 17, undo(before.clone()), |body| {
            assert_eq!(body["query"], READ);
            Ok(read(2))
        })
        .is_err());
        assert_eq!(
            edit(7, 17, undo(before.clone()), |body| {
                if body["query"] == READ {
                    return Ok(read(1));
                }
                assert_eq!(body, json!({"query":REMOVE,"variables":{"id":99}}));
                Ok(json!({"data":{"DeleteMediaListEntry":{"deleted":true}}}))
            })
            .unwrap(),
            before
        );
        let previous = Activity {
            progress: 3,
            status: Some(WatchState::Paused),
            ..after.clone()
        };
        let restored = edit(7,17,undo(previous),|body|{
            if body["query"]==READ {return Ok(read(1));}
            assert_eq!(body["variables"],json!({"id":17,"entry":99,"status":"PAUSED","progress":3}));
            Ok(json!({"data":{"SaveMediaListEntry":{"mediaId":17,"id":99,"updatedAt":2,"status":"PAUSED","progress":3,"notes":"keep"}}}))
        }).unwrap();
        assert_eq!(restored.details.notes, "keep");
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
                assert_eq!(body["query"], READ);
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
                status: target,
                fields: Default::default(),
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
                    json!({"query":READ, "variables":{"id":17}}),
                    json!({"query":SAVE_STATUS, "variables":{"id":17, "status":value}})
                ]
            );
            assert!(!SAVE_STATUS.contains("progress:"));
        }
    }

    #[test]
    fn editing_details_respects_the_viewer_scale_and_omits_unchanged_fields() {
        let mut read = response(
            json!(12),
            json!({
                "id":99,"status":"CURRENT","progress":5,"notes":"old","score":0
            }),
        );
        read["data"]["Viewer"]["mediaListOptions"] = json!({"scoreFormat":"POINT_10_DECIMAL"});
        let before = edit(7, 17, Request::Read, |_| Ok(read.clone())).unwrap();
        let change = serde_json::from_value(json!({
            "before":before, "status":"watching",
            "fields":{"score":8.5, "notes":"new", "repeat":2, "start":"2026-04-06"}
        }))
        .unwrap();
        let saved = edit(7, 17, Request::Edit(change), |body| {
            if body["query"] == READ {
                return Ok(read.clone());
            }
            let date = json!({"year":2026,"month":4,"day":6});
            assert_eq!(body["query"], EDIT);
            assert_eq!(
                body["variables"],
                json!({"entry":99,"id":17,"score":8.5,"repeat":2,"notes":"new","start":date})
            );
            Ok(json!({"data":{"SaveMediaListEntry":{
                "mediaId":17,"status":"CURRENT","progress":5,"score":8.5,
                "notes":"new","repeat":2,"startedAt":date
            }}}))
        })
        .unwrap();
        assert_eq!(saved.details.start, "2026-04-06");
        assert_eq!(saved.details.score, 8.5);
    }

    #[test]
    fn finishing_an_anime_sends_its_known_total() {
        let entry = json!({"id":99,"status":"CURRENT","progress":5});
        let read = || response(json!(12), entry.clone());
        let change = Request::Edit(Change {
            before: edit(7, 17, Request::Read, |_| Ok(read())).unwrap(),
            status: WatchState::Finished,
            fields: Default::default(),
        });
        let saved = edit(7, 17, change, |body| {
            if body["query"] == READ {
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
            Request::Edit(Change {
                before: Activity {
                    media_id: 17,
                    revision: None,
                    status: Some(WatchState::Watching),
                    progress: 5,
                    total: Some(12),
                    details: Default::default(),
                },
                status: WatchState::Paused,
                fields: Default::default(),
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
                assert_eq!(body["query"], READ);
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
                if body["query"] == READ {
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
        for (episodes, entry, episode, status, start, finish) in [
            (Value::Null, Value::Null, 8, "CURRENT", false, false),
            (Value::Null, Value::Null, 1, "CURRENT", true, false),
            (json!(1), Value::Null, 1, "COMPLETED", true, true),
            (
                json!(12),
                json!({"id":99, "status":"PLANNING", "progress":0}),
                1,
                "CURRENT",
                true,
                false,
            ),
            (
                json!(12),
                json!({"id":99, "status":"CURRENT", "progress":10}),
                12,
                "COMPLETED",
                false,
                true,
            ),
            (
                json!(12),
                json!({"id":99, "status":"PLANNING", "progress":0}),
                4,
                "CURRENT",
                false,
                false,
            ),
        ] {
            let mut variables = json!({"id":17, "progress":episode, "status":status});
            if !entry.is_null() {
                variables["entry"] = entry["id"].clone();
            }
            let day = json!({"year":2026, "month":4, "day":6});
            if start {
                variables["start"] = day.clone();
            }
            if finish {
                variables["finish"] = day.clone();
            }
            let mut calls = Vec::new();
            let outcome = update(7,17,&played(episode), |body| {
                calls.push(body);
                Ok(if calls.len() == 1 {
                    response(episodes.clone(), entry.clone())
                } else {
                    json!({"data":{"SaveMediaListEntry": {"id":99,"updatedAt":7,"mediaId":17, "progress":episode,
                        "status":status, "startedAt":variables["start"], "completedAt":variables["finish"]}}})
                })
            }).unwrap();
            assert!(
                matches!(outcome, Outcome::Set(u) if u.after.status==Some(state(status).unwrap()) && u.after.progress==episode && u.after.revision.as_deref()==Some("99:7"))
            );
            assert_eq!(
                calls,
                [
                    json!({"query":READ, "variables":{"id":17}}),
                    json!({"query":if start || finish { EDIT } else { SAVE }, "variables":variables}),
                ]
            );
        }
    }

    #[test]
    fn completion_and_undo_leave_a_partial_start_date_alone() {
        let start = json!({"year":2025,"month":null,"day":null});
        let finish = json!({"year":2026,"month":4,"day":6});
        let before = json!({"id":99,"mediaId":17,"updatedAt":1,"progress":0,
            "status":"PLANNING","startedAt":start});
        let after = json!({"id":99,"mediaId":17,"updatedAt":2,"progress":1,
            "status":"COMPLETED","startedAt":start,"completedAt":finish});
        let outcome = update(7, 17, &played(1), |body| {
            if body["query"] == READ {
                return Ok(response(json!(1), before.clone()));
            }
            assert_eq!(
                body["variables"],
                json!({
                    "entry":99,"id":17,"progress":1,"status":"COMPLETED","finish":finish
                })
            );
            Ok(json!({"data":{"SaveMediaListEntry":after}}))
        })
        .unwrap();
        let Outcome::Set(update) = outcome else {
            panic!("expected a completion");
        };
        let restored = edit(7, 17, Request::Undo(update), |body| {
            if body["query"] == READ {
                return Ok(response(json!(1), after.clone()));
            }
            assert_eq!(
                body["variables"],
                json!({
                    "entry":99,"id":17,"progress":0,"status":"PLANNING",
                    "finish":{"year":0,"month":0,"day":0}
                })
            );
            Ok(json!({"data":{"SaveMediaListEntry":before}}))
        })
        .unwrap();
        assert_eq!(restored.details.start, "2025-00-00");
        assert!(restored.details.finish.is_empty());
    }

    #[test]
    fn never_overwrites_existing_progress_or_a_rewatch() {
        for (status, n) in [
            ("CURRENT", 5),
            ("CURRENT", 7),
            ("COMPLETED", 0),
            ("REPEATING", 1),
        ] {
            let result = update(7, 17, &played(5), |body| {
                assert_eq!(body["query"], READ);
                Ok(response(
                    json!(12),
                    json!({"id":99, "status":status, "progress":n}),
                ))
            })
            .unwrap();
            assert_eq!(result, Outcome::Unchanged);
        }
        for entry in [
            json!({"id":99,"status":"REPEATING","progress":0}),
            json!({"id":99,"status":"COMPLETED","progress":0}),
            json!({"id":99,"status":"CURRENT","progress":0,"repeat":1}),
        ] {
            let outcome = update(7, 17, &played(1), |body| {
                assert_eq!(body["query"], READ);
                Ok(response(json!(1), entry.clone()))
            })
            .unwrap();
            assert_eq!(outcome, Outcome::Unchanged);
        }
        assert_eq!(
            update(7, 17, &played(13), |_| Ok(response(json!(12), Value::Null))).unwrap(),
            Outcome::OutOfRange
        );
        let mut airing = response(Value::Null, Value::Null);
        airing["data"]["Media"]["nextAiringEpisode"] = json!({"episode": 9});
        for episode in [9, 9999] {
            assert_eq!(
                update(7, 17, &played(episode), |_| Ok(airing.clone())).unwrap(),
                Outcome::OutOfRange
            );
        }
        assert_eq!(
            update(7, 17, &played(1), |_| Ok(Value::Null)).unwrap(),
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
            assert!(update(7, 17, &played(5), |body| {
                assert_eq!(body["query"], READ);
                Ok(result.clone())
            })
            .is_err());
        }
        for result in [
            Value::Null,
            json!({"data":{"SaveMediaListEntry":{"mediaId":17,"progress":2,"status":"CURRENT"}}}),
        ] {
            assert!(update(7, 17, &played(5), |body| {
                if body["query"] == READ {
                    Ok(response(json!(12), Value::Null))
                } else {
                    Ok(result.clone())
                }
            })
            .is_err());
        }
    }
}

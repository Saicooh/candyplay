use super::{
    activity::{Action, Activity, Details, Fields, Request, WatchState},
    auth::{Grant, MAL_REDIRECT},
    collection::{Item, Page},
    Account, Mal, Outcome, Playback,
};
use crate::{
    catalog::Result,
    texts::{t, t_with},
};
use reqwest::{
    blocking::{Client, RequestBuilder, Response},
    StatusCode,
};
use serde::{de::DeserializeOwned, Deserialize};
use std::time::Duration;

#[derive(Deserialize)]
pub struct Tokens {
    access_token: String,
    refresh_token: String,
}

#[derive(Deserialize)]
struct User {
    id: u64,
    name: String,
}

#[derive(Default, Deserialize)]
struct ListStatus {
    status: String,
    num_episodes_watched: u32,
    #[serde(default)]
    is_rewatching: bool,
    #[serde(default)]
    score: u32,
    start_date: Option<String>,
    finish_date: Option<String>,
    comments: Option<String>,
    #[serde(default)]
    num_times_rewatched: u32,
    updated_at: Option<String>,
}

#[derive(Deserialize)]
struct Anime {
    id: u64,
    num_episodes: u32,
    my_list_status: Option<ListStatus>,
}

impl Anime {
    fn activity(&self) -> Result<Activity> {
        let list = self.my_list_status.as_ref();
        let status = match &self.my_list_status {
            None => None,
            Some(list) if list.is_rewatching => Some(WatchState::Rewatching),
            Some(list) => Some(match list.status.as_str() {
                "plan_to_watch" => WatchState::Pending,
                "watching" => WatchState::Watching,
                "on_hold" => WatchState::Paused,
                "dropped" => WatchState::Dropped,
                "completed" => WatchState::Finished,
                _ => return Err(t("mal.response")),
            }),
        };
        Ok(Activity {
            media_id: self.id,
            revision: list
                .and_then(|l| l.updated_at.clone())
                .filter(|s| !s.is_empty()),
            details: Details {
                format: "POINT_10".into(),
                score: list.map_or(0, |l| l.score) as f64,
                start: list.and_then(|l| l.start_date.clone()).unwrap_or_default(),
                finish: list.and_then(|l| l.finish_date.clone()).unwrap_or_default(),
                notes: list.and_then(|l| l.comments.clone()).unwrap_or_default(),
                repeat: list.map_or(0, |l| l.num_times_rewatched),
            },
            status,
            progress: self
                .my_list_status
                .as_ref()
                .map_or(0, |l| l.num_episodes_watched),
            total: (self.num_episodes > 0).then_some(self.num_episodes),
        })
    }

    fn status_form(&self, target: WatchState) -> Vec<(&'static str, String)> {
        let status = match target {
            WatchState::Pending => "plan_to_watch",
            WatchState::Watching => "watching",
            WatchState::Paused => "on_hold",
            WatchState::Dropped => "dropped",
            // MAL stores a rewatch as a flag on a completed entry.
            WatchState::Finished | WatchState::Rewatching => "completed",
        };
        let rewatch = target == WatchState::Rewatching;
        let mut form = vec![
            ("status", status.to_string()),
            ("is_rewatching", rewatch.to_string()),
        ];
        // MAL only changes the fields it receives and would keep a partial count.
        if target == WatchState::Finished && self.num_episodes > 0 {
            form.push(("num_watched_episodes", self.num_episodes.to_string()));
        }
        form
    }
}

fn add_fields(form: &mut Vec<(&'static str, String)>, fields: &Fields) {
    if let Some(n) = fields.progress {
        if !form.iter().any(|(key, _)| *key == "num_watched_episodes") {
            form.push(("num_watched_episodes", n.to_string()));
        }
    }
    if let Some(n) = fields.score {
        form.push(("score", n.to_string()));
    }
    if let Some(n) = fields.repeat {
        form.push(("num_times_rewatched", n.to_string()));
    }
    for (key, value) in [
        ("start_date", &fields.start),
        ("finish_date", &fields.finish),
        ("comments", &fields.notes),
    ] {
        if let Some(s) = value {
            form.push((key, s.clone()));
        }
    }
}

fn send(request: RequestBuilder) -> Result<Response> {
    request.send().map_err(|_| t("mal.network"))
}
fn read<T: DeserializeOwned>(response: Response) -> Result<T> {
    let status = response.status();
    if status == StatusCode::UNAUTHORIZED {
        return Err(t("mal.expired"));
    }
    if !status.is_success() {
        return Err(t_with("mal.failed", "status", status.as_u16()));
    }
    let data = crate::artwork::body(response, 256 << 10, Duration::from_secs(15));
    data.ok()
        .flatten()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .ok_or_else(|| t("mal.response"))
}

pub struct Api {
    client: Client,
    base: String,
    token: String,
}

impl Api {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .user_agent(concat!("Candyplay/", env!("CARGO_PKG_VERSION")))
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|_| t("mal.network"))?;
        Ok(Self {
            client,
            base: "https://api.myanimelist.net/v2".into(),
            token: "https://myanimelist.net/v1/oauth2/token".into(),
        })
    }

    fn exchange(&self, form: &[(&str, &str)], error: &str) -> Result<Tokens> {
        let response = send(self.client.post(&self.token).form(form))?;
        if matches!(
            response.status(),
            StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED
        ) {
            return Err(error.into());
        }
        let tokens: Tokens = read(response)?;
        if tokens.access_token.is_empty() || tokens.refresh_token.is_empty() {
            return Err(t("mal.response"));
        }
        Ok(tokens)
    }

    pub fn login(&self, grant: Grant) -> Result<(Account, Tokens)> {
        let tokens = self.exchange(
            &[
                ("client_id", &grant.client_id),
                ("grant_type", "authorization_code"),
                ("code", &grant.value),
                ("redirect_uri", MAL_REDIRECT),
                ("code_verifier", &grant.verifier),
            ],
            &t("mal.login"),
        )?;
        let user: User = read(send(
            self.client
                .get(format!("{}/users/@me", self.base))
                .bearer_auth(&tokens.access_token),
        )?)?;
        if user.id == 0 || user.name.is_empty() {
            return Err(t("mal.response"));
        }
        let account = Account {
            id: user.id,
            name: user.name,
            client_id: grant.client_id,
            token: tokens.refresh_token.clone(),
        };
        Ok((account, tokens))
    }

    // The cached access token belongs to the account with the matching refresh token.
    fn request(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        request: RequestBuilder,
    ) -> Result<Response> {
        if let Some(tokens) = cache.as_ref().filter(|v| v.refresh_token == account.token) {
            let copy = request.try_clone().ok_or_else(|| t("mal.response"))?;
            let response = send(copy.bearer_auth(&tokens.access_token))?;
            if response.status() != StatusCode::UNAUTHORIZED {
                return Ok(response);
            }
        }
        let tokens = self.exchange(
            &[
                ("client_id", &account.client_id),
                ("grant_type", "refresh_token"),
                ("refresh_token", &account.token),
            ],
            &t("mal.expired"),
        )?;
        account.token.clone_from(&tokens.refresh_token);
        Mal.save(account)?;
        let tokens = cache.insert(tokens);
        send(request.bearer_auth(&tokens.access_token))
    }

    pub(super) fn page(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        page: u32,
    ) -> Result<Page> {
        #[derive(Deserialize)]
        struct Row {
            node: serde_json::Value,
            list_status: ListStatus,
        }
        #[derive(Deserialize)]
        struct Paging {
            next: Option<String>,
        }
        #[derive(Deserialize)]
        struct Response {
            data: Vec<Row>,
            paging: Paging,
        }
        let url = format!("{}/users/@me/animelist", self.base);
        let fields = concat!(
            "list_status{status,score,num_episodes_watched,is_rewatching,updated_at},",
            "num_episodes,alternative_titles,start_date,media_type,nsfw,rating,genres,average_episode_duration"
        );
        let request = self.client.get(url).query(&[
            ("limit", "100"),
            ("offset", &((page - 1) * 100).to_string()),
            // "false" also hides "gray" entries, such as Lycoris Recoil. Adult ones are skipped below.
            ("nsfw", "true"),
            ("sort", "list_updated_at"),
            ("fields", fields),
        ]);
        let response: Response = read(self.request(account, cache, request)?)?;
        let mut items = Vec::new();
        let more = !response.data.is_empty() && response.paging.next.is_some();
        for Row { node, list_status } in response.data {
            if !matches!(node["nsfw"].as_str(), Some("white" | "gray")) || node["rating"] == "rx" {
                continue;
            }
            let id = node["id"]
                .as_u64()
                .filter(|&n| n > 0)
                .ok_or_else(|| t("mal.response"))?;
            let updated = list_status.updated_at.clone().unwrap_or_default();
            let a = Anime {
                id,
                num_episodes: node["num_episodes"].as_u64().unwrap_or(0) as u32,
                my_list_status: Some(list_status),
            }
            .activity()?;
            let titles = &node["alternative_titles"];
            let picture = |size: &str| {
                node["main_picture"][size]
                    .as_str()
                    .filter(|v| v.starts_with("https://cdn.myanimelist.net/images/anime/"))
                    .map(String::from)
            };
            items.push(Item {
                id,
                mal_id: Some(id),
                title: node["title"]
                    .as_str()
                    .ok_or_else(|| t("mal.response"))?
                    .into(),
                english: titles["en"].as_str().map(String::from),
                native: titles["ja"].as_str().map(String::from),
                cover: picture("large"),
                thumbnail: picture("medium"),
                genres: node["genres"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v["name"].as_str().map(String::from))
                    .collect(),
                year: node["start_date"]
                    .as_str()
                    .and_then(|v| v.get(..4)?.parse().ok()),
                format: node["media_type"]
                    .as_str()
                    .filter(|&s| s != "unknown")
                    .map(str::to_uppercase),
                total: a.total,
                status: a.status.ok_or_else(|| t("mal.response"))?,
                progress: a.progress,
                score: a.details.score,
                updated,
                minutes: node["average_episode_duration"]
                    .as_u64()
                    .map(|v| (v / 60) as u32),
            });
        }
        Ok(Page {
            items,
            more,
            format: "POINT_10".into(),
        })
    }

    fn anime(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
    ) -> Result<Option<Anime>> {
        let url = format!("{}/anime/{id}", self.base);
        let fields = concat!(
            "num_episodes,my_list_status{status,score,num_episodes_watched,is_rewatching,",
            "start_date,finish_date,num_times_rewatched,comments,updated_at}"
        );
        let request = self.client.get(url).query(&[("fields", fields)]);
        let response = self.request(account, cache, request)?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let anime: Anime = read(response)?;
        if anime.id != id {
            return Err(t("mal.response"));
        }
        Ok(Some(anime))
    }

    pub(super) fn activity(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
        request: Request,
    ) -> Result<Activity> {
        let mut anime = self
            .anime(account, cache, id)?
            .ok_or_else(|| t("tracking.missing"))?;
        let current = anime.activity()?;
        let review = request.review();
        let change = match current.resolve(request)? {
            Action::Read => return Ok(current),
            Action::Save(change) => change,
            Action::Remove(before) => {
                let url = format!("{}/anime/{id}/my_list_status", self.base);
                let response = self.request(account, cache, self.client.delete(url))?;
                if !response.status().is_success() {
                    return Err(t("mal.response"));
                }
                return Ok(before);
            }
        };
        let target = change.status;
        let mut form = if current.status == Some(target) {
            vec![]
        } else {
            anime.status_form(target)
        };
        let fields = change.fields;
        add_fields(&mut form, &fields);
        let url = format!("{}/anime/{id}/my_list_status", self.base);
        let updated: ListStatus =
            read(self.request(account, cache, self.client.patch(url).form(&form))?)?;
        anime.my_list_status = Some(updated);
        let mut result = anime.activity()?;
        // Some PATCH responses omit optional fields. Re-read if any expected value is missing.
        let details = &current.details;
        if result.details.score != fields.score.unwrap_or(details.score)
            || result.details.repeat != fields.repeat.unwrap_or(details.repeat)
            || result.details.start != fields.start.as_deref().unwrap_or(&details.start)
            || result.details.finish != fields.finish.as_deref().unwrap_or(&details.finish)
            || result.details.notes != fields.notes.as_deref().unwrap_or(&details.notes)
        {
            result = self
                .anime(account, cache, id)?
                .ok_or_else(|| t("tracking.missing"))?
                .activity()?;
        }
        if result.status != Some(target) || !fields.matches(&result) {
            return Err(t("mal.response"));
        }
        if let Some(review) = review {
            review.record(Mal, account.id, change.before, &result);
        }
        Ok(result)
    }

    pub fn advance(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
        playback: &Playback,
    ) -> Result<Outcome> {
        let Some(mut anime) = self.anime(account, cache, id)? else {
            return Ok(Outcome::Missing);
        };
        let mut outcome = anime.activity()?.advance(playback);
        if let Outcome::Set(update) = &mut outcome {
            let status = if update.after.status == Some(WatchState::Finished) {
                "completed"
            } else {
                "watching"
            };
            let url = format!("{}/anime/{id}/my_list_status", self.base);
            let fields = Fields::playback(&update.before, &update.after);
            let mut form = vec![("status", status.to_string())];
            add_fields(&mut form, &fields);
            let patch = self.client.patch(url).form(&form);
            anime.my_list_status = Some(read(self.request(account, cache, patch)?)?);
            let mut saved = anime.activity()?;
            if saved.revision.is_none() || saved.details != update.after.details {
                saved = self
                    .anime(account, cache, id)?
                    .ok_or_else(|| t("tracking.missing"))?
                    .activity()?;
            }
            if saved.status != update.after.status || !fields.matches(&saved) {
                return Err(t("mal.response"));
            }
            update.after = saved;
        }
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{activity::Change, tests::played};
    use super::*;

    #[test]
    fn list_activity_keeps_rewatching_separate_from_the_watch_status() {
        let mut anime = Anime {
            id: 901,
            num_episodes: 0,
            my_list_status: None,
        };
        let empty = anime.activity().unwrap();
        assert_eq!((empty.status, empty.progress, empty.total), (None, 0, None));
        for (state, value) in [
            (WatchState::Pending, "plan_to_watch"),
            (WatchState::Watching, "watching"),
            (WatchState::Paused, "on_hold"),
            (WatchState::Dropped, "dropped"),
            (WatchState::Finished, "completed"),
        ] {
            anime.my_list_status = Some(ListStatus {
                status: value.into(),
                num_episodes_watched: 4,
                is_rewatching: false,
                ..Default::default()
            });
            let current = anime.activity().unwrap();
            assert_eq!((current.status, current.progress), (Some(state), 4));
            assert_eq!(
                anime.status_form(state),
                [
                    ("status", value.to_string()),
                    ("is_rewatching", "false".into())
                ]
            );
        }
        for value in ["on_hold", "completed"] {
            anime.my_list_status.as_mut().unwrap().status = value.into();
            assert_eq!(
                anime.status_form(WatchState::Rewatching),
                [
                    ("status", "completed".to_string()),
                    ("is_rewatching", "true".into())
                ]
            );
        }
        anime.num_episodes = 12;
        assert_eq!(anime.status_form(WatchState::Rewatching).len(), 2);
        assert_eq!(
            anime.status_form(WatchState::Finished)[2],
            ("num_watched_episodes", "12".to_string())
        );
        anime.my_list_status.as_mut().unwrap().is_rewatching = true;
        assert_eq!(
            anime.activity().unwrap().status,
            Some(WatchState::Rewatching)
        );
        assert_eq!(
            anime.activity().unwrap().advance(&played(6)),
            Outcome::Unchanged
        );
        anime.my_list_status.as_mut().unwrap().is_rewatching = false;
        anime.my_list_status.as_mut().unwrap().status = "unknown".into();
        assert!(anime.activity().is_err());
    }

    #[test]
    fn playback_only_sends_new_dates_and_undo_removes_just_those() {
        let mut current = Anime {
            id: 901,
            num_episodes: 12,
            my_list_status: Some(ListStatus {
                status: "plan_to_watch".into(),
                ..Default::default()
            }),
        }
        .activity()
        .unwrap();
        let Outcome::Set(mut update) = current.advance(&played(1)) else {
            panic!("expected a start");
        };
        let mut form = Vec::new();
        add_fields(&mut form, &Fields::playback(&current, &update.after));
        assert_eq!(
            form,
            [
                ("num_watched_episodes", "1".into()),
                ("start_date", "2026-04-06".into())
            ]
        );
        update.after.revision = Some("v1".into());
        let saved = update.after.clone();
        let Action::Save(undo) = saved.resolve(Request::Undo(update)).unwrap() else {
            panic!("expected to undo the start");
        };
        form.clear();
        add_fields(&mut form, &undo.fields);
        assert_eq!(
            form,
            [
                ("num_watched_episodes", "0".into()),
                ("start_date", String::new())
            ]
        );

        current.status = Some(WatchState::Watching);
        current.progress = 11;
        current.details.start = "2026-03-20".into();
        current.details.finish = "2026-04-01".into();
        let Outcome::Set(update) = current.advance(&played(12)) else {
            panic!("expected progress");
        };
        form.clear();
        add_fields(&mut form, &Fields::playback(&current, &update.after));
        assert_eq!(form, [("num_watched_episodes", "12".into())]);
    }

    #[test]
    fn progress_is_monotonic_and_uses_the_remote_total() {
        let mut anime = Anime {
            id: 1,
            num_episodes: 0,
            my_list_status: None,
        };
        assert!(
            matches!(anime.activity().unwrap().advance(&played(901)), Outcome::Set(u) if u.after.status==Some(WatchState::Watching))
        );
        anime.num_episodes = 12;
        assert_eq!(
            anime.activity().unwrap().advance(&played(13)),
            Outcome::OutOfRange
        );
        assert_eq!(
            anime.activity().unwrap().advance(&played(0)),
            Outcome::OutOfRange
        );
        assert!(
            matches!(anime.activity().unwrap().advance(&played(12)), Outcome::Set(u) if u.after.status==Some(WatchState::Finished))
        );
        for (status, n, rewatch) in [
            ("watching", 5, false),
            ("watching", 6, false),
            ("completed", 0, false),
            ("watching", 2, true),
        ] {
            anime.my_list_status = Some(ListStatus {
                status: status.into(),
                num_episodes_watched: n,
                is_rewatching: rewatch,
                ..Default::default()
            });
            assert_eq!(
                anime.activity().unwrap().advance(&played(5)),
                Outcome::Unchanged
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn sign_in_refresh_and_patch_on_loopback() {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let api = Api {
            client: Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(3))
                .build()
                .unwrap(),
            token: format!("{base}/token"),
            base,
        };
        let server = std::thread::spawn(move || {
            let mut requests = vec![];
            for (status, body) in [
                (200, r#"{"access_token":"old","refresh_token":"r1"}"#),
                (200, r#"{"id":42,"name":"test"}"#),
                (401, "{}"),
                (200, r#"{"access_token":"new","refresh_token":"r2"}"#),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","num_episodes_watched":11}}"#,
                ),
                (
                    200,
                    r#"{"status":"completed","num_episodes_watched":12,"updated_at":"v2","finish_date":"2026-04-06"}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"completed","num_episodes_watched":12}}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","num_episodes_watched":5}}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","num_episodes_watched":5}}"#,
                ),
                (
                    200,
                    r#"{"status":"on_hold","num_episodes_watched":5,"is_rewatching":false}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"on_hold","num_episodes_watched":6}}"#,
                ),
                (404, "{}"),
                (
                    200,
                    r#"{"data":[{"node":{"id":901,"title":"Serie","nsfw":"white","num_episodes":12,"average_episode_duration":1440,
                        "genres":[{"id":1,"name":"Action"},{"id":8,"name":"Drama"}],
                        "main_picture":{"large":"https://cdn.myanimelist.net/images/anime/1/2l.jpg","medium":"https://cdn.myanimelist.net/images/anime/1/2.jpg"}},
                        "list_status":{"status":"watching","num_episodes_watched":5}},
                        {"node":{"id":903,"title":"Gris","nsfw":"gray","rating":"pg_13"},"list_status":{"status":"completed","num_episodes_watched":12}},
                        {"node":{"id":904,"title":"Adultos","nsfw":"black","rating":"rx"},"list_status":{"status":"completed","num_episodes_watched":1}}],
                        "paging":{"next":"ignored"}}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","num_episodes_watched":5,"comments":"keep"}}"#,
                ),
                (
                    200,
                    r#"{"status":"watching","num_episodes_watched":6,"score":8,"comments":"keep"}"#,
                ),
                (200, r#"{"id":902,"num_episodes":1}"#),
                (
                    200,
                    r#"{"status":"completed","num_episodes_watched":1,"updated_at":"v1"}"#,
                ),
                (
                    200,
                    r#"{"id":902,"num_episodes":1,"my_list_status":{"status":"completed","num_episodes_watched":1,
                        "updated_at":"v1","start_date":"2026-04-06","finish_date":"2026-04-06"}}"#,
                ),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(&stream);
                let mut head = String::new();
                let mut size = 0;
                while !head.ends_with("\r\n\r\n") {
                    let mut line = String::new();
                    assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                    if let Some(length) = line.to_lowercase().strip_prefix("content-length: ") {
                        size = length.trim().parse().unwrap();
                    }
                    head.push_str(&line);
                }
                let mut bytes = vec![0; size];
                reader.read_exact(&mut bytes).unwrap();
                requests.push((head, String::from_utf8(bytes).unwrap()));
                write!(stream,"HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
            requests
        });
        let (mut account, tokens) = api
            .login(Grant {
                client_id: "test".into(),
                value: "a+b".into(),
                verifier: "proof".into(),
            })
            .unwrap();
        assert_eq!(account.id, 42);
        let mut cache = Some(tokens);
        assert!(
            matches!(api.advance(&mut account,&mut cache,901,&played(12)).unwrap(), Outcome::Set(u) if u.before.progress==11 && u.after.status==Some(WatchState::Finished) && u.after.revision.as_deref()==Some("v2"))
        );
        assert_eq!(Mal.load().unwrap().unwrap().token, "r2");
        Mal.forget().unwrap();
        assert_eq!(
            api.advance(&mut account, &mut cache, 901, &played(5))
                .unwrap(),
            Outcome::Unchanged
        );
        let before = api
            .activity(&mut account, &mut cache, 901, Request::Read)
            .unwrap();
        assert_eq!(before.status, Some(WatchState::Watching));
        let change = Change {
            before,
            status: WatchState::Paused,
            fields: Default::default(),
        };
        let saved = api
            .activity(&mut account, &mut cache, 901, Request::Edit(change))
            .unwrap();
        assert_eq!(
            (saved.status, saved.progress),
            (Some(WatchState::Paused), 5)
        );
        let stale = Change {
            before: saved,
            status: WatchState::Dropped,
            fields: Default::default(),
        };
        assert!(api
            .activity(&mut account, &mut cache, 901, Request::Edit(stale))
            .is_err());
        assert!(api
            .activity(&mut account, &mut cache, 902, Request::Read)
            .is_err());
        let page = api.page(&mut account, &mut cache, 2).unwrap();
        assert!(page.more);
        assert_eq!(
            page.items.iter().map(|item| item.id).collect::<Vec<_>>(),
            [901, 903]
        );
        assert_eq!(page.items[0].mal_id, Some(901));
        assert_eq!(page.items[0].minutes, Some(24));
        assert_eq!(page.items[0].genres, ["Action", "Drama"]);
        assert_eq!(
            page.items[0].cover.as_deref(),
            Some("https://cdn.myanimelist.net/images/anime/1/2l.jpg")
        );
        assert_eq!(
            page.items[0].thumbnail.as_deref(),
            Some("https://cdn.myanimelist.net/images/anime/1/2.jpg")
        );
        let change = serde_json::from_value(serde_json::json!({
            "before":{"mediaId":901, "status":"watching","progress":5,"total":12,
                "details":{"notes":"keep","format":"POINT_10"}},
            "status":"watching","fields":{"score":8,"progress":6}
        }))
        .unwrap();
        let saved = api
            .activity(&mut account, &mut cache, 901, Request::Edit(change))
            .unwrap();
        assert_eq!(saved.details.notes, "keep");
        let Outcome::Set(movie) = api
            .advance(&mut account, &mut cache, 902, &played(1))
            .unwrap()
        else {
            panic!("expected a single-episode completion");
        };
        assert_eq!(movie.after.details.start, "2026-04-06");
        assert_eq!(movie.after.details.finish, "2026-04-06");
        let requests = server.join().unwrap();
        assert_eq!(
            requests[16].1,
            "status=completed&num_watched_episodes=1&start_date=2026-04-06&finish_date=2026-04-06"
        );
        assert!(requests[17].0.starts_with("GET /anime/902?"));
        assert!(requests[12]
            .0
            .starts_with("GET /users/@me/animelist?limit=100&offset=100&nsfw=true&"));
        assert_eq!(requests[14].1, "num_watched_episodes=6&score=8");
        assert!(requests[9]
            .0
            .starts_with("PATCH /anime/901/my_list_status "));
        assert_eq!(requests[9].1, "status=on_hold&is_rewatching=false");
        assert!(requests[10].0.starts_with("GET /anime/901?"));
        assert!(requests[11].0.starts_with("GET /anime/902?"));
        assert!(requests[0].1.contains("code=a%2Bb"));
        assert!(requests[0].1.contains("code_verifier=proof"));
        assert!(requests[1].0.starts_with("GET /users/@me "));
        assert!(requests[2].0.contains("Bearer old"));
        assert_eq!(
            requests[3].1,
            "client_id=test&grant_type=refresh_token&refresh_token=r1"
        );
        assert!(requests[4]
            .0
            .starts_with("GET /anime/901?fields=num_episodes%2Cmy_list_status%7Bstatus%2Cscore"));
        assert!(requests[5]
            .0
            .starts_with("PATCH /anime/901/my_list_status "));
        assert!(requests[5].0.contains("Bearer new"));
        assert_eq!(
            requests[5].1,
            "status=completed&num_watched_episodes=12&finish_date=2026-04-06"
        );
        assert!(requests
            .iter()
            .all(|(_, body)| !body.contains("client_secret")));
    }
}

use super::{
    activity::{Activity, Request, Scale, WatchState},
    auth::{Grant, MAL_REDIRECT},
    Account, Mal, Outcome,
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

#[derive(Deserialize)]
struct ListStatus {
    status: String,
    num_episodes_watched: u32,
    score: u8,
    updated_at: String,
    #[serde(default)]
    is_rewatching: bool,
}

#[derive(Deserialize)]
struct Anime {
    id: u64,
    num_episodes: u32,
    my_list_status: Option<ListStatus>,
}

impl Anime {
    fn activity(&self) -> Result<Activity> {
        let mut entry = Activity::new(self.id, self.num_episodes, Scale::Ten);
        if let Some(list) = &self.my_list_status {
            entry.status = Some(if list.is_rewatching {
                WatchState::Rewatching
            } else {
                match list.status.as_str() {
                    "plan_to_watch" => WatchState::Pending,
                    "watching" => WatchState::Watching,
                    "on_hold" => WatchState::Paused,
                    "dropped" => WatchState::Dropped,
                    "completed" => WatchState::Finished,
                    _ => return Err(t("mal.response")),
                }
            });
            if list.score > 10 || list.updated_at.is_empty() {
                return Err(t("mal.response"));
            }
            entry.progress = list.num_episodes_watched;
            entry.score = f64::from(list.score);
            entry.revision = Some(list.updated_at.clone());
        }
        Ok(entry)
    }
}

fn changes(current: &Activity, target: &Activity) -> Vec<(&'static str, String)> {
    let mut form = Vec::new();
    if current.status != target.status {
        if let Some(status) = target.status {
            let value = match status {
                WatchState::Pending => "plan_to_watch",
                WatchState::Watching => "watching",
                WatchState::Paused => "on_hold",
                WatchState::Dropped => "dropped",
                WatchState::Finished | WatchState::Rewatching => "completed",
            };
            form.push(("status", value.to_string()));
            if status == WatchState::Rewatching || current.status == Some(WatchState::Rewatching) {
                form.push((
                    "is_rewatching",
                    (status == WatchState::Rewatching).to_string(),
                ));
            }
        }
    }
    if current.progress != target.progress {
        form.push(("num_watched_episodes", target.progress.to_string()));
    }
    if current.score != target.score {
        form.push(("score", target.score.to_string()));
    }
    form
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

    fn anime(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
    ) -> Result<Option<Anime>> {
        let url = format!("{}/anime/{id}", self.base);
        let response = self.request(
            account,
            cache,
            self.client
                .get(&url)
                .query(&[("fields", "num_episodes,my_list_status")]),
        )?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let anime: Anime = read(response)?;
        if anime.id != id {
            return Err(t("mal.response"));
        }
        Ok(Some(anime))
    }

    fn save(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        current: &Activity,
        target: &Activity,
    ) -> Result<Activity> {
        let url = format!("{}/anime/{}/my_list_status", self.base, current.media_id);
        if target.status.is_none() {
            let response = self.request(account, cache, self.client.delete(url))?;
            if !response.status().is_success() {
                return Err(t("mal.response"));
            }
            return Ok(target.clone());
        }
        let updated: ListStatus = read(self.request(
            account,
            cache,
            self.client.patch(url).form(&changes(current, target)),
        )?)?;
        let result = Anime {
            id: current.media_id,
            num_episodes: current.total.unwrap_or(0),
            my_list_status: Some(updated),
        }
        .activity()?;
        if result.status != target.status
            || result.progress != target.progress
            || result.score != target.score
        {
            return Err(t("mal.response"));
        }
        Ok(result)
    }

    pub(super) fn activity(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
        request: Request,
    ) -> Result<Activity> {
        let current = self
            .anime(account, cache, id)?
            .ok_or_else(|| t("tracking.missing"))?
            .activity()?;
        match current.requested(request)? {
            Some(target) => self.save(account, cache, &current, &target),
            None => Ok(current),
        }
    }

    pub fn advance(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
        episode: u32,
    ) -> Result<Outcome> {
        let Some(anime) = self.anime(account, cache, id)? else {
            return Ok(Outcome::Missing);
        };
        let mut outcome = anime.activity()?.advance(episode);
        if let Outcome::Set(update) = &mut outcome {
            update.after = self.save(account, cache, &update.before, &update.after)?;
        }
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::super::activity::Change;
    use super::*;

    #[test]
    fn writes_only_edited_fields_and_preserves_rewatching() {
        let mut anime = Anime {
            id: 901,
            num_episodes: 12,
            my_list_status: None,
        };
        let empty = anime.activity().unwrap();
        for (state, value) in [
            (WatchState::Pending, "plan_to_watch"),
            (WatchState::Watching, "watching"),
            (WatchState::Paused, "on_hold"),
            (WatchState::Dropped, "dropped"),
            (WatchState::Finished, "completed"),
            (WatchState::Rewatching, "completed"),
        ] {
            anime.my_list_status = Some(ListStatus {
                status: value.into(),
                num_episodes_watched: 4,
                score: 9,
                updated_at: "v1".into(),
                is_rewatching: state == WatchState::Rewatching,
            });
            let current = anime.activity().unwrap();
            assert_eq!(current.status, Some(state));
            let form = changes(&empty, &current);
            assert!(form.contains(&("status", value.to_string())));
            assert_eq!(
                form.contains(&("is_rewatching", "true".to_string())),
                state == WatchState::Rewatching
            );
            assert_eq!(
                changes(
                    &current,
                    &Activity {
                        score: 0.,
                        ..current.clone()
                    }
                ),
                [("score", "0".into())]
            );
            assert_eq!(
                changes(
                    &current,
                    &Activity {
                        progress: 3,
                        ..current.clone()
                    }
                ),
                [("num_watched_episodes", "3".into())]
            );
        }
        assert_eq!(anime.activity().unwrap().advance(6), Outcome::Unchanged);
        let list = anime.my_list_status.as_mut().unwrap();
        list.is_rewatching = false;
        list.status = "unknown".into();
        assert!(anime.activity().is_err());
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
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","score":0,"updated_at":"v1","num_episodes_watched":11}}"#,
                ),
                (
                    200,
                    r#"{"status":"completed","score":0,"updated_at":"v1","num_episodes_watched":12}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"completed","score":0,"updated_at":"v1","num_episodes_watched":12}}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","score":0,"updated_at":"v1","num_episodes_watched":5}}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","score":0,"updated_at":"v1","num_episodes_watched":5}}"#,
                ),
                (
                    200,
                    r#"{"status":"on_hold","score":0,"updated_at":"v1","num_episodes_watched":5,"is_rewatching":false}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"on_hold","score":0,"updated_at":"v1","num_episodes_watched":6}}"#,
                ),
                (404, "{}"),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"completed","score":0,"updated_at":"v1","num_episodes_watched":12}}"#,
                ),
                (
                    200,
                    r#"{"status":"watching","score":0,"updated_at":"v2","num_episodes_watched":11}"#,
                ),
                (
                    200,
                    r#"{"id":901,"num_episodes":12,"my_list_status":{"status":"watching","score":0,"updated_at":"v2","num_episodes_watched":11}}"#,
                ),
                (
                    200,
                    r#"{"status":"watching","score":8,"updated_at":"v3","num_episodes_watched":10}"#,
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
        let Outcome::Set(done) = api.advance(&mut account, &mut cache, 901, 12).unwrap() else {
            panic!()
        };
        assert_eq!(done.after.status, Some(WatchState::Finished));
        assert_eq!(Mal.load().unwrap().unwrap().token, "r2");
        Mal.forget().unwrap();
        assert_eq!(
            api.advance(&mut account, &mut cache, 901, 5).unwrap(),
            Outcome::Unchanged
        );
        let before = api
            .activity(&mut account, &mut cache, 901, Request::Read)
            .unwrap();
        assert_eq!(before.status, Some(WatchState::Watching));
        let change = Change {
            before,
            status: WatchState::Paused,
            progress: None,
            score: None,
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
            progress: None,
            score: None,
        };
        assert!(api
            .activity(&mut account, &mut cache, 901, Request::Edit(stale))
            .is_err());
        assert!(api
            .activity(&mut account, &mut cache, 902, Request::Read)
            .is_err());
        let restored = api
            .activity(&mut account, &mut cache, 901, Request::Undo(done))
            .unwrap();
        assert_eq!(
            (restored.status, restored.progress),
            (Some(WatchState::Watching), 11)
        );
        let change = Change {
            before: restored,
            status: WatchState::Watching,
            progress: Some(10),
            score: Some(8.),
        };
        let edited = api
            .activity(&mut account, &mut cache, 901, Request::Edit(change))
            .unwrap();
        assert_eq!((edited.progress, edited.score), (10, 8.));
        let requests = server.join().unwrap();
        assert_eq!(requests[13].1, "status=watching&num_watched_episodes=11");
        assert_eq!(requests[15].1, "num_watched_episodes=10&score=8");
        assert!(requests[9]
            .0
            .starts_with("PATCH /anime/901/my_list_status "));
        assert_eq!(requests[9].1, "status=on_hold");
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
            .starts_with("GET /anime/901?fields=num_episodes%2Cmy_list_status "));
        assert!(requests[5]
            .0
            .starts_with("PATCH /anime/901/my_list_status "));
        assert!(requests[5].0.contains("Bearer new"));
        assert_eq!(requests[5].1, "status=completed&num_watched_episodes=12");
        assert!(requests
            .iter()
            .all(|(_, body)| !body.contains("client_secret")));
    }
}

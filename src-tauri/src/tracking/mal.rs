use super::{
    activity::{Activity, Change, WatchState},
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

    fn update(&self, episode: u32) -> Outcome {
        if episode == 0 || (self.num_episodes > 0 && episode > self.num_episodes) {
            return Outcome::OutOfRange;
        }
        if let Some(list) = &self.my_list_status {
            if list.num_episodes_watched >= episode
                || list.status == "completed"
                || list.is_rewatching
            {
                return Outcome::Unchanged;
            }
        }
        Outcome::Set(if episode == self.num_episodes {
            "completed"
        } else {
            "watching"
        })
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

    pub(super) fn activity(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
        change: Option<Change>,
    ) -> Result<Activity> {
        let mut anime = self
            .anime(account, cache, id)?
            .ok_or_else(|| t("tracking.missing"))?;
        let current = anime.activity()?;
        let Some(target) = current.requested(change)? else {
            return Ok(current);
        };
        let url = format!("{}/anime/{id}/my_list_status", self.base);
        let updated: ListStatus = read(self.request(
            account,
            cache,
            self.client.patch(url).form(&anime.status_form(target)),
        )?)?;
        anime.my_list_status = Some(updated);
        let result = anime.activity()?;
        if result.status != Some(target) {
            return Err(t("mal.response"));
        }
        Ok(result)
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
        let update = anime.update(episode);
        let Outcome::Set(status) = update else {
            return Ok(update);
        };
        // MAL uses different field names for reading and writing the watched count.
        let updated: ListStatus = read(
            self.request(
                account,
                cache,
                self.client
                    .patch(format!("{}/anime/{id}/my_list_status", self.base))
                    .form(&[
                        ("status", status),
                        ("num_watched_episodes", &episode.to_string()),
                    ]),
            )?,
        )?;
        if updated.num_episodes_watched < episode {
            return Err(t("mal.response"));
        }
        Ok(update)
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(anime.update(6), Outcome::Unchanged);
        anime.my_list_status.as_mut().unwrap().is_rewatching = false;
        anime.my_list_status.as_mut().unwrap().status = "unknown".into();
        assert!(anime.activity().is_err());
    }

    #[test]
    fn progress_is_monotonic_and_uses_the_remote_total() {
        let mut anime = Anime {
            id: 1,
            num_episodes: 0,
            my_list_status: None,
        };
        assert_eq!(anime.update(901), Outcome::Set("watching"));
        anime.num_episodes = 12;
        assert_eq!(anime.update(13), Outcome::OutOfRange);
        assert_eq!(anime.update(0), Outcome::OutOfRange);
        assert_eq!(anime.update(12), Outcome::Set("completed"));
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
            });
            assert_eq!(anime.update(5), Outcome::Unchanged);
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
                (200, r#"{"status":"completed","num_episodes_watched":12}"#),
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
        assert_eq!(
            api.advance(&mut account, &mut cache, 901, 12).unwrap(),
            Outcome::Set("completed")
        );
        assert_eq!(Mal.load().unwrap().unwrap().token, "r2");
        Mal.forget().unwrap();
        assert_eq!(
            api.advance(&mut account, &mut cache, 901, 5).unwrap(),
            Outcome::Unchanged
        );
        let before = api.activity(&mut account, &mut cache, 901, None).unwrap();
        assert_eq!(before.status, Some(WatchState::Watching));
        let change = Change {
            before,
            status: WatchState::Paused,
        };
        let saved = api
            .activity(&mut account, &mut cache, 901, Some(change))
            .unwrap();
        assert_eq!(
            (saved.status, saved.progress),
            (Some(WatchState::Paused), 5)
        );
        let stale = Change {
            before: saved,
            status: WatchState::Dropped,
        };
        assert!(api
            .activity(&mut account, &mut cache, 901, Some(stale))
            .is_err());
        assert!(api.activity(&mut account, &mut cache, 902, None).is_err());
        let requests = server.join().unwrap();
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

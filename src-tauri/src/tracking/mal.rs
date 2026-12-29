use super::{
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

    pub fn advance(
        &self,
        account: &mut Account,
        cache: &mut Option<Tokens>,
        id: u64,
        episode: u32,
    ) -> Result<Outcome> {
        let url = format!("{}/anime/{id}", self.base);
        let response = self.request(
            account,
            cache,
            self.client
                .get(&url)
                .query(&[("fields", "num_episodes,my_list_status")]),
        )?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(Outcome::Missing);
        }
        let anime: Anime = read(response)?;
        if anime.id != id {
            return Err(t("mal.response"));
        }
        let update = anime.update(episode);
        let Outcome::Set(status) = update else {
            return Ok(update);
        };
        // MAL uses different field names for reading and writing the watched count.
        let updated: ListStatus = read(self.request(
            account,
            cache,
            self.client.patch(format!("{url}/my_list_status")).form(&[
                ("status", status),
                ("num_watched_episodes", &episode.to_string()),
            ]),
        )?)?;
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
        let requests = server.join().unwrap();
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

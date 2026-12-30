use crate::{
    catalog::{err, Result},
    texts::{t, t_with},
};
use reqwest::blocking::{Client, Response};
use serde_json::Value;
use std::{
    fs,
    io::{self, Read},
    path::Path,
    sync::{LazyLock, Mutex, MutexGuard},
    time::{Duration, Instant},
};

static CLIENT: LazyLock<Result<Client>> = LazyLock::new(|| {
    Client::builder()
        .user_agent(concat!("Candyplay/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(16))
        .build()
        .map_err(err)
});
fn client() -> Result<&'static Client> {
    CLIENT.as_ref().map_err(Clone::clone)
}

/// Read a whole reply. The client only limits the wait for each piece, so a slow server could keep
/// a request open for hours. A reply above the size limit gives `None`.
pub(crate) fn body(
    mut from: impl Read,
    limit: usize,
    within: Duration,
) -> io::Result<Option<Vec<u8>>> {
    let start = Instant::now();
    let mut data = Vec::new();
    let mut chunk = [0; 16384];
    loop {
        match from.read(&mut chunk) {
            Ok(0) => return Ok(Some(data)),
            Ok(n) => data.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => (),
            Err(e) => return Err(e),
        }
        if data.len() > limit {
            return Ok(None);
        }
        if start.elapsed() > within {
            return Err(io::ErrorKind::TimedOut.into());
        }
    }
}
fn read(res: Response, limit: usize, seconds: u64) -> Result<Vec<u8>> {
    if !res.status().is_success() || res.content_length().is_some_and(|n| n > limit as u64) {
        return Err(t_with("artwork.unavailable", "status", res.status()));
    }
    body(res, limit, Duration::from_secs(seconds))
        .map_err(err)?
        .ok_or_else(|| t("artwork.tooLarge"))
}
fn json(res: Response) -> Result<Value> {
    serde_json::from_slice(&read(res, 4_000_000, 30)?).map_err(err)
}

// Public rankings use the application ID, never an account or its access token.
pub fn mal_ranking(variables: &Value) -> Result<Value> {
    let (kind, offset) = ranking_page(variables)?;
    let id = crate::tracking::Provider::Mal
        .client_id()
        .ok_or_else(|| t("mal.unconfigured"))?;
    let res = client()?
        .get("https://api.myanimelist.net/v2/anime/ranking")
        .header("X-MAL-CLIENT-ID", id)
        .query(&[
            ("ranking_type", kind),
            ("offset", &offset.to_string()),
            ("limit", "30"),
            ("nsfw", "false"),
            ("fields", "mean,media_type,status,start_date,num_episodes,alternative_titles,nsfw,rating,genres,synopsis"),
        ])
        .send()
        .map_err(|_| t("mal.network"))?;
    match res.status().as_u16() {
        401 | 403 => Err(t("mal.unconfigured")),
        429 => Err(t("mal.busy")),
        200 => json(res).map_err(|_| t("mal.response")),
        status => Err(t_with("mal.failed", "status", status)),
    }
}

fn ranking_page(variables: &Value) -> Result<(&str, u64)> {
    match (variables["category"].as_str(), variables["page"].as_u64()) {
        (Some(kind @ ("all" | "tv" | "movie" | "ova" | "special")), Some(page @ 1..=10000)) => {
            Ok((kind, (page - 1) * 30))
        }
        _ => Err(t("mal.response")),
    }
}

// Public episode pages never need a client ID, account token or local title.
pub(super) fn episode_page(id: u32, offset: u32) -> Result<String> {
    static NEXT_PAGE: LazyLock<Mutex<Instant>> = LazyLock::new(|| Mutex::new(Instant::now()));
    let mut next = slot(&NEXT_PAGE, true).map_err(|_| t("mal.busy"))?;
    let response = client()?
        .get(format!(
            "https://myanimelist.net/anime/{id}/_/episode?offset={offset}"
        ))
        .send()
        .map_err(|_| t("mal.network"))?;
    if response.status().as_u16() == 429 {
        *next = Instant::now() + Duration::from_secs(60);
        return Err(t("mal.busy"));
    }
    String::from_utf8(read(response, 2_000_000, 10)?).map_err(|_| t("mal.response"))
}

// The site's robots.txt asks for ten seconds between requests. Only the show's address is sent.
pub(super) fn filler_page(path: &str) -> Result<String> {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().map_err(err)?;
    if let Some(at) = *last {
        std::thread::sleep(Duration::from_secs(10).saturating_sub(at.elapsed()));
    }
    let response = client()?
        .get(format!("https://www.animefillerlist.com/shows{path}"))
        .send();
    *last = Some(Instant::now());
    String::from_utf8(read(response.map_err(err)?, 4_000_000, 15)?).map_err(err)
}

static NEXT: LazyLock<Mutex<Instant>> = LazyLock::new(|| Mutex::new(Instant::now()));
const INTERVAL: Duration = Duration::from_millis(2150);

// A long Retry-After should not hold the shared lock or leave the calendar spinning.
// Background metadata and list sync still wait for their turn.
fn slot(next: &Mutex<Instant>, interactive: bool) -> Result<MutexGuard<'_, Instant>> {
    loop {
        let mut guard = next.lock().map_err(err)?;
        let delay = guard.saturating_duration_since(Instant::now());
        if delay <= INTERVAL {
            std::thread::sleep(delay);
            *guard = Instant::now() + INTERVAL;
            return Ok(guard);
        }
        if interactive {
            return Err(t("anilist.busy"));
        }
        drop(guard);
        std::thread::sleep(delay);
    }
}

pub fn discovery_graphql(body: Value) -> Result<Value> {
    anilist(body, None, true)
}
pub fn graphql(body: Value) -> Result<Value> {
    anilist(body, None, false)
}
pub(crate) fn authenticated_graphql(token: &str, body: Value) -> Result<Value> {
    anilist(body, Some(token), false)
}
pub(crate) fn interactive_graphql(token: &str, body: Value) -> Result<Value> {
    anilist(body, Some(token), true)
}
fn anilist(body: Value, token: Option<&str>, interactive: bool) -> Result<Value> {
    // Search, metadata and list updates share AniList's rate limit.
    let mut next = slot(&NEXT, interactive)?;
    let mut request = client()?.post("https://graphql.anilist.co").json(&body);
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let res = request.send().map_err(|_| t("anilist.unreachable"))?;
    if res.status().as_u16() == 429 {
        let wait = res
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(60);
        *next = Instant::now() + Duration::from_secs(wait.clamp(1, 300));
        return Err(t("anilist.busy"));
    }
    drop(next);
    if token.is_some() && res.status().as_u16() == 401 {
        return Err(t("anilist.expired"));
    }
    if token.is_some() && res.status().as_u16() == 404 {
        return Ok(Value::Null);
    }
    let data = json(res)?;
    // A partial GraphQL response can omit the list entry needed to decide whether to update.
    if data["data"].is_null()
        || (token.is_some() && data["errors"].as_array().is_some_and(|e| !e.is_empty()))
    {
        return Err(t("anilist.failed"));
    }
    Ok(data)
}
/// A missing translation returns the dotted key, which TMDB cannot use as a locale.
pub fn language() -> String {
    Some(t("tmdb.language"))
        .filter(|l| !l.contains('.'))
        .unwrap_or_else(|| "en-US".into())
}
pub fn tmdb(path: &str, params: &[(&str, &str)]) -> Result<Value> {
    let key = super::token::current().ok_or_else(|| t("tmdb.noToken"))?;
    let res = client()?
        .get(format!("https://api.themoviedb.org/3/{path}"))
        .bearer_auth(key)
        .query(&[("language", language())])
        .query(params)
        .send()
        .map_err(|_| t("tmdb.unreachable"))?;
    if res.status().as_u16() == 401 {
        return Err(t("tmdb.rejected"));
    }
    json(res)
}
pub(super) fn tvmaze(path: &str, params: &[(&str, &str)]) -> Result<Value> {
    let request = client()?.get(format!("https://api.tvmaze.com/{path}"));
    json(request.query(params).send().map_err(err)?)
}
/// Sends one JPEG in a form and returns the reply.
pub(super) fn upload(
    url: &str,
    fields: &[(&str, &str)],
    file: &str,
    jpeg: &[u8],
) -> Result<String> {
    let edge = uuid::Uuid::new_v4().simple().to_string();
    let mut form = Vec::with_capacity(jpeg.len() + 1024);
    for (name, value) in fields {
        form.extend_from_slice(
            format!(
                "--{edge}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    form.extend_from_slice(
        format!("--{edge}\r\nContent-Disposition: form-data; name=\"{file}\"; filename=\"episode.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n")
            .as_bytes(),
    );
    form.extend_from_slice(jpeg);
    form.extend_from_slice(format!("\r\n--{edge}--\r\n").as_bytes());
    let res = client()?
        .post(url)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={edge}"),
        )
        .body(form)
        .send()
        .map_err(err)?;
    String::from_utf8(read(res, 100_000, 15)?).map_err(err)
}
pub(super) fn is_image(url: &str) -> bool {
    client()
        .and_then(|c| c.get(url).send().map_err(err))
        .is_ok_and(|res| {
            res.status().is_success()
                && res
                    .headers()
                    .get("content-type")
                    .is_some_and(|kind| kind.as_bytes().starts_with(b"image/"))
                && res.content_length() != Some(0)
        })
}
pub fn id_for(data: impl std::hash::Hash) -> String {
    use std::hash::Hasher;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
pub(crate) fn image_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| {
        u.scheme() == "https"
            && u.port().is_none()
            && u.username().is_empty()
            && u.password().is_none()
            && match u.host_str() {
                Some("image.tmdb.org") => u.path().starts_with("/t/p/"),
                Some(
                    "s4.anilist.co" | "s3.anilist.co" | "s.anilist.co" | "s2.anilist.co"
                    | "s1.anilist.co",
                ) => {
                    u.path().starts_with("/file/anilistcdn/media/anime/")
                        || u.path().starts_with("/file/anilistcdn/character/medium/")
                }
                _ => false,
            }
    })
}
pub fn image(dir: &Path, url: &str) -> Option<String> {
    if !image_url(url) {
        return None;
    }
    let hash = id_for(url);
    for ext in ["jpg", "png", "webp"] {
        let file = format!("{hash}.{ext}");
        if dir.join(&file).is_file() {
            return Some(file);
        }
    }
    let bytes = read(client().ok()?.get(url).send().ok()?, 12_000_000, 60).ok()?;
    let ext = if bytes.starts_with(b"\xFF\xD8\xFF") {
        "jpg"
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        "webp"
    } else {
        return None;
    };
    fs::create_dir_all(dir).ok()?;
    let file = format!("{hash}.{ext}");
    let tmp = dir.join(uuid::Uuid::new_v4().to_string());
    fs::write(&tmp, bytes).ok()?;
    if fs::rename(&tmp, dir.join(&file)).is_err() {
        let _ = fs::remove_file(tmp);
    }
    dir.join(&file).is_file().then_some(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mal_pages_use_fixed_categories_and_offsets() {
        use serde_json::json;
        for category in ["all", "tv", "movie", "ova", "special"] {
            for (page, offset) in [(1, 0), (2, 30), (15, 420)] {
                let vars = json!({"category":category,"page":page});
                assert_eq!(ranking_page(&vars).unwrap(), (category, offset));
            }
        }
        for page in [0, -1, 10001] {
            assert!(ranking_page(&json!({"category":"all","page":page})).is_err());
        }
        assert!(ranking_page(&json!({"category":"other","page":1})).is_err());
    }

    #[test]
    fn discovery_respects_cooldown_without_queueing_retries() {
        let until = Instant::now() + Duration::from_secs(60);
        let next = Mutex::new(until);
        for _ in 0..2 {
            assert_eq!(slot(&next, true).unwrap_err(), t("anilist.busy"));
            assert_eq!(*next.lock().unwrap(), until);
        }
        *next.lock().unwrap() = Instant::now();
        let before = Instant::now();
        assert!(*slot(&next, true).unwrap() >= before + INTERVAL);
    }

    #[test]
    fn english_without_texts() {
        assert_eq!(language(), "en-US");
    }
    #[test]
    fn replies_are_limited_in_size_and_total_time() {
        struct Slow;
        impl Read for Slow {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                std::thread::sleep(Duration::from_millis(5));
                buf[0] = b'a';
                Ok(1)
            }
        }
        let minute = Duration::from_secs(60);
        assert_eq!(body(&b"hola"[..], 4, minute).unwrap().unwrap(), b"hola");
        assert!(body(&b"hola"[..], 3, minute).unwrap().is_none());
        assert!(body(io::repeat(0), 100_000, minute).unwrap().is_none());
        let late = body(Slow, 100_000, Duration::from_millis(50)).unwrap_err();
        assert_eq!(late.kind(), io::ErrorKind::TimedOut);
    }
    #[test]
    fn hosts() {
        assert!(image_url("https://image.tmdb.org/t/p/w500/a.jpg"));
        assert!(!image_url(
            "https://image.tmdb.org.ejemplo.com/t/p/w500/a.jpg"
        ));
        assert!(!image_url("http://127.0.0.1/p.png"));
        assert!(!image_url(
            "https://s4.anilist.co@localhost/file/anilistcdn/media/anime/a.jpg"
        ));
    }
}

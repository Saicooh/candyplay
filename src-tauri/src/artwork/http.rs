//! Solo se contacta a los proveedores conocidos. El cliente nativo añade el token de TMDB.
use crate::{
    catalog::{err, Result},
    texts::{t, t_with},
};
use reqwest::blocking::{Client, Response};
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::Path,
    sync::{LazyLock, Mutex},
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

fn read(res: Response, limit: u64) -> Result<Vec<u8>> {
    if !res.status().is_success() || res.content_length().is_some_and(|n| n > limit) {
        return Err(t_with("artwork.unavailable", "status", res.status()));
    }
    let mut buf = Vec::new();
    res.take(limit + 1).read_to_end(&mut buf).map_err(err)?;
    if buf.len() as u64 > limit {
        return Err(t("artwork.tooLarge"));
    }
    Ok(buf)
}
fn json(res: Response) -> Result<Value> {
    serde_json::from_slice(&read(res, 4_000_000)?).map_err(err)
}

static NEXT: LazyLock<Mutex<Instant>> = LazyLock::new(|| Mutex::new(Instant::now()));
pub fn graphql(body: Value) -> Result<Value> {
    anilist(body, None)
}
pub(crate) fn authenticated_graphql(token: &str, body: Value) -> Result<Value> {
    anilist(body, Some(token))
}
fn anilist(body: Value, token: Option<&str>) -> Result<Value> {
    // El buscador, las fichas y las listas comparten el límite de AniList.
    let mut next = NEXT.lock().map_err(err)?;
    std::thread::sleep(next.saturating_duration_since(Instant::now()));
    *next = Instant::now() + Duration::from_millis(2150);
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
    // No escribir basándose en un resultado parcial (p. ej. si falló mediaListEntry).
    if data["data"].is_null()
        || (token.is_some() && data["errors"].as_array().is_some_and(|e| !e.is_empty()))
    {
        return Err(t("anilist.failed"));
    }
    Ok(data)
}
/// Idioma en el que se piden las fichas a TMDB. Si falta el texto, `t` devuelve la clave, que no es un idioma.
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
                ) => u.path().starts_with("/file/anilistcdn/media/anime/"),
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
    let bytes = read(client().ok()?.get(url).send().ok()?, 12_000_000).ok()?;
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
    fn english_without_texts() {
        assert_eq!(language(), "en-US");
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

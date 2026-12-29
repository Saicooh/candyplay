use super::{AniList, Mal, Provider};
use crate::{
    catalog::Result,
    texts::{t, t_with},
};
use reqwest::Url;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::atomic::Ordering,
    thread::sleep,
    time::{Duration, Instant},
};
use uuid::Uuid;

pub const MAL_REDIRECT: &str = "http://127.0.0.1:52841/callback";
const ANILIST_REDIRECT: &str = "http://127.0.0.1:52842/callback";

impl Provider {
    pub(crate) fn client_id(self) -> Option<String> {
        let (name, embedded) = match self {
            Mal => (
                "CANDYPLAY_MAL_CLIENT_ID",
                option_env!("CANDYPLAY_MAL_CLIENT_ID"),
            ),
            AniList => (
                "CANDYPLAY_ANILIST_CLIENT_ID",
                option_env!("CANDYPLAY_ANILIST_CLIENT_ID"),
            ),
        };
        let valid = |value: &str| {
            let id = value.trim();
            let ok = match self {
                Mal => id.len() == 32 && id.bytes().all(|b| b.is_ascii_alphanumeric()),
                AniList => id
                    .parse::<u32>()
                    .is_ok_and(|n| n > 0 && n.to_string() == id),
            };
            ok.then(|| id.to_owned())
        };
        embedded
            .and_then(valid)
            .or_else(|| valid(&std::env::var(name).ok()?))
    }

    fn redirect(self) -> &'static str {
        match self {
            Mal => MAL_REDIRECT,
            AniList => ANILIST_REDIRECT,
        }
    }
}

#[cfg(windows)]
pub(crate) fn browse(url: &str) -> Result<()> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let wide: Vec<_> = url.encode_utf16().chain([0]).collect();
    let code = unsafe {
        ShellExecuteW(
            null_mut(),
            windows_sys::w!("open"),
            wide.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if code as isize <= 32 {
        return Err(t("tracking.browser"));
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn browse(_: &str) -> Result<()> {
    Err(t("token.needsWindows"))
}

pub struct Grant {
    pub client_id: String,
    pub value: String,
    pub verifier: String,
}

fn authorization(provider: Provider, client: &str, state: &str, verifier: &str) -> Url {
    let endpoint = match provider {
        Mal => "https://myanimelist.net/v1/oauth2/authorize",
        AniList => "https://anilist.co/api/v2/oauth/authorize",
    };
    let mut url = Url::parse(endpoint).unwrap();
    url.query_pairs_mut().extend_pairs([
        ("client_id", client),
        ("state", state),
        (
            "response_type",
            if provider == Mal { "code" } else { "token" },
        ),
    ]);
    if provider == Mal {
        url.query_pairs_mut().extend_pairs([
            ("redirect_uri", MAL_REDIRECT),
            ("code_challenge", verifier),
            ("code_challenge_method", "plain"),
        ]);
    }
    url
}

// Returning None keeps the listener open for the current sign-in attempt.
fn callback(provider: Provider, fields: &str, expected: &str) -> Option<Result<String>> {
    let url = Url::parse(&format!("{}?{fields}", provider.redirect())).ok()?;
    let field = if provider == Mal {
        "code"
    } else {
        "access_token"
    };
    let mut state = None;
    let mut value = None;
    let mut denied = false;
    for (key, part) in url.query_pairs() {
        match key.as_ref() {
            "state" if state.is_none() => state = Some(part),
            k if k == field && value.is_none() => value = Some(part),
            "state" | "code" | "access_token" => return None,
            "error" => denied = true,
            _ => (),
        }
    }
    if state.as_deref() != Some(expected) {
        return None;
    }
    if denied {
        return Some(Err(t_with("tracking.denied", "service", provider.name())));
    }
    Some(Ok(value
        .filter(|s| !s.is_empty() && !s.contains(char::is_control))?
        .into_owned()))
}

fn reply(stream: &mut TcpStream, valid: bool, message: &str, nonce: Option<&str>) {
    let status = if valid { "200 OK" } else { "400 Bad Request" };
    let mime = if nonce.is_some() {
        "text/html"
    } else {
        "text/plain"
    };
    let script = nonce
        .map(|n| format!("script-src 'nonce-{n}'; style-src 'nonce-{n}'; connect-src 'self';"))
        .unwrap_or_default();
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; base-uri 'none'; frame-ancestors 'none'; {script}\r\nConnection: close\r\n\r\n{message}",message.len());
}

/// Limits the whole request. A client that sends one byte at a time would renew a plain timeout.
struct Timed<'a>(&'a TcpStream, Instant);
impl Read for Timed<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.1.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        self.0.set_read_timeout(Some(left))?;
        self.0.read(buf)
    }
}

fn receive(mut stream: TcpStream, provider: Provider, state: &str) -> Option<Result<String>> {
    stream.set_nonblocking(false).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    let request = Timed(&stream, Instant::now() + Duration::from_secs(3));
    let mut input = BufReader::new(request.take(16384));
    let mut line = String::new();
    input.read_line(&mut line).ok()?;
    let mut words = line.split_whitespace();
    let (method, path) = (words.next()?, words.next()?);
    let host = stream.local_addr().ok()?.to_string();
    let mut local = false;
    let mut origin = false;
    let mut marker = false;
    let mut length: Option<usize> = None;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header).ok()? == 0 {
            return None;
        }
        if header == "\r\n" {
            break;
        }
        let (key, raw) = header.split_once(':')?;
        let value = raw.trim();
        match key.to_ascii_lowercase().as_str() {
            "host" => local = value == host,
            "origin" => origin = value == format!("http://{host}"),
            "x-candyplay" => marker = value == "AniList",
            "content-length" => length = Some(value.parse().ok()?),
            _ => (),
        }
    }
    let result = match (provider, method, path) {
        (Mal, "GET", path) if local => path
            .strip_prefix("/callback?")
            .and_then(|s| callback(Mal, s, state)),
        (AniList, "GET", path)
            if local && (path == "/callback" || path.starts_with("/callback?")) =>
        {
            // Use the same nonce in the callback page and its Content Security Policy.
            let nonce = Uuid::new_v4().simple().to_string();
            let html = include_str!("callback.html")
                .replace("NONCE", &nonce)
                .replace(
                    "INVALID",
                    &t("tracking.invalid")
                        .replace('&', "&amp;")
                        .replace('<', "&lt;"),
                );
            reply(&mut stream, true, &html, Some(&nonce));
            return None;
        }
        (AniList, "POST", "/callback") if local && origin && marker => {
            let mut body = vec![0; length.filter(|&n| n <= 8192)?];
            input.read_exact(&mut body).ok()?;
            callback(AniList, std::str::from_utf8(&body).ok()?, state)
        }
        _ => None,
    };
    let message = match &result {
        Some(Ok(_)) => t("tracking.returnToApp"),
        Some(Err(error)) => error.clone(),
        None => t("tracking.invalid"),
    };
    let body = match provider {
        Mal => format!("Candyplay\n\n{message}"),
        AniList => message,
    };
    reply(&mut stream, result.is_some(), &body, None);
    result
}

pub fn authorize(provider: Provider) -> Result<Grant> {
    let client_id = provider
        .client_id()
        .ok_or_else(|| t_with("tracking.unavailable", "service", provider.name()))?;
    let port = Url::parse(provider.redirect()).unwrap().port().unwrap();
    let unavailable = |_| t_with("tracking.port", "port", port);
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(unavailable)?;
    listener.set_nonblocking(true).map_err(unavailable)?;
    provider.cancelled().store(false, Ordering::Release);
    let state = Uuid::new_v4().simple().to_string();
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    browse(authorization(provider, &client_id, &state, &verifier).as_str())?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(180) {
        provider.check_cancelled()?;
        match listener.accept() {
            Ok((stream, _)) => {
                if let Some(result) = receive(stream, provider, &state) {
                    return Ok(Grant {
                        client_id,
                        value: result?,
                        verifier,
                    });
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                sleep(Duration::from_millis(100))
            }
            Err(e) => return Err(unavailable(e)),
        }
    }
    Err(t("tracking.timeout"))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_redirect_does_not_reflect_the_code() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let client = std::thread::spawn(move || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            write!(stream, "GET /callback?code=only-for-candyplay&state=abc HTTP/1.1\r\nHost: {address}\r\n\r\n").unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            assert!(response.starts_with("HTTP/1.1 200 OK"));
            assert!(response.contains("Cache-Control: no-store"));
            assert!(!response.contains("only-for-candyplay"));
        });
        let code = receive(listener.accept().unwrap().0, Mal, "abc")
            .unwrap()
            .unwrap();
        assert_eq!(code, "only-for-candyplay");
        client.join().unwrap();
    }

    #[test]
    fn a_slow_client_cannot_hold_the_sign_in() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let slow = std::thread::spawn(move || {
            while client.write_all(b"a").is_ok() {
                sleep(Duration::from_millis(200));
            }
        });
        let start = Instant::now();
        assert!(receive(listener.accept().unwrap().0, Mal, "abc").is_none());
        assert!(start.elapsed() < Duration::from_secs(6));
        slow.join().unwrap();
    }

    #[test]
    fn only_accept_the_expected_local_callback() {
        let callback = |line: &str, state: &str| {
            let query = line
                .strip_prefix("GET /callback?")?
                .split_whitespace()
                .next()?;
            super::callback(Mal, query, state)
        };
        let url = authorization(Mal, "client", "abc", "verifier");
        let fields: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(fields["client_id"], "client");
        assert_eq!(fields["state"], "abc");
        assert_eq!(fields["redirect_uri"], MAL_REDIRECT);
        assert_eq!(fields["code_challenge_method"], "plain");
        assert_eq!(fields["code_challenge"], "verifier");
        assert!(!fields.contains_key("client_secret"));
        for line in [
            "GET /callback?state=wrong&code=a HTTP/1.1",
            "GET /callback?code=a HTTP/1.1",
            "GET /callback?state=abc&code= HTTP/1.1",
            "GET /callback?state=abc&state=xyz&code=a HTTP/1.1",
            "GET /other?state=abc&code=a HTTP/1.1",
            "POST /callback?state=abc&code=a HTTP/1.1",
        ] {
            assert!(callback(line, "abc").is_none());
        }
        assert!(callback(
            "GET /callback?state=abc&error=access_denied HTTP/1.1",
            "abc"
        )
        .unwrap()
        .is_err());
        assert_eq!(
            callback("GET /callback?code=a%2Bb%3D&state=abc HTTP/1.1", "abc")
                .unwrap()
                .unwrap(),
            "a+b="
        );
    }

    #[test]
    fn anilist_token_is_accepted_only_from_the_local_page_for_this_attempt() {
        let url = authorization(AniList, "123", "abc", "unused");
        assert_eq!(
            url.as_str(),
            "https://anilist.co/api/v2/oauth/authorize?client_id=123&state=abc&response_type=token"
        );
        assert_eq!(AniList.redirect(), "http://127.0.0.1:52842/callback");
        for fields in [
            "access_token=b",
            "access_token=b&state=wrong",
            "state=abc&access_token=a&access_token=b",
            "state=abc&code=c",
        ] {
            assert!(callback(AniList, fields, "abc").is_none());
        }
        assert!(callback(AniList, "state=abc&error=access_denied", "abc")
            .unwrap()
            .is_err());

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let exchange = |request: String| {
            let mut stream = TcpStream::connect(address).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            stream.write_all(request.as_bytes()).unwrap();
            let result = receive(listener.accept().unwrap().0, AniList, "abc");
            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            assert!(!response.contains("fake-token"));
            (result, response)
        };
        let (first, html) = exchange(format!("GET /callback HTTP/1.1\r\nHost: {address}\r\n\r\n"));
        assert!(first.is_none());
        assert!(html.contains("Content-Security-Policy: default-src 'none'"));
        assert!(html.contains("history.replaceState"));
        assert!(html.contains("Cache-Control: no-store"));
        assert!(!html.contains("NONCE"));
        let post = |origin: &str, marker: &str, state: &str| {
            let body = format!("access_token=fake-token&token_type=Bearer&state={state}");
            exchange(format!("POST /callback HTTP/1.1\r\nHost: {address}\r\nOrigin: {origin}\r\nX-Candyplay: {marker}\r\nContent-Length: {}\r\n\r\n{body}",body.len()))
        };
        let local = format!("http://{address}");
        assert!(post("https://example.org", "AniList", "abc").0.is_none());
        assert!(post(&local, "", "abc").0.is_none());
        assert!(post(&local, "AniList", "stale").0.is_none());
        let (result, response) = post(&local, "AniList", "abc");
        assert_eq!(result.unwrap().unwrap(), "fake-token");
        assert!(response.starts_with("HTTP/1.1 200 OK"));
    }
}

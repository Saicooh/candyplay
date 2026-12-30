//! Public images of an episode, for the Discord activity.
use super::http;
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

fn same_show(a: &str, b: &str) -> bool {
    let plain = |s: &str| {
        s.nfkd()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let a = plain(a);
    !a.is_empty() && a == plain(b)
}

fn https(value: &Value) -> Option<String> {
    let url = value.as_str()?.trim();
    reqwest::Url::parse(url)
        .is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some())
        .then(|| url.to_owned())
}

/// TVMaze's image for the episode. The search is loose, so the name has to match.
pub(crate) fn episode_still(titles: &[String], season: i64, episode: i64) -> Option<String> {
    for title in titles {
        let Ok(show) = http::tvmaze("singlesearch/shows", &[("q", title)]) else {
            continue;
        };
        let (Some(id), Some(name)) = (show["id"].as_u64(), show["name"].as_str()) else {
            continue;
        };
        if !same_show(title, name) {
            continue;
        }
        let Ok(found) = http::tvmaze(
            &format!("shows/{id}/episodebynumber"),
            &[
                ("season", &season.to_string()),
                ("number", &episode.to_string()),
            ],
        ) else {
            continue;
        };
        // Another spelling of the name leads to this same episode.
        return https(&found["image"]["original"]).or_else(|| https(&found["image"]["medium"]));
    }
    None
}

struct Host {
    url: &'static str,
    file: &'static str,
    fields: &'static [(&'static str, &'static str)],
    link: fn(&str) -> Option<String>,
}
fn text(reply: &str) -> Option<String> {
    https(&reply.into())
}
/// Free hosts that need no account. The key is the public one in freeimage.host's documentation.
const HOSTS: [Host; 5] = [
    Host {
        url: "https://x0.at/",
        file: "file",
        fields: &[],
        link: text,
    },
    Host {
        url: "https://litterbox.catbox.moe/resources/internals/api.php",
        file: "fileToUpload",
        fields: &[("reqtype", "fileupload"), ("time", "72h")],
        link: text,
    },
    Host {
        url: "https://freeimage.host/api/1/upload",
        file: "source",
        fields: &[
            ("key", "6d207e02198a847aa98d0a2a901485a5"),
            ("action", "upload"),
            ("format", "txt"),
        ],
        link: text,
    },
    Host {
        url: "https://imglink.cc/api/upload",
        file: "file",
        fields: &[("visibility", "private")],
        link: |reply| https(&serde_json::from_str::<Value>(reply).ok()?["images"][0]["url"]),
    },
    Host {
        url: "https://tempfile.org/api/upload/local",
        file: "files",
        fields: &[("expiryHours", "24")],
        // The link in the reply is a web page. This one is the image.
        link: |reply| {
            let page = https(&serde_json::from_str::<Value>(reply).ok()?["files"][0]["url"])?;
            Some(format!("{}/preview", page.trim_end_matches('/')))
        },
    },
];

/// One host at a time, so the frame ends up in a single place.
pub(crate) fn upload_frame(jpeg: &[u8], wanted: impl Fn() -> bool) -> Option<String> {
    HOSTS.iter().find_map(|host| {
        if !wanted() {
            return None;
        }
        let reply = http::upload(host.url, host.fields, host.file, jpeg).ok()?;
        (host.link)(&reply)
    })
}

/// Discord can accept an image and then fail to show it. `asset` is its name for that image.
pub(crate) fn discord_shows(asset: &str) -> bool {
    let Some(path) = asset.strip_prefix("mp:external/") else {
        return true;
    };
    let mark = if path.contains('?') { '&' } else { '?' };
    let url = format!("https://media.discordapp.net/external/{path}{mark}width=128&height=128");
    // A new image may not be ready the first time.
    http::is_image(&url) || {
        std::thread::sleep(std::time::Duration::from_millis(750));
        http::is_image(&url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_same_show() {
        assert!(same_show("Pokémon", "pokemon"));
        assert!(same_show("名探偵コナン", "名探偵コナン"));
        assert!(!same_show("名探偵コナン", "星空"));
        assert!(!same_show("Meitantei Conan", "Meitantei Conan: Hannin"));
        assert!(!same_show("!!!", "???"));
    }

    #[test]
    fn links_from_each_host() {
        let link = |i: usize, reply: &str| (HOSTS[i].link)(reply);
        assert_eq!(
            link(0, "https://x0.at/a.jpg\n").as_deref(),
            Some("https://x0.at/a.jpg")
        );
        assert_eq!(link(1, "Error"), None);
        assert_eq!(link(2, "http://iili.io/a.jpg"), None);
        assert_eq!(
            link(3, r#"{"images":[{"url":"https://imglink.cc/a.jpg"}]}"#).as_deref(),
            Some("https://imglink.cc/a.jpg")
        );
        assert_eq!(
            link(4, r#"{"files":[{"url":"https://tempfile.org/a/"}]}"#).as_deref(),
            Some("https://tempfile.org/a/preview")
        );
        assert_eq!(link(4, "{}"), None);
    }

    #[test]
    fn nothing_is_uploaded_once_hidden() {
        assert_eq!(upload_frame(b"", || false), None);
    }

    #[test]
    #[ignore = "contacts TVMaze"]
    fn live_still() {
        assert!(episode_still(&["Breaking Bad".into()], 2, 5).is_some());
        assert_eq!(episode_still(&["Meitantei Conan".into()], 1, 1), None);
    }

    #[test]
    #[ignore = "uploads a plain gray image to the public hosts"]
    fn live_hosts() {
        let mut jpeg = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(64, 36, image::Rgb([128; 3]))
            .write_to(&mut jpeg, image::ImageFormat::Jpeg)
            .unwrap();
        let jpeg = jpeg.into_inner();
        std::thread::scope(|scope| {
            for host in &HOSTS {
                let jpeg = &jpeg;
                scope.spawn(move || {
                    let reply = http::upload(host.url, host.fields, host.file, jpeg);
                    let link = reply.as_ref().ok().and_then(|r| (host.link)(r));
                    let shown = link.as_deref().is_some_and(http::is_image);
                    println!("{}: {link:?} image={shown} {:?}", host.url, reply.err());
                });
            }
        });
    }
}

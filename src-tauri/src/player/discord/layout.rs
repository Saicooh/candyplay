use super::{Episode, APPLICATION_ID};
use crate::{artwork, room::Party};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

// VLC-RPC asset keys are scoped to its application ID. Use public URLs here.
const PLAYING: &str =
    "https://cdn.discordapp.com/app-assets/1345358480671772683/1346544573677174815.png";
const PAUSED: &str =
    "https://cdn.discordapp.com/app-assets/1345358480671772683/1346545358028673084.png";
pub(super) static LOGO: LazyLock<String> = LazyLock::new(|| {
    format!("https://cdn.discordapp.com/app-icons/{APPLICATION_ID}/c4af6a378b8443b624c72b8aa520f785.png")
});

/// Only for this program: it is removed before the activity is sent.
pub(super) const FALLBACK: &str = "fallback";

// The episode label already includes the season. Strip only a matching season suffix.
static SEASON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\s+(?:(?:season|part|temporada)\s*(\d{1,2})|s(\d{1,2})|(\d{1,2})(?:st|nd|rd|th)\s+season)$").unwrap()
});

fn series_title(title: &str, season: i64) -> &str {
    if let Some(suffix) = SEASON.captures(title) {
        let number = suffix
            .iter()
            .skip(1)
            .flatten()
            .next()
            .and_then(|s| s.as_str().parse().ok());
        if number == Some(season) {
            return &title[..suffix.get(0).unwrap().start()];
        }
    }
    title
}

// Match VLC-RPC's UTF-16 limit while truncating at a UTF-8 character boundary.
pub(super) fn line(text: &str) -> String {
    let mut s = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let length = s.encode_utf16().count();
    if length > 128 {
        let mut units = 0;
        let end = s
            .char_indices()
            .find(|(_, c)| {
                units += c.len_utf16();
                units > 125
            })
            .unwrap()
            .0;
        s.truncate(end);
        s.push_str("...");
    } else if length == 1 {
        s.push('\u{200b}');
    }
    s
}

fn public_title(value: &Value) -> Option<&str> {
    artwork::safe_query(value.as_str()?).ok()
}

fn movie(art: &Value) -> bool {
    art["format"] == "MOVIE" || art["selection"]["source"] == "movie"
}

/// Names for looking up the episode in a catalog. Movies keep their poster.
pub(super) fn titles(e: &Episode, art: &Value) -> Vec<String> {
    let mut titles = Vec::new();
    if movie(art) || e.episode < 1 {
        return titles;
    }
    for title in [
        public_title(&art["title"]),
        artwork::safe_query(&e.title).ok(),
    ] {
        let Some(title) = title else { continue };
        for name in [series_title(title, e.season), title] {
            if !titles.iter().any(|t| t == name) {
                titles.push(name.to_owned());
            }
        }
    }
    titles
}

/// The poster stays as the replacement if Discord can't show the image.
pub(super) fn thumbnail(card: &mut Value, image: &str) {
    let poster = std::mem::replace(&mut card["assets"]["large_image"], json!(image));
    card[FALLBACK] = poster;
}

pub(super) fn card(e: &Episode, show_title: bool, art: &Value, prefer_mal: bool) -> Value {
    let title = public_title(&art["title"]).unwrap_or_else(|| e.title.trim());
    let movie = movie(art);
    let title = if movie {
        title
    } else {
        series_title(title, e.season)
    };
    let poster = art["posterUrl"]
        .as_str()
        .filter(|s| artwork::image_url(s))
        .unwrap_or(&LOGO);
    let mut card = json!({
        "type": 3, "instance": false, "status_display_type": 2,
        "details": line(title), "assets": {"large_image": poster}
    });
    if movie {
        if let Some(year) = art["year"].as_u64() {
            card["state"] = json!(year.to_string());
        }
    } else {
        let mut state = format!("S{}E{}", e.season, e.episode);
        if show_title {
            if let Some(name) = public_title(&art["details"][e.episode.to_string()]["title"])
                .filter(|name| !title.to_lowercase().contains(&name.to_lowercase()))
            {
                state.push_str(&format!(": {name}"));
            }
        }
        card["state"] = json!(line(&state));
    }
    let selection = &art["selection"];
    if let (Some(source), Some(id)) = (selection["source"].as_str(), selection["id"].as_u64()) {
        let (name, url) = match source {
            "anilist" if prefer_mal => {
                let Some(mal) = art["malId"].as_u64().filter(|n| *n > 0) else {
                    return card;
                };
                (
                    "MyAnimeList",
                    format!("https://myanimelist.net/anime/{mal}"),
                )
            }
            "anilist" => ("AniList", format!("https://anilist.co/anime/{id}")),
            "tv" | "movie" => ("TMDB", format!("https://www.themoviedb.org/{source}/{id}")),
            _ => return card,
        };
        card["buttons"] = json!([{"label": format!("View on {name}"), "url": url}]);
    }
    card
}

pub(super) fn unmatched() -> Value {
    json!({
        "type": 3, "instance": false, "status_display_type": 2,
        "details": "Watching a video", "assets": {"large_image": LOGO.as_str()}
    })
}

/// Before the player opens there is nothing to say about the episode.
pub(super) fn lobby() -> Value {
    json!({
        "type": 3, "instance": false, "status_display_type": 2,
        "details": "Watching together", "state": "Choosing an episode",
        "assets": {"large_image": LOGO.as_str()}
    })
}

/// Discord adds the number of people after the state and cuts long lines, so the episode name moves
/// to the text of the image.
pub(super) fn room(card: &mut Value) {
    let full = card["state"].as_str().map(str::to_owned);
    let state = match &full {
        Some(full) => {
            let label = match full.split_once(": ") {
                Some((label, _)) => {
                    card["assets"]["large_text"] = json!(full);
                    label
                }
                None => full,
            };
            format!("{label} · In a room")
        }
        None => "In a room".into(),
    };
    card["state"] = json!(state);
}

/// Game invites use a Playing activity. A secret and custom buttons are mutually exclusive.
pub(super) fn invite(card: &mut Value, party: &Party) {
    card["party"] = json!({"id": party.id, "size": [party.people, party.seats]});
    let Some(link) = &party.link else { return };
    if crate::room::discord_link(link) {
        card["type"] = json!(0);
        card["instance"] = json!(true);
        card["party"]["privacy"] = json!(1);
        // Desktop RPC expects platform names, unlike the bit flags used in the Social SDK.
        card["supported_platforms"] = json!(["desktop"]);
        card["secrets"] = json!({"join": link});
        card.as_object_mut().unwrap().remove("buttons");
    } else {
        // A long custom hostname can exceed the RPC secret limit. Never truncate a key.
        link_button(card, link);
    }
}

/// Older clients can reject Game Invites. Keep the web invitation available in that case.
pub(super) fn use_button(card: &mut Value) {
    let Some(obj) = card.as_object_mut() else {
        return;
    };
    let Some(secrets) = obj.remove("secrets") else {
        return;
    };
    obj.remove("supported_platforms");
    card["type"] = json!(3);
    card["instance"] = json!(false);
    if let Some(party) = card["party"].as_object_mut() {
        party.remove("privacy");
    }
    if let Some(link) = secrets["join"].as_str() {
        link_button(card, link);
    }
}

fn link_button(card: &mut Value, link: &str) {
    let mut buttons = vec![json!({"label": "Join the room", "url": link})];
    buttons.extend(
        card["buttons"]
            .as_array()
            .into_iter()
            .flatten()
            .take(1)
            .cloned(),
    );
    card["buttons"] = json!(buttons);
}

pub(super) fn indicator(card: &mut Value, paused: bool) {
    let (image, label) = if paused {
        (PAUSED, "Paused")
    } else {
        (PLAYING, "Playing")
    };
    card["assets"]["small_image"] = json!(image);
    card["assets"]["small_text"] = json!(label);
}

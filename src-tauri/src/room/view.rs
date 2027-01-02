//! What the screens see of the room: opened, checked and with nothing that a stranger could abuse.
use super::seal::{Keys, Kind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The most times that a reaction counts in a single message.
pub const TIMES: u32 = 20;
/// Room for a long title and four more in the 2048 characters that the server allows.
const INFO: usize = 1400;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Card {
    pub name: String,
    pub color: String,
    /// Which photo it is. `photo.rs` gets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
}
/// The card of this person as the window has it, with the photo itself.
#[derive(Clone, Debug, Deserialize)]
pub struct Me {
    #[serde(flatten)]
    pub card: Card,
    #[serde(default)]
    pub picture: Option<String>,
}
impl Card {
    pub fn clean(self) -> Option<Self> {
        let name = clean(&self.name, 24);
        let color = self.color.to_ascii_lowercase();
        let valid = color.len() == 7
            && color.starts_with('#')
            && color[1..].bytes().all(|b| b.is_ascii_hexdigit());
        (!name.is_empty()).then(|| Self {
            name,
            color: if valid { color } else { "#9aa0b5".into() },
            photo: self.photo.filter(|id| super::photo::valid_id(id)),
        })
    }
    /// Someone whose card can't be read is still a person in the room.
    fn open(keys: &Keys, sealed: &str) -> Self {
        let card = keys.open::<Self>(Kind::Card, sealed);
        card.and_then(Self::clean).unwrap_or(Self {
            name: "?".into(),
            color: "#9aa0b5".into(),
            photo: None,
        })
    }
}
/// One line, without invisible characters that change how the rest is read.
pub fn clean(text: &str, max: usize) -> String {
    let text: String = text
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
        .collect();
    text.trim()
        .chars()
        .take(max)
        .collect::<String>()
        .trim_end()
        .into()
}

/// What the others need to find their own copy.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Episode {
    pub title: String,
    pub season: u32,
    pub episode: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anilist: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mal: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    /// Seconds. 0 if unknown.
    #[serde(default)]
    pub duration: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u32>,
}
impl Episode {
    fn open(keys: &Keys, info: &str) -> Self {
        keys.open::<Self>(Kind::Info, info)
            .and_then(Self::clean)
            .unwrap_or_else(|| Self {
                title: "?".into(),
                ..Default::default()
            })
    }
    pub fn clean(mut self) -> Option<Self> {
        self.title = clean(&self.title, 200);
        self.names = self.names.iter().map(|n| clean(n, 120)).collect();
        self.names.retain(|n| !n.is_empty());
        self.names.truncate(4);
        if !(0. ..=604_800.).contains(&self.duration) {
            self.duration = 0.;
        }
        // Titles in Japanese take three bytes per character.
        while serde_json::to_string(&self).map_or(0, |s| s.len()) > INFO
            && self.names.pop().is_some()
        {}
        (!self.title.is_empty()).then_some(self)
    }
}

/// The name of a reaction. The player knows which ones it can draw and leaves out the rest, which may be from a
/// later version.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(try_from = "String")]
pub struct React(String);
impl TryFrom<String> for React {
    type Error = &'static str;
    fn try_from(name: String) -> Result<Self, Self::Error> {
        let fits = (1..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase());
        fits.then_some(Self(name)).ok_or("not a reaction")
    }
}
/// A message of the chat or a reaction.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Body {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub react: Option<React>,
    /// How many times it was pressed. Version 1.0.0 doesn't know about it and shows one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub times: Option<u32>,
}
impl Body {
    pub fn clean(self) -> Option<Self> {
        let text = self.text.map(|t| clean(&t, 300)).filter(|t| !t.is_empty());
        let times = self
            .react
            .as_ref()
            .and(self.times)
            .map(|n| n.clamp(1, TIMES));
        (text.is_some() || self.react.is_some()).then_some(Self {
            text,
            times,
            ..self
        })
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Breaks {
    pub disconnect: bool,
    pub close: bool,
    pub resume: bool,
    pub seconds: u16,
}

#[derive(Clone, Deserialize)]
pub struct RawItem {
    id: u64,
    info: String,
    by: String,
    card: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub id: u64,
    pub episode: Episode,
    pub by: String,
    pub name: String,
}

/// Bit positions are queue indices in one particular revision. No library ids or paths leave the PC.
#[derive(Deserialize, Serialize)]
struct Available {
    revision: u64,
    mask: u32,
}

/// The server's `state`, with the texts still sealed.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Raw {
    pub queue: Option<Vec<RawItem>>,
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub availability: BTreeMap<String, String>,
    #[serde(default)]
    pub editors: String,
    pub breaks: Option<Breaks>,
    #[serde(default)]
    pub returning: Vec<String>,
    pub undo: Option<u64>,
    pub host: String,
    pub control: String,
    pub door: String,
    pub check: bool,
    pub media: Option<RawMedia>,
    pub phase: String,
    pub rate: f64,
    pub waiting_for: Vec<String>,
    pub last: Option<Action>,
    pub people: Vec<RawPerson>,
}
#[derive(Clone, Deserialize)]
pub struct RawMedia {
    pub n: u64,
    pub info: String,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Action {
    pub n: u64,
    pub kind: String,
    pub by: Option<String>,
    /// Milliseconds from the server. Seconds for the screens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<f64>,
    #[serde(default)]
    pub position: f64,
}
#[derive(Clone, Deserialize)]
pub struct RawPerson {
    pub id: String,
    pub card: String,
    pub here: bool,
    pub player: String,
    #[serde(rename = "match")]
    pub fits: Option<String>,
    pub prepared: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Person {
    pub id: String,
    #[serde(flatten)]
    pub card: Card,
    pub here: bool,
    pub player: String,
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub fits: Option<String>,
    pub prepared: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Knock {
    pub id: String,
    #[serde(flatten)]
    pub card: Card,
}
impl Knock {
    pub fn read(keys: &Keys, message: &Value) -> Option<Self> {
        Some(Self {
            id: message["id"].as_str()?.into(),
            card: Card::open(keys, message["card"].as_str().unwrap_or_default()),
        })
    }
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Showing {
    pub n: u64,
    #[serde(flatten)]
    pub episode: Episode,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Connecting,
    Knocking,
    In,
    Lost,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    /// An absent queue distinguishes older servers from rooms with an empty queue.
    pub queue: Option<Vec<Item>>,
    pub revision: u64,
    pub availability: BTreeMap<String, Vec<u64>>,
    pub editors: String,
    pub breaks: Option<Breaks>,
    pub returning: Vec<String>,
    pub undo: Option<u64>,
    pub status: Status,
    pub code: String,
    pub link: String,
    pub me: String,
    pub host: String,
    pub can: bool,
    pub door: String,
    pub control: String,
    pub check: bool,
    pub episode: Option<Showing>,
    pub phase: String,
    /// Seconds, at the moment of sending this.
    pub position: f64,
    pub rate: f64,
    pub waiting: Vec<String>,
    pub people: Vec<Person>,
    pub knocks: Vec<Knock>,
    pub last: Option<Action>,
    pub watching: Option<u64>,
}
impl View {
    pub fn new(code: String, link: String) -> Self {
        Self {
            queue: None,
            revision: 0,
            availability: BTreeMap::new(),
            editors: String::new(),
            breaks: None,
            returning: Vec::new(),
            undo: None,
            status: Status::Connecting,
            code,
            link,
            me: String::new(),
            host: String::new(),
            can: false,
            door: String::new(),
            control: String::new(),
            check: false,
            episode: None,
            phase: "idle".into(),
            position: 0.,
            rate: 1.,
            waiting: vec![],
            people: vec![],
            knocks: vec![],
            last: None,
            watching: None,
        }
    }
    pub fn available(&self, keys: &Keys, revision: u64, ids: &[u64]) -> Option<String> {
        let queue = self.queue.as_ref()?;
        if self.revision != revision || queue.is_empty() {
            return None;
        }
        let mask = queue
            .iter()
            .enumerate()
            .filter(|(_, item)| ids.contains(&item.id))
            .fold(0u32, |mask, (index, _)| mask | (1 << index));
        Some(keys.seal(Kind::Body, &serde_json::json!(Available { revision, mask })))
    }
    pub fn update(&mut self, keys: &Keys, raw: Raw) {
        self.breaks = raw.breaks;
        self.returning = raw.returning;
        self.undo = raw.undo;
        self.editors = raw.editors;
        self.revision = raw.revision;
        self.queue = raw.queue.map(|queue| {
            queue
                .into_iter()
                .take(u32::BITS as usize)
                .map(|item| Item {
                    id: item.id,
                    episode: Episode::open(keys, &item.info),
                    by: item.by,
                    name: Card::open(keys, &item.card).name,
                })
                .collect()
        });
        self.availability.clear();
        if let Some(queue) = &self.queue {
            for (id, body) in raw.availability {
                let Some(report) = keys.open::<Available>(Kind::Body, &body) else {
                    continue;
                };
                if report.revision == self.revision
                    && raw.people.iter().any(|p| p.here && p.id == id)
                {
                    let ids = queue
                        .iter()
                        .enumerate()
                        .filter_map(|(i, item)| (report.mask & (1 << i) != 0).then_some(item.id))
                        .collect();
                    self.availability.insert(id, ids);
                }
            }
        }
        self.can = raw.control != "host" || raw.host == self.me;
        self.host = raw.host;
        self.door = raw.door;
        self.control = raw.control;
        self.check = raw.check;
        self.phase = raw.phase;
        self.rate = raw.rate;
        self.waiting = raw.waiting_for;
        self.last = raw.last.map(|mut last| {
            last.from = last.from.map(|ms| ms / 1000.);
            last
        });
        self.episode = raw.media.map(|media| match &self.episode {
            Some(known) if known.n == media.n => known.clone(),
            _ => Showing {
                n: media.n,
                episode: Episode::open(keys, &media.info),
            },
        });
        self.people = raw
            .people
            .into_iter()
            .map(|p| Person {
                card: Card::open(keys, &p.card),
                id: p.id,
                here: p.here,
                player: p.player,
                fits: p.fits,
                prepared: p.prepared,
            })
            .collect();
        if self.host != self.me {
            self.knocks.clear();
        }
    }
    pub fn card(&self, id: &str) -> Option<&Card> {
        self.people.iter().find(|p| p.id == id).map(|p| &p.card)
    }
    /// Only one player of the room does what happens by itself: the host's or, without it, the first one.
    pub fn leads(&self) -> bool {
        let watching = |p: &&Person| p.here && p.player != "away";
        let host = self
            .people
            .iter()
            .filter(|p| p.id == self.host)
            .find(watching);
        host.or_else(|| self.people.iter().find(watching))
            .is_some_and(|p| p.id == self.me && self.can)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn queue_is_optional_and_only_opens_reports_for_the_current_order() {
        let keys = Keys::new("K7MXQ2PA");
        let mut view = View::new(String::new(), String::new());
        let card = keys.seal(Kind::Card, &json!({"name":"Ana","color":"#ffffff"}));
        let mut state = json!({
            "host":"a", "control":"everyone", "door":"link", "check":false,
            "phase":"idle", "rate":1, "waitingFor":[],
            "people":[{"id":"a","card":card,"here":true,"player":"away","prepared":false}]
        });
        let read = |state: &Value| Raw::deserialize(state).unwrap();
        view.update(&keys, read(&state));
        assert!(view.queue.is_none() && view.undo.is_none() && view.breaks.is_none());
        let info = keys.seal(
            Kind::Info,
            &json!({"title":"Cielo", "season":1,"episode":3}),
        );
        state["queue"] = Value::Array(
            (1..=32)
                .map(|id| json!({"id":id*2,"by":"a","info":info,"card":card}))
                .collect(),
        );
        state["revision"] = json!(42);
        view.update(&keys, read(&state));
        let item = &view.queue.as_ref().unwrap()[0];
        assert_eq!(item.name, "Ana");
        assert_eq!(item.episode.title, "Cielo");
        assert!(view.available(&keys, 41, &[2]).is_none());
        let body = view.available(&keys, 42, &[2, 64, 999]).unwrap();
        assert!(body.len() <= 512 && keys.open::<Available>(Kind::Info, &body).is_none());
        state["availability"] = json!({"a":body,"b":body});
        view.update(&keys, read(&state));
        assert_eq!(view.availability["a"], [2, 64]);
        assert!(!view.availability.contains_key("b"));
        state["revision"] = json!(43);
        view.update(&keys, read(&state));
        assert!(view.availability.is_empty());
    }

    #[test]
    fn reactions_count_within_reason() {
        let body = |text: &str| {
            serde_json::from_str::<Body>(text)
                .unwrap()
                .clean()
                .map(|b| json!(b))
        };
        let fire = r#"{"react":"fire"}"#;
        assert_eq!(body(fire), Some(json!({"react": "fire"})));
        for (sent, read) in [(0, 1), (7, 7), (9999, TIMES)] {
            assert_eq!(
                body(&format!(r#"{{"react":"fire","times":{sent}}}"#)),
                Some(json!({"react": "fire", "times": read}))
            );
        }
        // Only reactions are counted, and what later versions add is no obstacle.
        assert_eq!(
            body(r#"{"text":"hi","times":3,"later":true}"#),
            Some(json!({"text": "hi"}))
        );
    }

    #[test]
    fn texts_from_others_arrive_clean() {
        assert_eq!(clean("  Ana\n\u{202e}\u{7}  B ", 24), "Ana   B");
        assert_eq!(clean("ありがとう", 3), "ありが");
        let card = |name: &str, color: &str| {
            Card {
                name: name.into(),
                color: color.into(),
                photo: None,
            }
            .clean()
        };
        assert_eq!(card(" \n", "#ffffff"), None);
        assert_eq!(card("Ana", "red;}").unwrap().color, "#9aa0b5");
        assert_eq!(card("Ana", "#FF79A6").unwrap().color, "#ff79a6");
        let empty = Body {
            text: Some(" \u{200b}".into()),
            react: None,
            times: None,
        };
        assert_eq!(empty.clean(), None);
    }

    #[test]
    fn the_longest_texts_fit_in_what_the_server_accepts() {
        let keys = Keys::new("K7MXQ2PA");
        let long = "葬\"".repeat(400);
        let episode = Episode {
            title: long.clone(),
            names: vec![long.clone(); 9],
            duration: f64::INFINITY,
            season: 1,
            episode: 28,
            ..Default::default()
        }
        .clean()
        .unwrap();
        assert_eq!((episode.duration, episode.title.chars().count()), (0., 200));
        assert!(keys.seal(Kind::Info, &json!(episode)).len() <= 2048);
        let body = Body {
            text: Some("🍬".repeat(400)),
            react: Some(React("mindblown".into())),
            times: Some(u32::MAX),
        };
        assert!(keys.seal(Kind::Body, &json!(body.clean())).len() <= 2048);
        let card = Card {
            name: "🍬".repeat(30),
            color: "#ff79a6".into(),
            photo: None,
        };
        assert!(keys.seal(Kind::Card, &json!(card.clean())).len() <= 512);
    }

    #[test]
    fn one_player_leads_and_it_is_the_hosts_if_it_can() {
        let person = |id: &str, player: &str| Person {
            id: id.into(),
            card: Card {
                name: id.into(),
                color: "#ffffff".into(),
                photo: None,
            },
            here: true,
            player: player.into(),
            fits: None,
            prepared: false,
        };
        let mut view = View::new(String::new(), String::new());
        (view.host, view.can) = ("b".into(), true);
        view.people = vec![person("a", "ready"), person("b", "ready")];
        let leads = |view: &mut View, me: &str| {
            view.me = me.into();
            view.leads()
        };
        assert!(leads(&mut view, "b") && !leads(&mut view, "a"));
        view.people[1].player = "away".into();
        assert!(leads(&mut view, "a") && !leads(&mut view, "b"));
        view.can = false;
        assert!(!leads(&mut view, "a"));
    }
}

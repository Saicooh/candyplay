mod ipc;
mod layout;
mod thumbs;

use super::{store::Episode, Options, Report};
use crate::{artwork, room::Party, texts::t};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};
use tokio::sync::watch;

const APPLICATION_ID: &str = "1586995545975685284";
pub use ipc::connect as connect_discord;

pub async fn check_discord() -> crate::catalog::Result<bool> {
    let mut pipe = ipc::open().ok_or_else(|| t("discord.offline"))?;
    ipc::handshake(&mut pipe)
        .await
        .map_err(|_| t("discord.failed"))?;
    ipc::check_invites(&mut pipe)
        .await
        .map_err(|_| t("discord.failed"))
}

/// The room, while nobody here has a player open. It waits a little, because one may be about to open.
pub fn show_lobby(client: &watch::Sender<Value>, party: &Party) -> watch::Sender<Value> {
    ipc::publish(client, lobby(party), Duration::from_secs(2))
}
pub fn lobby(party: &Party) -> Value {
    let mut card = layout::lobby();
    layout::invite(&mut card, party);
    card
}

pub(super) struct Presence<'a> {
    episode: &'a Episode,
    hide_when_paused: bool,
    prefer_mal: bool,
    show_title: bool,
    version: Option<i64>,
    card: Value,
    timeline: Option<Timeline>,
    party: Option<Party>,
    thumbs: Option<thumbs::Thumbs>,
    titles: Vec<String>,
    image: Option<String>,
    client: watch::Sender<Value>,
    sender: Option<watch::Sender<Value>>,
}

impl<'a> Presence<'a> {
    pub fn new(e: &'a Episode, opts: &Options, client: watch::Sender<Value>) -> Option<Self> {
        if !opts.discord || opts.private || e.unsure || artwork::safe_query(&e.title).is_err() {
            return None;
        }
        Some(Self {
            episode: e,
            hide_when_paused: opts.discord_hide_paused,
            prefer_mal: opts.rest.get("discordCatalog").and_then(Value::as_str) == Some("mal"),
            show_title: e.watched
                || e.position > 0.
                || opts.rest.get("spoilers") == Some(&Value::Bool(false)),
            version: None,
            card: Value::Null,
            timeline: None,
            party: None,
            thumbs: None,
            titles: Vec::new(),
            image: None,
            client,
            sender: None,
        })
    }

    pub fn thumbnails(mut self, opts: &Options, frames: PathBuf) -> Self {
        self.thumbs = opts
            .discord_thumbs
            .then(|| thumbs::Thumbs::new(frames, opts.discord_upload));
        self
    }

    pub fn update(&mut self, db: &Connection, r: &Report, party: Option<Party>) {
        if !r.live
            || r.ended
            || r.open.is_some()
            || r.hide_discord
            || (self.hide_when_paused && r.paused)
        {
            self.sender = None;
            self.timeline = None;
            if let Some(thumbs) = &mut self.thumbs {
                thumbs.stop();
            }
            return;
        }
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        let next = Timeline::new(r, now.as_millis() as i64);
        // Artwork can arrive during playback. SQLite's data_version tracks other connections' writes.
        let version = db
            .pragma_query_value(None, "data_version", |row| row.get(0))
            .ok();
        let mut changed = self.party != party;
        self.party = party;
        if self.version != version || self.card.is_null() {
            let e = self.episode;
            let data: Option<String> = db
                .query_row(
                    "SELECT data FROM artwork WHERE title=? AND season=?",
                    params![e.title, e.season],
                    |row| row.get(0),
                )
                .ok();
            let art = data
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(Value::Null);
            // Until AniList or TMDB identify the video, its title is only the name of a file.
            self.titles.clear();
            let card = if art.is_object() {
                self.titles = layout::titles(e, &art);
                layout::card(e, self.show_title, &art, self.prefer_mal)
            } else {
                layout::unmatched()
            };
            changed |= self.card != card;
            self.card = card;
            self.version = version;
        }
        // With spoilers hidden, wait until playback goes past the frame.
        let seen = self.show_title || (r.dur > 0. && r.pos >= r.dur * thumbs::POINT);
        let image = match &mut self.thumbs {
            Some(thumbs) if seen && !self.titles.is_empty() => {
                thumbs.image(self.episode, &self.titles, r.dur)
            }
            _ => None,
        };
        changed |= self.image != image;
        self.image = image;
        if !changed
            && self
                .timeline
                .as_ref()
                .is_some_and(|last| last.matches(&next))
        {
            return;
        }
        let mut activity = next.activity(self.card.clone());
        if let Some(image) = &self.image {
            layout::thumbnail(&mut activity, image);
        }
        if let Some(party) = &self.party {
            layout::room(&mut activity);
            layout::invite(&mut activity, party);
        }
        self.timeline = Some(next);
        if let Some(sender) = &self.sender {
            sender.send_replace(activity);
        } else {
            self.sender = Some(ipc::publish(&self.client, activity, Duration::ZERO));
        }
    }
}

struct Timeline {
    now: i64,
    playing: Option<Playing>,
}

struct Playing {
    start: i64,
    length: Option<i64>,
    speed: f64,
}

impl Timeline {
    fn new(r: &Report, now: i64) -> Self {
        let playing = (!r.paused && !r.buffering).then(|| {
            let speed = super::playback_speed(r.speed);
            let millis = |s: f64| (s * 1000. / speed).round() as i64;
            Playing {
                start: now - millis(r.pos.max(0.)),
                length: (r.dur > 0. && r.dur < 86_400.).then(|| millis(r.dur)),
                speed,
            }
        });
        Self { now, playing }
    }

    // Allow for the delay between mpv status reports when detecting seeks.
    fn matches(&self, other: &Self) -> bool {
        match (&self.playing, &other.playing) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.speed == b.speed && a.length == b.length && a.start.abs_diff(b.start) <= 2000
            }
            _ => false,
        }
    }

    fn activity(&self, mut card: Value) -> Value {
        card["created_at"] = json!(self.now);
        layout::indicator(&mut card, self.playing.is_none());
        if let Some(p) = &self.playing {
            card["timestamps"] = json!({"start": p.start});
            if let Some(ms) = p.length {
                card["timestamps"]["end"] = json!(p.start + ms);
            }
        }
        card
    }
}

#[cfg(test)]
pub(super) use ipc::invitation;
#[cfg(test)]
mod tests;

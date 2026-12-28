//! La actividad pertenece al vídeo abierto. Al salir de watch, incluso por error,
//! se cierra el canal y el cliente retira la actividad.
mod ipc;
mod layout;

use super::{store::Episode, Options, Report};
use crate::{artwork, texts::t};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::time::SystemTime;
use tokio::sync::watch;

const APPLICATION_ID: &str = "1586995545975685284";

pub async fn check_discord() -> crate::catalog::Result<()> {
    let mut pipe = ipc::open().ok_or_else(|| t("discord.offline"))?;
    ipc::handshake(&mut pipe)
        .await
        .map_err(|_| t("discord.failed"))
}

pub(super) struct Presence<'a> {
    episode: &'a Episode,
    hide_when_paused: bool,
    show_title: bool,
    version: Option<i64>,
    card: Value,
    timeline: Option<Timeline>,
    sender: Option<watch::Sender<Value>>,
}

impl<'a> Presence<'a> {
    pub fn new(e: &'a Episode, opts: &Options) -> Option<Self> {
        if !opts.discord || opts.private || e.unsure || artwork::safe_query(&e.title).is_err() {
            return None;
        }
        Some(Self {
            episode: e,
            hide_when_paused: opts.discord_hide_paused,
            show_title: e.watched
                || e.position > 0.
                || opts.rest.get("spoilers") == Some(&Value::Bool(false)),
            version: None,
            card: Value::Null,
            timeline: None,
            sender: None,
        })
    }

    pub fn update(&mut self, db: &Connection, r: &Report) {
        if !r.live
            || r.ended
            || r.open.is_some()
            || r.hide_discord
            || (self.hide_when_paused && r.paused)
        {
            self.sender = None;
            self.timeline = None;
            return;
        }
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        let next = Timeline::new(r, now.as_millis() as i64);
        // La búsqueda de portadas puede terminar cuando el vídeo ya está en marcha.
        // data_version solo cambia cuando escribe otra conexión.
        let version = db
            .pragma_query_value(None, "data_version", |row| row.get(0))
            .ok();
        let mut changed = false;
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
            let card = layout::card(e, self.show_title, &art);
            changed = self.card != card;
            self.card = card;
            self.version = version;
        }
        if !changed
            && self
                .timeline
                .as_ref()
                .is_some_and(|last| last.matches(&next))
        {
            return;
        }
        let activity = next.activity(self.card.clone());
        self.timeline = Some(next);
        if let Some(sender) = &self.sender {
            sender.send_replace(activity);
        } else {
            self.sender = Some(ipc::publish(activity));
        }
    }
}

struct Timeline {
    now: i64,
    resolution: Option<(u64, u64)>,
    playing: Option<Playing>,
}

struct Playing {
    start: i64,
    length: Option<i64>,
    speed: f64,
}

impl Timeline {
    fn new(r: &Report, now: i64) -> Self {
        let resolution = r.info["width"]
            .as_u64()
            .zip(r.info["height"].as_u64())
            .filter(|&(w, h)| w > 0 && h > 0);
        let playing = (!r.paused && !r.buffering).then(|| {
            // A 2×, diez minutos de vídeo ocupan cinco en la barra de Discord.
            let speed = r.speed.clamp(0.25, 4.);
            let millis = |s: f64| (s * 1000. / speed).round() as i64;
            Playing {
                start: now - millis(r.pos.max(0.)),
                length: (r.dur > 0. && r.dur < 86_400.).then(|| millis(r.dur)),
                speed,
            }
        });
        Self {
            now,
            resolution,
            playing,
        }
    }

    // El informe de mpv se graba cada segundo. Ignora ese margen al detectar saltos.
    fn matches(&self, other: &Self) -> bool {
        if self.resolution != other.resolution {
            return false;
        }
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
        layout::indicator(&mut card, self.playing.is_none(), self.resolution);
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
mod tests;

//! Live events are immediate. SQLite updates are coalesced and elapsed time
//! is counted once, including a final flush after an interrupted playback.
use super::{store::Episode, Options, Report};
use crate::catalog::{record_progress, Result};
use rusqlite::Connection;
use std::time::{Duration, Instant};
use tauri::{Emitter, WebviewWindow};

/// Returns true while a first viewing is past the point where lists count the episode.
pub(super) fn save_progress(
    db: &Connection,
    id: i64,
    r: &Report,
    private: bool,
    previous: f64,
    percent: u8,
    joined: Option<Joined>,
) -> Result<bool> {
    if private || (r.pos <= 0. && !r.ended) {
        return Ok(false);
    }
    let elapsed = (r.elapsed - previous).max(0.);
    let seen = joined.is_none_or(|j| j.has_seen(r, percent));
    let ended = r.ended && seen;
    // A point that they were taken to isn't where they had got to, and next time it would count as watched.
    let pos = match joined {
        Some(joined) if !seen => r.pos.min(joined.reached(r)),
        _ => r.pos,
    };
    let first = record_progress(db, id, pos.max(0.), r.dur, ended, elapsed)?;
    let passed = r.ended || (r.dur > 0. && r.pos * 100. >= r.dur * f64::from(percent));
    Ok(first && seen && passed)
}
/// In a room, others can take the player to the end of an episode that this person hasn't watched.
#[derive(Clone, Copy)]
pub(super) struct Joined {
    /// Where this person had got to on their own.
    pub(super) from: f64,
}
impl Joined {
    fn reached(self, r: &Report) -> f64 {
        self.from + r.played
    }
    /// Half of the way is enough, because skipping the opening or a recap is still watching it.
    fn has_seen(self, r: &Report, percent: u8) -> bool {
        let goal = r.dur * f64::from(percent) / 100.;
        self.reached(r) >= goal / 2.
    }
}

pub(super) struct Progress {
    id: i64,
    private: bool,
    identified: bool,
    joined: Option<Joined>,
    last: Option<Instant>,
    position: f64,
    duration: f64,
    elapsed: f64,
    percent: u8,
    counted: bool,
    paused: bool,
    ended: bool,
}
impl Progress {
    pub(super) fn new(id: i64, episode: &Episode, opts: &Options, joined: bool) -> Self {
        Self {
            id,
            private: opts.private,
            identified: !episode.unsure,
            joined: joined.then_some(Joined {
                from: episode.position,
            }),
            last: None,
            position: 0.,
            duration: 0.,
            elapsed: 0.,
            percent: crate::tracking::threshold(opts.sync_percent),
            counted: false,
            paused: false,
            ended: false,
        }
    }

    pub(super) fn observe(
        &mut self,
        db: &Connection,
        window: &WebviewWindow,
        r: &Report,
        exiting: bool,
    ) -> Result<()> {
        if self.private {
            return Ok(());
        }
        if let Some(last) = self.last {
            let unchanged =
                self.position == r.pos && self.duration == r.dur && self.elapsed == r.elapsed;
            let recent = !exiting && last.elapsed() < Duration::from_secs(2);
            if self.paused == r.paused && self.ended == r.ended && (unchanged || recent) {
                return Ok(());
            }
        }
        let counts = save_progress(
            db,
            self.id,
            r,
            self.private,
            self.elapsed,
            self.percent,
            self.joined,
        )?;
        if counts && !self.counted && self.identified {
            for provider in crate::tracking::PROVIDERS {
                match provider.record(db, self.id, self.percent) {
                    Ok(true) => {
                        let _ = window.emit("tracking-pending", provider);
                    }
                    Err(error) => {
                        let _ = window.emit("tracking-error", (provider, error));
                    }
                    Ok(false) => (),
                }
            }
        }
        self.counted = counts;
        self.position = r.pos;
        self.duration = r.dur;
        self.elapsed = r.elapsed;
        self.paused = r.paused;
        self.ended = r.ended;
        self.last = Some(Instant::now());
        Ok(())
    }
}

//! Keeps one player where the room says. There are no sockets, pipes or clocks here: every call receives
//! the time, in milliseconds of a clock that never jumps, and leaves in `out` what has to be done.
//!
//! mpv doesn't say who paused it. Whatever differs from the last order given here was done by the person.
use serde::Deserialize;
use serde_json::{json, Value};

/// Closer than this, a difference is left alone.
const NEAR: f64 = 40.;
/// A correction goes on until it is this close, so that it doesn't start again straight away.
const DONE: f64 = 10.;
/// Beyond this, a jump is better than playing faster for a long time.
const FAR: f64 = 600.;
/// The same right after opening the episode or jumping, when another jump isn't noticed.
const FAR_AT_FIRST: f64 = 250.;
/// How much faster or slower a correction can play.
const PUSH: f64 = 0.05;
/// Someone who drags the bar sends many jumps, and only the last one counts.
const DRAG: f64 = 250.;
/// How long the person's action stays while the room answers.
const ANSWER: f64 = 1500.;
/// The position isn't steady right after starting or jumping.
const SETTLE: f64 = 400.;
/// mpv starts a jump well before this, unless it is stuck.
const START: f64 = 1000.;
/// Two orders in a row can become a single jump, and then the first one never starts.
const JOINED: f64 = 100.;
/// By now, a jump that hasn't started won't.
const LOST: f64 = 10_000.;
/// A jump that ends further than this from its goal wasn't ours, or didn't happen.
const MISSED: f64 = 500.;
/// The next jump may well be faster than one that took longer than this.
const SLOW: f64 = 500.;
/// A picture that hasn't moved for this long is stuck, whatever the reason.
const STUCK: f64 = 1500.;
/// With a player open, nothing here takes this long unless the computer was asleep. `link.rs` then connects again.
const ASLEEP: f64 = 50_000.;
const CLOCKS: usize = 5;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Media {
    pub n: u64,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    Paused,
    Waiting,
    Playing,
}
/// What the player needs from the room's `state`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct State {
    pub media: Option<Media>,
    pub phase: Phase,
    pub position: f64,
    pub at: f64,
    pub rate: f64,
    pub hold: u64,
}
impl State {
    /// Within what the protocol allows.
    pub fn makes_sense(&self) -> bool {
        (0.5..=2.).contains(&self.rate) && (0. ..=604_800_000.).contains(&self.position)
    }
}

#[derive(Debug, PartialEq)]
pub enum Out {
    Pause(bool),
    /// Milliseconds.
    Seek(f64),
    Speed(f64),
    Room(Value),
}
/// What mpv says.
#[derive(Clone, Copy, Debug)]
pub enum Player {
    /// Whether it has a file open.
    Open(bool),
    Duration(f64),
    /// And when it was asked: mpv answers in order, so only what was asked after the last order counts.
    Paused(bool, f64),
    Speed(f64, f64),
    Seeking,
    Restarted,
    Starved(bool),
    /// Nothing is left to play, because it is the end or because the file can't be read any more.
    Ended(bool),
    /// Where it was at a given time.
    At(f64, f64),
}

#[derive(Default)]
pub struct Follower {
    pub out: Vec<Out>,
    state: Option<State>,
    /// Round trip, and how far ahead the server's clock is.
    clocks: Vec<(f64, f64)>,
    /// Milliseconds added to room positions on this copy only. Cleared on detach.
    shift: f64,
    adjusted: bool,
    /// The episode that the player was opened for. None without a player.
    opened: Option<u64>,
    loaded: bool,
    duration: f64,
    paused: Order<bool>,
    speed: Order<f64>,
    /// The room's speed that the player already has.
    rate: f64,
    /// When the player started the jump that is still going on.
    seeking: Option<f64>,
    /// Jumps ordered here that mpv hasn't started: when, and to where.
    ordered: Vec<(f64, f64)>,
    /// The ones that should have started already. A player that was frozen does them when it wakes up.
    late: Vec<(f64, f64)>,
    /// One of them is the last, so it isn't known where the player is.
    doubt: bool,
    /// How many more times to look for the place of this stop.
    tries: u8,
    seek_cost: f64,
    /// The stop whose position has already been looked for.
    sought: Option<u64>,
    reported: Option<(u64, &'static str)>,
    starved: bool,
    ended: bool,
    position: Option<(f64, f64)>,
    /// When it last advanced by playing. A jump isn't advancing.
    moved_at: f64,
    jumped: bool,
    /// The last reading hasn't been compared with the room yet.
    fresh: bool,
    steady_at: f64,
    /// How many more jumps it can take to land in the right place.
    landing: u8,
    correcting: bool,
    /// Someone took the room to another point without stopping it.
    leap: bool,
    recent: Vec<f64>,
    dragged: Option<f64>,
    answer_by: f64,
    /// Nobody would hear what this person does, or say what the others do.
    cut: bool,
    /// During the cut they paused, played or jumped, so the player is left as they want it.
    own: bool,
    driven: Option<f64>,
}
/// The last value given to mpv, and when.
#[derive(Default)]
struct Order<T> {
    value: Option<T>,
    at: f64,
}

impl<T: Copy> Order<T> {
    /// Whether what mpv answers comes from here, and not from the person.
    fn explains(&self, asked: f64, same: impl Fn(T) -> bool) -> bool {
        asked < self.at || self.value.is_none_or(same)
    }
}

impl Follower {
    pub fn clock(&mut self, sent: f64, server: f64, now: f64) -> f64 {
        let trip = now - sent;
        self.clocks.push((trip, server - (sent + now) / 2.));
        if self.clocks.len() > CLOCKS {
            self.clocks.remove(0);
        }
        trip
    }
    /// A new connection may be to a server whose clock has moved, and it doesn't remember the last status.
    pub fn connected(&mut self) {
        self.clocks.clear();
        self.reported = None;
        self.cut = false;
        if std::mem::take(&mut self.own) {
            // Back to the others, wherever they are and at their speed.
            self.sought = None;
            self.rate = 0.;
            self.recent.clear();
        }
    }
    /// Until the next `connected`, the player goes on as if nothing else happened in the room.
    pub fn lost(&mut self) {
        self.cut = true;
        self.answer_by = 0.;
    }
    pub fn wait_offline(&mut self, now: f64) {
        if self.follows() {
            self.own = true;
            self.pause(true, now);
        }
    }
    pub fn video_offset(&self) -> f64 {
        self.shift / 1000.
    }
    pub fn adjust(&mut self, seconds: f64, now: f64) {
        if !seconds.is_finite() || self.opened.is_none() || self.opened != self.n() {
            return;
        }
        let shift = (seconds.clamp(-600., 600.) * 1000.).round();
        if shift != self.shift {
            self.shift = shift;
            self.adjusted = true;
            self.sought = None;
            self.dragged = None;
            self.recent.clear();
            self.drive(now);
        }
    }
    /// The rest of the room always sees the original timeline.
    fn room_position(&self, local: f64) -> f64 {
        (local - self.shift).round().clamp(0., 604_800_000.)
    }
    /// A player opens for the room's episode `n`. Whatever the previous one said no longer counts.
    pub fn attach(&mut self, n: u64) {
        self.detach();
        self.opened = Some(n);
    }
    pub fn detach(&mut self) {
        *self = Self {
            state: self.state,
            clocks: std::mem::take(&mut self.clocks),
            cut: self.cut,
            ..Self::default()
        };
    }
    pub fn opened(&self) -> Option<u64> {
        self.opened
    }
    pub fn state(&self) -> Option<&State> {
        self.state.as_ref()
    }
    pub fn n(&self) -> Option<u64> {
        self.state?.media.map(|m| m.n)
    }
    pub fn room(&mut self, state: State, now: f64) {
        if self.state != Some(state) {
            self.answer_by = 0.;
            self.recent.clear();
        }
        let on = |s: &Self| s.state.is_some_and(|s| s.phase == Phase::Playing);
        let before = self.place(now).filter(|_| on(self));
        self.state = Some(state);
        let after = self.place(now).filter(|_| on(self));
        // Any other change goes on from where the room was.
        self.leap = match (before, after) {
            (Some((_, a)), Some((_, b))) => self.leap || (a - b).abs() > FAR_AT_FIRST,
            _ => false,
        };
        self.drive(now);
    }
    /// Something else that goes with the status has changed.
    pub fn report_again(&mut self) {
        self.reported = None;
    }
    /// The room didn't accept what the person did here, so the player goes back.
    pub fn refused(&mut self, now: f64) {
        self.answer_by = 0.;
        self.dragged = None;
        self.sought = None;
        self.drive(now);
    }
    fn offset(&self) -> Option<f64> {
        let best = self.clocks.iter().min_by(|a, b| a.0.total_cmp(&b.0));
        best.map(|c| c.1)
    }
    /// How long until the room starts to play, and where it is.
    pub fn place(&self, now: f64) -> Option<(f64, f64)> {
        let s = self.state?;
        let ahead = now + self.offset().unwrap_or(s.at - now) - s.at;
        Some(match s.phase {
            Phase::Playing => ((-ahead).max(0.), s.position + ahead.max(0.) * s.rate),
            _ => (0., s.position),
        })
    }

    pub fn player(&mut self, event: Player, now: f64) {
        match event {
            Player::Open(true) => self.load(),
            Player::Open(false) => {
                self.loaded = false;
                self.position = None;
                self.dragged = None;
            }
            // Some files only get their real length while they play.
            Player::Duration(duration) => {
                self.duration = duration;
                self.load();
            }
            Player::Paused(on, asked) => {
                if !self.paused.explains(asked, |v| v == on) && self.follows() {
                    self.toggled(on, now);
                }
            }
            Player::Speed(v, asked) => {
                let ours = self.speed.explains(asked, |s| (s - v).abs() < 1e-4);
                if !ours && self.follows() {
                    self.speed = Order {
                        value: Some(v),
                        at: now,
                    };
                    self.own = self.cut;
                    self.answer_by = now + ANSWER;
                    self.say(json!({"type": "rate", "rate": v.clamp(0.5, 2.)}));
                }
            }
            Player::Seeking => {
                self.seeking = Some(now);
                self.position = None;
                if !self.ordered.is_empty() {
                    self.ordered.remove(0);
                } else if self.follows() {
                    self.dragged = Some(now);
                }
            }
            Player::Restarted => {
                if let Some(start) = self.seeking.take() {
                    self.seek_cost = (now - start).min(SLOW);
                }
                self.overdue(now, JOINED);
                self.steady_at = now + SETTLE;
                // A stuck player keeps falling behind and jumping, and that must not hide it.
                self.moved_at = self.moved_at.max(now - STUCK / 2.);
                self.jumped = true;
                self.recent.clear();
                if self.dragged.is_some() {
                    self.dragged = Some(now);
                }
            }
            Player::Starved(on) => self.starved = on,
            Player::Ended(on) => self.ended = on,
            Player::At(position, at) => {
                if self.seeking.is_none() {
                    let moved = self.position.is_none_or(|(p, _)| (p - position).abs() > 1.);
                    if moved && !std::mem::take(&mut self.jumped) {
                        self.moved_at = at;
                    }
                    self.position = Some((position, at));
                    self.fresh = true;
                }
            }
        }
        self.drive(now);
    }
    fn load(&mut self) {
        if !self.loaded && self.opened.is_some() {
            self.loaded = true;
            self.ended = false;
            self.sought = None;
            self.seeking = None;
            self.ordered.clear();
            self.late.clear();
            self.landing = 2;
        }
    }
    /// Until this player has the room's episode open, the person does as they like.
    fn follows(&self) -> bool {
        self.loaded && self.opened == self.n()
    }
    fn toggled(&mut self, on: bool, now: f64) {
        if self.cut {
            self.own = true;
            self.paused = Order {
                value: Some(on),
                at: now,
            };
        } else if on {
            self.paused = Order {
                value: Some(true),
                at: now,
            };
            self.answer_by = now + ANSWER;
            // While mpv is landing after a seek it may not have a timestamp.
            // Omit the optional field so the server pauses at the room's clock.
            let mut message = json!({"type": "pause"});
            if let Some(position) = self.here(now) {
                message["position"] = json!(self.room_position(position));
            }
            self.say(message);
        } else {
            // The player can still be on frame zero while the room is already playing.
            // Pressing the same key as everybody else should pause the room at its own clock.
            let waiting = self.state.is_some_and(|s| {
                s.phase == Phase::Waiting
                    || (s.phase == Phase::Playing
                        && self.place(now).is_some_and(|(_, at)| at + self.shift < 0.))
            });
            self.say(json!({"type": if waiting { "pause" } else { "play" }}));
            self.paused.value = Some(false);
            self.pause(true, now);
        }
    }
    fn say(&mut self, mut message: Value) {
        if self.cut {
            return;
        }
        message["media"] = json!(self.n());
        self.out.push(Out::Room(message));
    }
    fn report(&mut self, player: &'static str, hold: u64) {
        if self.reported == Some((hold, player)) {
            return;
        }
        self.reported = Some((hold, player));
        let message = json!({"type": "status", "hold": hold, "player": player});
        self.out.push(Out::Room(message));
    }
    fn pause(&mut self, on: bool, now: f64) {
        if self.paused.value != Some(on) {
            self.paused = Order {
                value: Some(on),
                at: now,
            };
            self.out.push(Out::Pause(on));
        }
    }
    fn set_speed(&mut self, speed: f64, now: f64) {
        if self.speed.value.is_none_or(|v| (v - speed).abs() > 1e-4) {
            self.speed = Order {
                value: Some(speed),
                at: now,
            };
            self.out.push(Out::Speed(speed));
        }
    }
    fn seek(&mut self, position: f64, now: f64) {
        self.ordered.push((now, position));
        self.position = None;
        self.recent.clear();
        self.out.push(Out::Seek(position));
    }
    fn overdue(&mut self, now: f64, limit: f64) -> bool {
        let before = self.ordered.len();
        let late = &mut self.late;
        self.ordered.retain(|order| {
            let waits = now - order.0 <= limit;
            if !waits {
                late.push(*order);
            }
            waits
        });
        self.ordered.len() < before
    }
    /// Where the player is now, going by the last time it said so.
    fn here(&self, now: f64) -> Option<f64> {
        let (position, at) = self.position?;
        let until = if self.paused.value == Some(false) {
            now
        } else {
            self.paused.at
        };
        Some(position + (until - at).max(0.) * self.speed.value.unwrap_or(1.))
    }

    /// When something has to be done exactly on time.
    pub fn wake(&self) -> Option<f64> {
        let s = self.state.filter(|s| s.phase == Phase::Playing)?;
        // A shorter introduction can leave this copy waiting on frame zero.
        Some(s.at - self.offset()? + (-(s.position + self.shift)).max(0.) / s.rate)
    }

    pub fn drive(&mut self, now: f64) {
        if self.overdue(now, START) {
            self.doubt = true;
        }
        self.late.retain(|(at, _)| now - at < LOST);
        // Without a player there can be a minute between one time and the next.
        let before = self.driven.take();
        if self.opened.is_some() {
            self.driven = Some(now);
            if before.is_some_and(|before| now - before > ASLEEP) {
                // What was going on in the room no longer says where it is.
                (self.cut, self.own) = (true, true);
            }
        }
        let Some(s) = self.state else { return };
        if s.media.is_none() || self.opened.is_none() {
            return;
        }
        if !self.follows() {
            return self.report("loading", s.hold);
        }
        if let Some(at) = self.dragged {
            if self.seeking.is_none() && now - at >= DRAG {
                if let Some(position) = self.here(now) {
                    self.dragged = None;
                    // One of ours that mpv was slow to start.
                    let near = |goal: f64| (goal - position).abs() < 2. * DRAG;
                    let late = self.late.iter().position(|(_, goal)| near(*goal));
                    let ours = late.map(|i| self.late.remove(i)).is_some()
                        || self
                            .place(now)
                            .is_some_and(|(_, goal)| near(self.within(goal + self.shift)));
                    if !ours {
                        self.own = self.cut;
                        self.answer_by = now + ANSWER;
                        self.say(json!({"type": "seek", "position": self.room_position(position), "go": true}));
                    }
                }
            }
            return;
        }
        if now < self.answer_by || self.own {
            return;
        }
        let Some(offset) = self.offset() else { return };
        let ahead = now + offset - s.at;
        let goal = s.position + self.shift + ahead * s.rate;
        if s.phase != Phase::Playing || ahead < 0. || goal < 0. {
            if self.leap {
                self.leap = false;
                self.sought = None;
            }
            self.stay(&s, now);
        } else {
            self.play(&s, goal, now);
        }
    }

    fn stay(&mut self, s: &State, now: f64) {
        self.pause(true, now);
        self.set_speed(s.rate, now);
        self.correcting = false;
        let goal = self.within(s.position + self.shift);
        self.adjusted = false;
        if self.sought != Some(s.hold) {
            self.sought = Some(s.hold);
            self.doubt = false;
            self.tries = 3;
            self.seek(goal, now);
        }
        if self.moving() {
            return;
        }
        match self.position {
            // mpv ignores a jump to where it already is, but it could also have lost it.
            None if self.doubt => return,
            // Something got in the way: another jump at the same time, or a player that woke up late.
            Some((position, _)) if (position - goal).abs() > MISSED && self.tries > 0 => {
                self.tries -= 1;
                self.doubt = false;
                return self.seek(goal, now);
            }
            _ => self.doubt = false,
        }
        self.report(if self.starved { "loading" } else { "ready" }, s.hold);
    }

    fn play(&mut self, s: &State, goal: f64, now: f64) {
        self.sought = Some(s.hold);
        self.doubt = false;
        let adjusted = std::mem::take(&mut self.adjusted);
        if std::mem::take(&mut self.leap) || adjusted {
            // Whoever made the jump is already there.
            let there = self
                .here(now)
                .is_some_and(|p| (p - goal).abs() <= FAR_AT_FIRST);
            if adjusted || !there {
                self.landing = 1;
                // A local offset can move the clock a long way, without a stall for the room.
                if adjusted {
                    self.moved_at = now;
                }
                self.correcting = false;
                self.set_speed(s.rate, now);
                self.pause(false, now);
                return self.seek(self.within(goal + self.seek_cost * s.rate), now);
            }
        }
        if self.duration > 0. && goal >= self.duration {
            // The end of this copy: the last frame stays, and the others don't have to wait.
            return self.report("ready", s.hold);
        }
        if self.paused.value != Some(false) {
            self.steady_at = now + SETTLE;
            self.moved_at = now;
            self.recent.clear();
        }
        self.pause(false, now);
        if self.rate != s.rate {
            // At once. Measuring first would leave this player behind by a fifth of a second.
            self.rate = s.rate;
            self.correcting = false;
            self.set_speed(s.rate, now);
        }
        if self.ended {
            // A file can end a little before it says. Much earlier, it has been cut off.
            let cut = self
                .position
                .is_some_and(|(p, _)| p < self.duration - 5000_f64.max(self.duration * 0.02));
            return self.report(if cut { "loading" } else { "ready" }, s.hold);
        }
        let moving = self.moving();
        let stuck = !moving && now - self.moved_at > STUCK;
        if self.starved || stuck {
            return self.report("loading", s.hold);
        }
        self.report("ready", s.hold);
        if moving || now < self.steady_at {
            return;
        }
        let Some((position, at)) = self.position else {
            return;
        };
        if !std::mem::take(&mut self.fresh) {
            return;
        }
        self.recent.push(position - (goal - (now - at) * s.rate));
        if self.recent.len() < 3 {
            return;
        }
        let mut sorted = self.recent.clone();
        self.recent.remove(0);
        sorted.sort_by(f64::total_cmp);
        let off = sorted[sorted.len() / 2];
        let landing = std::mem::take(&mut self.landing);
        if off.abs() > if landing > 0 { FAR_AT_FIRST } else { FAR } {
            self.landing = if landing > 0 { landing - 1 } else { 1 };
            self.correcting = false;
            self.set_speed(s.rate, now);
            return self.seek(self.within(goal + self.seek_cost * s.rate), now);
        }
        self.correcting = off.abs() > if self.correcting { DONE } else { NEAR };
        let push = if self.correcting {
            (off / 1500.).clamp(-PUSH, PUSH)
        } else {
            0.
        };
        // In steps, so that the sound isn't adjusted with every reading.
        let push = (push * 100.).round() / 100.;
        let push = if self.correcting && push == 0. {
            0.01 * off.signum()
        } else {
            push
        };
        self.set_speed(s.rate * (1. - push), now);
    }
    fn moving(&self) -> bool {
        self.seeking.is_some() || !self.ordered.is_empty()
    }
    fn within(&self, position: f64) -> f64 {
        if self.duration > 0. {
            position.min(self.duration - 50.).max(0.)
        } else {
            position.max(0.)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(phase: Phase, position: f64, at: f64, hold: u64) -> State {
        State {
            media: Some(Media { n: 1 }),
            phase,
            position,
            at,
            rate: 1.,
            hold,
        }
    }
    fn say(player: &str) -> Out {
        Out::Room(json!({"type": "status", "hold": 1, "player": player}))
    }
    fn take(f: &mut Follower) -> Vec<Out> {
        std::mem::take(&mut f.out)
    }
    /// A player with the episode open, stopped at 5 s for the first time. The server's clock is 1000 ahead.
    fn ready() -> Follower {
        let mut f = Follower::default();
        f.clock(0., 1010., 20.);
        f.room(state(Phase::Waiting, 5000., 0., 1), 20.);
        assert_eq!(f.out, []);
        f.attach(1);
        f.drive(20.);
        assert_eq!(take(&mut f), [say("loading")]);
        f.player(Player::Duration(60_000.), 20.);
        assert_eq!(
            take(&mut f),
            [Out::Pause(true), Out::Speed(1.), Out::Seek(5000.)]
        );
        f.player(Player::Seeking, 30.);
        f.player(Player::Restarted, 60.);
        assert_eq!(take(&mut f), [say("ready")]);
        f
    }
    /// The same one, playing since 1000.
    fn playing() -> Follower {
        let mut f = ready();
        f.room(state(Phase::Playing, 5000., 2000., 1), 100.);
        assert_eq!((f.wake(), f.out.len()), (Some(1000.), 0));
        assert_eq!(f.place(400.), Some((600., 5000.)));
        assert_eq!(f.place(1200.), Some((0., 5200.)));
        f.drive(1000.);
        assert_eq!(take(&mut f), [Out::Pause(false)]);
        f.landing = 0;
        f
    }
    /// Three readings, which is what it takes to believe a difference.
    fn read(f: &mut Follower, off: f64, from: f64) -> Vec<Out> {
        for i in 0..3 {
            let at = from + f64::from(i) * 200.;
            f.player(Player::At(5000. + at - 1000. + off, at), at);
        }
        take(f)
    }

    #[test]
    fn video_offset_moves_only_this_copy_and_translates_user_actions_back() {
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.adjust(8., 2000.);
        assert_eq!(f.place(2000.), Some((0., 6000.)));
        assert_eq!(take(&mut f), [Out::Seek(14_030.)]);
        f.player(Player::Seeking, 2010.);
        f.player(Player::Restarted, 2040.);
        assert_eq!(read(&mut f, 8000., 3000.), []);
        f.player(Player::Paused(true, 3500.), 3500.);
        assert_eq!(
            take(&mut f),
            [Out::Room(
                json!({"type":"pause","media":1,"position":7500.})
            )]
        );
        f.room(state(Phase::Paused, 7500., 0., 2), 3550.);
        assert_eq!(take(&mut f), [Out::Seek(15_500.)]);
        f.player(Player::Seeking, 3560.);
        f.player(Player::Restarted, 3590.);
        take(&mut f);
        f.adjust(8.1, 4000.);
        assert_eq!(take(&mut f), [Out::Seek(15_600.)]);
        f.player(Player::Seeking, 4010.);
        f.player(Player::Restarted, 4050.);
        f.player(Player::Seeking, 4100.);
        f.player(Player::Restarted, 4150.);
        f.player(Player::At(35_000., 4160.), 4160.);
        f.drive(4450.);
        assert_eq!(
            take(&mut f),
            [Out::Room(
                json!({"type":"seek","go":true,"media":1,"position":26_900.})
            )]
        );
        f.room(state(Phase::Paused, 26_900., 0., 3), 4500.);
        assert_eq!(take(&mut f), [Out::Seek(35_000.)]);
        f.adjust(0., 4550.);
        assert_eq!(take(&mut f), [Out::Seek(26_900.)]);
    }

    #[test]
    fn toggling_on_frame_zero_pauses_at_the_room_clock() {
        let mut f = playing();
        f.adjust(-8., 2000.);
        f.player(Player::Seeking, 2010.);
        f.player(Player::Restarted, 2040.);
        take(&mut f);
        f.player(Player::Paused(false, 2500.), 2500.);
        assert_eq!(
            take(&mut f),
            [
                Out::Room(json!({"type":"pause","media":1})),
                Out::Pause(true)
            ]
        );
    }

    #[test]
    fn negative_offset_holds_the_first_frame_until_the_scene_begins() {
        let mut f = playing();
        f.adjust(-8., 2000.);
        assert_eq!(take(&mut f), [Out::Pause(true), Out::Seek(0.)]);
        f.player(Player::Seeking, 2010.);
        f.player(Player::Restarted, 2040.);
        assert_eq!(f.wake(), Some(4000.));
        f.drive(3999.);
        assert_eq!(take(&mut f), []);
        f.drive(4000.);
        assert_eq!(take(&mut f), [Out::Pause(false)]);
        f.room(state(Phase::Playing, 13_000., 5100., 1), 4100.);
        assert_eq!(take(&mut f), [Out::Seek(5030.)]);
        f.adjust(700., 4250.);
        assert_eq!(take(&mut f), [Out::Seek(59_950.)]);
        assert_eq!(f.video_offset(), 600.);
        f.attach(2);
        assert_eq!(f.video_offset(), 0.);
    }

    #[test]
    fn optional_disconnect_pause_waits_for_fresh_state_and_preserves_offset() {
        let mut f = playing();
        f.adjust(1., 2000.);
        f.player(Player::Seeking, 2010.);
        f.player(Player::Restarted, 2040.);
        take(&mut f);
        f.lost();
        f.wait_offline(2500.);
        f.drive(8500.);
        assert_eq!(take(&mut f), [Out::Pause(true)]);
        f.connected();
        f.room(state(Phase::Paused, 6650., 0., 2), 9000.);
        assert_eq!(take(&mut f), []);
        f.clock(9000., 10_010., 9020.);
        f.drive(9020.);
        assert_eq!(take(&mut f), [Out::Seek(7650.)]);
    }

    #[test]
    fn small_differences_are_corrected_with_speed_and_large_ones_with_a_jump() {
        assert_eq!(read(&mut playing(), 30., 2000.), []);
        let mut f = playing();
        assert_eq!(read(&mut f, 80., 2000.), [Out::Speed(0.95)]);
        assert_eq!(read(&mut f, 0., 3000.).last(), Some(&Out::Speed(1.)));
        assert_eq!(read(&mut playing(), -60., 2000.), [Out::Speed(1.04)]);
        let out = read(&mut playing(), -3000., 2000.);
        let [Out::Seek(to)] = out[..] else {
            panic!("{out:?}")
        };
        // Where the room will be once the jump, as long as the last one, is over.
        assert_eq!(to, 5000. + 1400. + 30.);
    }

    #[test]
    fn whoever_has_just_arrived_jumps_instead_of_running_for_many_seconds() {
        let mut f = playing();
        f.landing = 2;
        for at in [2000., 3000.] {
            assert!(matches!(read(&mut f, -500., at)[..], [Out::Seek(_)]));
            f.player(Player::Seeking, at + 410.);
            f.player(Player::Restarted, at + 440.);
        }
        assert_eq!(read(&mut f, -500., 4000.), [Out::Speed(1.05)]);
    }

    #[test]
    fn what_the_person_does_reaches_the_room_and_what_the_room_does_is_not_sent_back() {
        let mut f = playing();
        f.player(Player::Paused(false, 1005.), 1005.);
        f.player(Player::At(6000., 2000.), 2000.);
        assert_eq!(f.out, []);
        f.player(Player::Paused(true, 2100.), 2100.);
        assert_eq!(
            take(&mut f),
            [Out::Room(
                json!({"type": "pause", "position": 6100., "media": 1})
            )]
        );
        f.room(state(Phase::Paused, 6100., 0., 2), 2150.);
        assert_eq!(f.out, [Out::Seek(6100.)]);
        f.player(Player::Seeking, 2160.);
        f.player(Player::Restarted, 2190.);
        f.out.clear();

        // It doesn't start on its own: the room says when.
        f.player(Player::Paused(false, 4000.), 4000.);
        assert_eq!(
            f.out,
            [
                Out::Room(json!({"type": "play", "media": 1})),
                Out::Pause(true)
            ]
        );
    }

    #[test]
    fn a_speed_chosen_during_a_correction_is_not_lost() {
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.set_speed(1.02, 2010.);
        f.set_speed(1.01, 2050.);
        take(&mut f);
        // Asked between both orders.
        f.player(Player::Speed(1.02, 2040.), 2060.);
        assert_eq!(f.out, []);
        f.player(Player::Speed(1.25, 2070.), 2080.);
        let rate = json!({"type": "rate", "rate": 1.25, "media": 1});
        assert_eq!(f.out, [Out::Room(rate)]);
    }

    #[test]
    fn a_refused_action_is_undone_at_once() {
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.player(Player::Paused(true, 2100.), 2100.);
        f.out.clear();
        f.drive(2150.);
        assert_eq!(f.out, []);
        f.refused(2160.);
        assert_eq!(f.out, [Out::Pause(false)]);
    }

    #[test]
    fn during_a_cut_the_person_decides_and_then_goes_back_to_the_others() {
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.lost();
        // Until they touch something, the player goes on.
        assert_eq!(read(&mut f, 80., 2000.), [Out::Speed(0.95)]);
        f.player(Player::Paused(true, 3000.), 3000.);
        f.drive(9000.);
        assert_eq!(f.out, []);
        f.player(Player::Paused(false, 9100.), 9100.);
        f.player(Player::Seeking, 9200.);
        f.player(Player::Restarted, 9230.);
        f.player(Player::At(40_000., 9240.), 9240.);
        f.player(Player::Speed(1.5, 9250.), 9250.);
        f.drive(12_000.);
        f.player(Player::Paused(true, 12_100.), 12_100.);
        f.drive(15_000.);
        assert_eq!(f.out, []);

        f.connected();
        f.room(state(Phase::Playing, 5000., 2000., 1), 15_000.);
        assert_eq!(f.out, []);
        f.clock(15_000., 16_010., 15_020.);
        f.drive(15_020.);
        assert_eq!(take(&mut f)[..2], [Out::Pause(false), Out::Speed(1.)]);
        f.player(Player::At(40_000., 15_100.), 15_100.);
        assert!(matches!(read(&mut f, 21_000., 16_000.)[..], [Out::Seek(_)]));
    }

    #[test]
    fn after_the_computer_sleeps_nothing_moves_until_the_server_speaks() {
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        for i in 0..4 {
            let at = 482_000. + f64::from(i) * 200.;
            f.player(Player::At(6000. + f64::from(i) * 200., at), at);
        }
        assert_eq!(f.out, []);
        f.connected();
        f.room(state(Phase::Paused, 7000., 0., 2), 484_000.);
        f.clock(484_000., 485_010., 484_020.);
        f.drive(484_020.);
        assert_eq!(take(&mut f)[..], [Out::Pause(true), Out::Seek(7000.)]);
    }

    #[test]
    fn a_long_wait_without_a_player_is_not_a_cut() {
        let mut f = Follower::default();
        f.clock(0., 1010., 20.);
        f.room(state(Phase::Paused, 5000., 0., 1), 20.);
        for minute in 1..=3 {
            f.drive(f64::from(minute) * 60_000.);
        }
        f.attach(1);
        f.drive(200_000.);
        f.player(Player::Duration(60_000.), 200_000.);
        f.player(Player::Paused(true, 200_000.), 200_000.);
        f.player(Player::At(5000., 200_010.), 200_010.);
        take(&mut f);
        // What they do still reaches the others.
        f.player(Player::Paused(false, 201_000.), 201_000.);
        f.drive(201_000.);
        assert!(take(&mut f).contains(&Out::Room(json!({"type": "play", "media": 1}))));
    }

    #[test]
    fn dragging_the_bar_sends_only_the_last_point() {
        let mut f = playing();
        for at in [2000., 2100., 2200.] {
            f.player(Player::Seeking, at);
            f.player(Player::Restarted, at + 30.);
            f.player(Player::At(at * 10., at + 40.), at + 40.);
        }
        assert_eq!(f.out, []);
        f.drive(2600.);
        assert_eq!(
            f.out,
            [Out::Room(
                json!({"type": "seek", "position": 22_360., "go": true, "media": 1})
            )]
        );
    }

    #[test]
    fn pause_after_a_room_jump_does_not_need_a_fresh_timestamp() {
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.room(state(Phase::Playing, 40_000., 3500., 1), 2500.);
        assert_eq!(take(&mut f), [Out::Seek(40_030.)]);
        f.player(Player::Seeking, 2510.);
        f.player(Player::Restarted, 2540.);
        f.player(Player::Paused(true, 2550.), 2550.);
        assert_eq!(
            take(&mut f),
            [Out::Room(json!({"type":"pause", "media":1}))]
        );
        f.room(state(Phase::Paused, 40_060., 0., 2), 2560.);
        assert_eq!(take(&mut f), [Out::Seek(40_060.)]);
    }

    #[test]
    fn a_jump_takes_the_others_along_without_stopping_anybody() {
        let jump = State {
            position: 40_000.,
            ..state(Phase::Playing, 0., 3500., 1)
        };
        // The one who jumped is already there.
        let mut f = playing();
        f.player(Player::Seeking, 2000.);
        f.player(Player::Restarted, 2030.);
        f.player(Player::At(39_600., 2040.), 2040.);
        f.drive(2400.);
        assert!(
            matches!(&take(&mut f)[..], [Out::Room(m)] if m["type"] == "seek" && m["go"] == true)
        );
        f.room(jump, 2500.);
        assert_eq!(take(&mut f), []);
        // Someone else goes at once to where the room will be, and only once.
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.room(jump, 2500.);
        assert_eq!(take(&mut f), [Out::Seek(40_030.)]);
        f.player(Player::Seeking, 2510.);
        f.player(Player::Restarted, 2540.);
        f.room(jump, 2600.);
        assert_eq!(take(&mut f), []);
        // A change of speed isn't a jump.
        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        let mut faster = state(Phase::Playing, 6500., 3500., 1);
        faster.rate = 1.5;
        f.room(faster, 2500.);
        assert_eq!(take(&mut f), [Out::Speed(1.5)]);
    }

    #[test]
    fn a_player_that_answers_late_is_not_taken_for_the_person() {
        let mut f = playing();
        f.room(state(Phase::Paused, 9000., 0., 2), 5000.);
        assert_eq!(take(&mut f), [Out::Pause(true), Out::Seek(9000.)]);
        // Asked before the order, answered long after it.
        f.player(Player::Paused(false, 4990.), 5400.);
        assert_eq!(f.out, []);
        // The jump hasn't started after a second: it isn't ready until it has really arrived.
        f.drive(6100.);
        assert_eq!(f.out, []);
        f.player(Player::At(8800., 6200.), 6200.);
        assert_eq!(
            take(&mut f),
            [Out::Room(
                json!({"type": "status", "hold": 2, "player": "ready"})
            )]
        );
        // And when it finally starts, it isn't the person's either.
        f.player(Player::Seeking, 6300.);
        f.player(Player::Restarted, 6330.);
        f.player(Player::At(9000., 6400.), 6400.);
        f.drive(6700.);
        assert_eq!(f.out, []);

        // Not even if the room has gone somewhere else by then.
        let mut f = playing();
        f.room(state(Phase::Paused, 9000., 0., 2), 5000.);
        f.drive(6100.);
        f.room(state(Phase::Playing, 9000., 6200., 2), 6200.);
        f.player(Player::Seeking, 9000.);
        f.player(Player::Restarted, 9030.);
        f.player(Player::At(9100., 9100.), 9100.);
        f.drive(9400.);
        let jump = |o: &Out| matches!(o, Out::Room(m) if m["type"] == "seek");
        assert!(!f.out.iter().any(jump), "{:?}", f.out);

        let mut f = playing();
        f.room(state(Phase::Paused, 9000., 0., 2), 5000.);
        f.out.clear();
        f.drive(6100.);
        f.player(Player::At(5000., 6200.), 6200.);
        assert_eq!(f.out, [Out::Seek(9000.)]);
    }

    #[test]
    fn the_end_is_not_a_problem_and_a_file_cut_off_is() {
        let mut f = playing();
        f.player(Player::At(58_000., 2000.), 2000.);
        f.out.clear();
        f.player(Player::Ended(true), 2100.);
        f.drive(9000.);
        assert_eq!(f.out, []);

        let mut f = playing();
        f.player(Player::At(6000., 2000.), 2000.);
        f.player(Player::Ended(true), 2100.);
        assert_eq!(f.out, [say("loading")]);
    }

    #[test]
    fn running_out_of_data_is_reported_once_each_time() {
        let mut f = playing();
        f.player(Player::Starved(true), 2000.);
        f.drive(2100.);
        f.player(Player::Starved(false), 2200.);
        assert_eq!(f.out, [say("loading"), say("ready")]);
    }

    #[test]
    fn a_picture_that_does_not_move_counts_as_loading() {
        let mut f = playing();
        let mut position = 6000.;
        let mut stopped = None;
        for i in 0..20 {
            let at = 2000. + f64::from(i) * 200.;
            f.player(Player::At(position, at), at);
            for out in take(&mut f) {
                if let Out::Seek(to) = out {
                    position = to;
                    f.player(Player::Seeking, at + 10.);
                    f.player(Player::Restarted, at + 40.);
                }
                if out == say("loading") {
                    stopped = stopped.or(Some(at));
                }
            }
        }
        // It jumps once to catch up, doesn't move from there either, and the others wait.
        assert!(stopped.is_some_and(|at| at <= 4600.), "{stopped:?}");
    }

    #[test]
    fn the_length_can_change_without_starting_over() {
        let mut f = playing();
        f.player(Player::Duration(61_000.), 2000.);
        assert_eq!(f.out, []);
        // Opened again after losing the file.
        f.player(Player::Open(false), 2100.);
        assert_eq!(take(&mut f), [say("loading")]);
        f.player(Player::Open(true), 2300.);
        assert_eq!(f.out, [say("ready")]);
    }

    #[test]
    fn without_a_player_it_only_listens() {
        let mut f = playing();
        f.detach();
        f.room(state(Phase::Paused, 6100., 0., 2), 2150.);
        f.player(Player::Paused(true, 2200.), 2200.);
        assert_eq!((f.opened(), f.n(), f.out.len()), (None, Some(1), 0));
        // One that opens for an episode that the room has already left says that it isn't there yet.
        f.attach(7);
        f.player(Player::Open(true), 2300.);
        assert!(matches!(&f.out[..], [Out::Room(m)] if m["player"] == "loading"));
    }
}

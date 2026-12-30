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
/// Beyond this, a jump is better than playing faster.
const FAR: f64 = 1000.;
/// How much faster or slower a correction can play.
const PUSH: f64 = 0.05;
/// mpv still reports the previous value for a moment after an order.
const ECHO: f64 = 150.;
/// Someone who drags the bar sends many jumps, and only the last one counts.
const DRAG: f64 = 250.;
/// How long the person's action stays while the room answers.
const ANSWER: f64 = 1500.;
/// The position isn't steady right after starting or jumping.
const SETTLE: f64 = 400.;
const CLOCKS: usize = 5;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Media {
    pub n: u64,
    pub info: String,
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
#[derive(Clone, Debug, Deserialize)]
pub struct State {
    pub media: Option<Media>,
    pub phase: Phase,
    pub position: f64,
    pub at: f64,
    pub rate: f64,
    pub hold: u64,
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
    Loaded {
        duration: f64,
    },
    Paused(bool),
    Speed(f64),
    Seeking,
    Restarted,
    Starved(bool),
    /// Where it was at a given time.
    At(f64, f64),
}

#[derive(Default)]
pub struct Follower {
    pub out: Vec<Out>,
    state: Option<State>,
    /// Round trip, and how far ahead the server's clock is.
    clocks: Vec<(f64, f64)>,
    loaded: bool,
    /// The episode that the player has open.
    opened: Option<u64>,
    duration: f64,
    paused: Order<bool>,
    speed: Order<f64>,
    /// When the player started the jump that is still going on.
    seeking: Option<f64>,
    /// When this side ordered a jump that mpv hasn't started.
    ordered: Option<f64>,
    seek_cost: f64,
    /// The stop whose position has already been looked for.
    sought: Option<u64>,
    reported: Option<(u64, &'static str)>,
    starved: bool,
    position: Option<(f64, f64)>,
    /// The last reading hasn't been compared with the room yet.
    fresh: bool,
    steady_at: f64,
    correcting: bool,
    recent: Vec<f64>,
    dragged: Option<f64>,
    answer_by: f64,
}
/// The last value given to mpv, and when.
#[derive(Default)]
struct Order<T> {
    value: Option<T>,
    at: f64,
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
    }
    pub fn room(&mut self, state: State, now: f64) {
        let news = self.state.as_ref().is_none_or(|old| {
            (old.hold, old.phase, old.at, old.rate)
                != (state.hold, state.phase, state.at, state.rate)
                || old.media != state.media
        });
        if news {
            self.answer_by = 0.;
            self.recent.clear();
        }
        self.state = Some(state);
        // Whoever starts the episode has it open before the room knows.
        if self.loaded && self.opened.is_none() {
            self.opened = self.n();
        }
        self.drive(now);
    }
    fn offset(&self) -> Option<f64> {
        let best = self.clocks.iter().min_by(|a, b| a.0.total_cmp(&b.0));
        best.map(|c| c.1)
    }
    fn n(&self) -> Option<u64> {
        self.state.as_ref()?.media.as_ref().map(|m| m.n)
    }

    pub fn player(&mut self, event: Player, now: f64) {
        match event {
            Player::Loaded { duration } => {
                self.loaded = true;
                self.opened = self.n();
                self.duration = duration;
                self.sought = None;
                self.seeking = None;
                self.ordered = None;
            }
            Player::Paused(on) if self.ours(on, now) => {}
            Player::Paused(on) => self.toggled(on, now),
            Player::Speed(v) => {
                let ours = self.speed.value.is_none_or(|s| (s - v).abs() < 1e-4);
                if !ours && now - self.speed.at > ECHO && self.follows() {
                    self.speed = Order {
                        value: Some(v),
                        at: now,
                    };
                    self.answer_by = now + ANSWER;
                    self.say(json!({"type": "rate", "rate": v.clamp(0.5, 2.)}));
                }
            }
            Player::Seeking => {
                self.seeking = Some(now);
                self.position = None;
                if self.ordered.take().is_none() && self.follows() {
                    self.dragged = Some(now);
                }
            }
            Player::Restarted => {
                if let Some(start) = self.seeking.take() {
                    self.seek_cost = now - start;
                }
                self.steady_at = now + SETTLE;
                self.recent.clear();
                if self.dragged.is_some() {
                    self.dragged = Some(now);
                }
            }
            Player::Starved(on) => self.starved = on,
            Player::At(position, at) => {
                if self.seeking.is_none() {
                    self.position = Some((position, at));
                    self.fresh = true;
                }
            }
        }
        self.drive(now);
    }
    /// Until the room has an episode, and this player has it open, the person does as they like.
    fn follows(&self) -> bool {
        self.opened.is_some() && self.opened == self.n()
    }
    fn ours(&self, on: bool, now: f64) -> bool {
        !self.follows()
            || self.paused.value.is_none_or(|v| v == on)
            || now - self.paused.at < ECHO
            // mpv stops by itself on the last frame.
            || (on && self.duration > 0. && self.here(now).is_some_and(|p| p > self.duration - 500.))
    }
    fn toggled(&mut self, on: bool, now: f64) {
        if on {
            self.paused = Order {
                value: Some(true),
                at: now,
            };
            self.answer_by = now + ANSWER;
            let position = self.here(now);
            self.say(json!({"type": "pause", "position": position.map(f64::round)}));
        } else {
            // It starts when everybody is ready, not before. While it waits, the same key gives up.
            let waiting = self
                .state
                .as_ref()
                .is_some_and(|s| s.phase == Phase::Waiting);
            self.say(json!({"type": if waiting { "pause" } else { "play" }}));
            self.paused.value = Some(false);
            self.pause(true, now);
        }
    }
    fn say(&mut self, mut message: Value) {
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
        self.ordered = Some(now);
        self.position = None;
        self.recent.clear();
        self.out.push(Out::Seek(position));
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
        let s = self.state.as_ref().filter(|s| s.phase == Phase::Playing)?;
        Some(s.at - self.offset()?)
    }

    pub fn drive(&mut self, now: f64) {
        // mpv ignores a jump to where it already is, or could have lost it.
        if self.ordered.is_some_and(|at| now - at > 1000.) {
            self.ordered = None;
        }
        let Some(s) = self.state.clone() else { return };
        if s.media.is_none() {
            return;
        }
        if !self.follows() {
            return self.report("loading", s.hold);
        }
        if let Some(at) = self.dragged {
            if self.seeking.is_none() && now - at >= DRAG {
                if let Some((position, _)) = self.position {
                    self.dragged = None;
                    self.answer_by = now + ANSWER;
                    self.say(json!({"type": "seek", "position": position.round().max(0.)}));
                }
            }
            return;
        }
        if now < self.answer_by {
            return;
        }
        let Some(offset) = self.offset() else { return };
        let ahead = now + offset - s.at;
        if s.phase != Phase::Playing || ahead < 0. {
            self.stay(&s, now);
        } else {
            self.play(&s, s.position + ahead * s.rate, now);
        }
    }

    fn stay(&mut self, s: &State, now: f64) {
        self.pause(true, now);
        self.set_speed(s.rate, now);
        self.correcting = false;
        let goal = self.within(s.position);
        if self.sought != Some(s.hold) {
            self.sought = Some(s.hold);
            self.seek(goal, now);
        }
        if self.seeking.is_some() || self.ordered.is_some() {
            return;
        }
        self.report(if self.starved { "loading" } else { "ready" }, s.hold);
    }

    fn play(&mut self, s: &State, goal: f64, now: f64) {
        self.sought = Some(s.hold);
        if self.duration > 0. && goal >= self.duration {
            // The end of this copy: the last frame stays, and the others don't have to wait.
            return self.report("ready", s.hold);
        }
        if self.paused.value != Some(false) {
            self.steady_at = now + SETTLE;
            self.recent.clear();
        }
        self.pause(false, now);
        if self.starved {
            return self.report("loading", s.hold);
        }
        self.report("ready", s.hold);
        if self.seeking.is_some() || self.ordered.is_some() || now < self.steady_at {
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
        if off.abs() > FAR {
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
    fn within(&self, position: f64) -> f64 {
        if self.duration > 0. {
            position.min(self.duration - 50.).max(0.)
        } else {
            position
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(phase: Phase, position: f64, at: f64, hold: u64) -> State {
        let media = Some(Media {
            n: 1,
            info: "x".into(),
        });
        State {
            media,
            phase,
            position,
            at,
            rate: 1.,
            hold,
        }
    }
    /// A player with the episode open, stopped at 5 s for the first time. The server's clock is 1000 ahead.
    fn ready() -> Follower {
        let mut f = Follower::default();
        f.clock(0., 1010., 20.);
        f.player(Player::Loaded { duration: 60_000. }, 20.);
        f.room(state(Phase::Waiting, 5000., 0., 1), 20.);
        assert_eq!(f.out, [Out::Pause(true), Out::Speed(1.), Out::Seek(5000.)]);
        f.out.clear();
        f.player(Player::Seeking, 30.);
        f.player(Player::Restarted, 60.);
        assert_eq!(
            f.out,
            [Out::Room(
                json!({"type": "status", "hold": 1, "player": "ready"})
            )]
        );
        f.out.clear();
        f
    }
    /// The same one, playing since 1000.
    fn playing() -> Follower {
        let mut f = ready();
        f.room(state(Phase::Playing, 5000., 2000., 1), 100.);
        assert_eq!((f.wake(), f.out.len()), (Some(1000.), 0));
        f.drive(1000.);
        assert_eq!(f.out, [Out::Pause(false)]);
        f.out.clear();
        f
    }
    /// Three readings, which is what it takes to believe a difference.
    fn read(f: &mut Follower, off: f64, from: f64) -> Vec<Out> {
        for i in 0..3 {
            let at = from + f64::from(i) * 200.;
            f.player(Player::At(5000. + at - 1000. + off, at), at);
        }
        std::mem::take(&mut f.out)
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
    fn what_the_person_does_reaches_the_room_and_what_the_room_does_is_not_sent_back() {
        let mut f = playing();
        f.player(Player::Paused(false), 1005.);
        f.player(Player::At(6000., 2000.), 2000.);
        assert_eq!(f.out, []);
        f.player(Player::Paused(true), 2100.);
        assert_eq!(
            f.out,
            [Out::Room(
                json!({"type": "pause", "position": 6100., "media": 1})
            )]
        );
        f.out.clear();
        f.room(state(Phase::Paused, 6100., 0., 2), 2150.);
        assert_eq!(f.out, [Out::Seek(6100.)]);
        f.player(Player::Seeking, 2160.);
        f.player(Player::Restarted, 2190.);
        f.out.clear();

        // It doesn't start on its own: the room says when.
        f.player(Player::Paused(false), 4000.);
        assert_eq!(
            f.out,
            [
                Out::Room(json!({"type": "play", "media": 1})),
                Out::Pause(true)
            ]
        );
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
                json!({"type": "seek", "position": 22_000., "media": 1})
            )]
        );
    }

    #[test]
    fn the_last_frame_is_not_a_pause() {
        let mut f = playing();
        f.player(Player::At(59_900., 2000.), 2000.);
        f.out.clear();
        f.player(Player::Paused(true), 2100.);
        assert_eq!(f.out, []);
    }

    #[test]
    fn running_out_of_data_is_reported_once_each_time() {
        let mut f = playing();
        f.player(Player::Starved(true), 2000.);
        f.drive(2100.);
        f.player(Player::Starved(false), 2200.);
        let say = |player| Out::Room(json!({"type": "status", "hold": 1, "player": player}));
        assert_eq!(f.out, [say("loading"), say("ready")]);
    }
}

//! One room, from entering to leaving. It joins the server, the rules in `follow.rs`, the player that is
//! open and the screens, and outlives every player.
use super::{
    follow::{Follower, Out, Player, State},
    invite::{letters, Invite},
    link,
    photo::{Photo, Photos},
    pipe::{self, Pipe},
    seal::{Keys, Kind},
    view::{clean, Body, Episode, Knock, Me, Raw, React, Status, View, TIMES},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};
use tokio::{sync::mpsc, time::sleep_until};

const POLL: Duration = Duration::from_millis(200);
/// The messages that a new player gets, from the ones before it.
const RECENT: usize = 30;
/// Clocks drift apart slowly, so asking for the time once a minute is enough.
const CLOCK: Duration = Duration::from_secs(60);

/// How this person comes in.
pub struct Entry {
    /// Without a code, a new room is created.
    pub invite: Invite,
    pub keys: Keys,
    pub me: Me,
    /// A folder for the photos of this room.
    pub photos: PathBuf,
    pub door: String,
    pub control: String,
}

/// Only send the settings the host touched, even if a previous change is still in flight.
#[derive(Debug, Deserialize, serde::Serialize)]
pub struct BreakChanges {
    #[serde(skip_serializing_if = "Option::is_none")]
    disconnect: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    close: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    resume: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seconds: Option<u16>,
}

/// What the screens ask for.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Ask {
    Media {
        after: u64,
        episode: Episode,
        /// Seconds.
        position: Option<f64>,
    },
    Away {
        missing: bool,
    },
    Open {
        id: i64,
    },
    /// The room went on to an episode that this person doesn't have.
    Close,
    Pick {
        id: i64,
    },
    /// From mpv, still a local library id. The window describes the episode for the room.
    Add {
        id: i64,
    },
    Enqueue {
        episode: Episode,
    },
    Move {
        id: u64,
        index: usize,
        revision: u64,
    },
    Remove {
        id: u64,
        revision: u64,
    },
    Advance {
        id: u64,
        revision: u64,
        after: u64,
    },
    Available {
        revision: u64,
        ids: Vec<u64>,
    },
    Undo {
        media: u64,
        action: u64,
    },
    Offset {
        seconds: f64,
    },
    Play,
    Force,
    Pause,
    Rate {
        rate: f64,
    },
    Say {
        text: String,
    },
    React {
        kind: React,
        /// The player gathers the ones that are pressed quickly.
        #[serde(default)]
        times: Option<u32>,
    },
    Check {
        on: bool,
    },
    Prepared {
        on: bool,
    },
    Admit {
        id: String,
    },
    Deny {
        id: String,
    },
    Kick {
        id: String,
    },
    Host {
        id: String,
    },
    Room {
        door: Option<String>,
        control: Option<String>,
        editors: Option<String>,
        breaks: Option<BreakChanges>,
    },
    Card {
        me: Me,
    },
    /// The ones that this person has chosen for the keys.
    Reactions {
        kinds: Vec<React>,
    },
    End,
    /// The controls have just loaded, and what was sent before got lost.
    Hello,
}
pub enum Order {
    Ask(Ask),
    /// A player is about to open with this pipe, for the room's episode `n`.
    Attach(pipe::Endpoint, u64),
    Detach,
    Leave,
}
/// What the window has to know.
pub enum Event {
    View(Box<View>),
    Photo(String, String),
    Refused(Value),
    Pick(i64),
    Add(i64),
    /// Chosen in the player, for the settings.
    Reactions(Vec<React>),
    Over(String),
}

struct Live<T> {
    keys: Keys,
    invite: Invite,
    follower: Follower,
    pipe: Option<Pipe>,
    pipes: mpsc::UnboundedSender<(u64, pipe::News)>,
    link: mpsc::UnboundedSender<Value>,
    start: Instant,
    view: View,
    /// This person isn't going to open the room's episode, and whether it is because they don't have it.
    away: Option<bool>,
    /// The length of the room's copy and of this one say whether they are the same.
    duration: f64,
    fits: Option<&'static str>,
    trip: Option<f64>,
    clocks: Vec<Instant>,
    messages: VecDeque<Value>,
    photos: Photos,
    tell: T,
}

/// Stays in the room until it ends or the person leaves.
pub async fn run(
    entry: Entry,
    mut orders: mpsc::UnboundedReceiver<Order>,
    tell: impl FnMut(Event),
) {
    let Entry {
        invite,
        keys,
        me: Me {
            card: mut me,
            picture,
        },
        photos: folder,
        door,
        control,
    } = entry;
    let mut photos = Photos::new(folder);
    let (photo, own) = photos.own(picture.as_deref());
    me.photo = photo;
    let card = keys.seal(Kind::Card, &json!(me));
    let enter = json!({"type": "enter", "v": 1, "proof": keys.proof, "card": card});
    let create = json!({"type": "create", "v": 1, "lock": keys.lock, "card": card, "door": door, "control": control});
    let code = (!invite.code.is_empty()).then(|| invite.code.clone());
    let (link, from_here) = mpsc::unbounded_channel();
    let (to_here, mut news) = mpsc::unbounded_channel();
    tokio::spawn(link::run(
        link::Entry {
            server: invite.socket(),
            first: if code.is_some() {
                enter.clone()
            } else {
                create
            },
            enter,
            code,
        },
        from_here,
        to_here,
    ));
    let (pipes, mut players) = mpsc::unbounded_channel();
    let known = !invite.code.is_empty();
    let mut live = Live {
        view: View::new(
            if known {
                invite.shared(super::usual().as_deref())
            } else {
                String::new()
            },
            if known { invite.link() } else { String::new() },
        ),
        keys,
        invite,
        follower: Follower::default(),
        pipe: None,
        pipes,
        link,
        start: Instant::now(),
        away: None,
        duration: 0.,
        fits: None,
        trip: None,
        clocks: vec![],
        messages: VecDeque::new(),
        photos,
        tell,
    };
    if let Some(own) = own {
        live.show_photo(own);
    }
    live.publish();
    let mut poll = Instant::now();
    let mut turn = 0;
    loop {
        let now = live.now();
        let wake = live.follower.wake().filter(|at| *at > now);
        // A server can say any number, and a time too far away doesn't fit.
        let wake = wake.unwrap_or(f64::MAX).min(now + 60_000.);
        let wake = live.start + Duration::from_secs_f64(wake / 1000.);
        let clock = live.clocks.first().copied();
        let photo = live
            .photos
            .wake()
            .filter(|_| live.view.status == Status::In);
        tokio::select! {
            order = orders.recv() => match order {
                // The window only wants the room as it is. The player already has the messages.
                Some(Order::Ask(Ask::Hello)) => live.publish(),
                Some(Order::Ask(ask)) => live.ask(ask),
                Some(Order::Attach(endpoint, n)) => {
                    turn += 1;
                    live.pipe = Some(Pipe::open(endpoint, turn, live.pipes.clone()));
                    // One that opens late, for an episode already left behind, says nothing about this one.
                    if live.follower.n() == Some(n) {
                        live.away = None;
                    }
                    live.duration = 0.;
                    live.fits = None;
                    live.follower.attach(n);
                    // The room has to know that someone is coming before it is asked to start.
                    live.follower.drive(live.now());
                    live.publish();
                }
                Some(Order::Detach) => live.player_left(),
                Some(Order::Leave) | None => return,
            },
            Some((id, event)) = players.recv() => {
                if live.pipe.as_ref().is_some_and(|p| p.id == id) {
                    match event {
                        pipe::News::Line(line, at) => live.hear_player(&line, at),
                        pipe::News::Closed => live.player_left(),
                    }
                }
            }
            message = news.recv() => match message {
                Some(link::News::Message(message, at)) => live.hear_server(&message, at),
                Some(link::News::Lost) => {
                    live.follower.lost();
                    if live.view.status == Status::In {
                        if live.view.breaks.as_ref().is_some_and(|b| b.disconnect) {
                            live.follower.wait_offline(live.now());
                        }
                        live.view.status = Status::Lost;
                        live.publish();
                    }
                }
                Some(link::News::Over(mut reason)) => {
                    // The server says the same when a room gets too old, and this one is still there.
                    if reason == "expired" && live.view.status == Status::Knocking {
                        reason = "unanswered".into();
                    }
                    if let Some(pipe) = &live.pipe {
                        pipe.tell(&json!({"type": "over", "reason": reason}));
                    }
                    (live.tell)(Event::Over(reason));
                    return;
                }
                None => return,
            },
            _ = sleep_until(poll.into()), if live.pipe.is_some() => {
                poll = Instant::now() + POLL;
                if let Some(pipe) = &mut live.pipe {
                    pipe.ask();
                }
                live.follower.drive(live.now());
            }
            _ = sleep_until(wake.into()) => live.follower.drive(live.now()),
            _ = sleep_until(clock.unwrap_or(wake).into()), if clock.is_some() => live.ask_time(),
            _ = sleep_until(photo.unwrap_or(wake).into()), if photo.is_some() => {
                if let Some(body) = live.photos.say(&live.keys, Instant::now()) {
                    live.send(json!({"type": "say", "body": body}));
                }
            }
        }
        live.carry_out();
    }
}

fn told(photo: &Photo) -> Value {
    json!({"type": "photo", "id": photo.id, "file": photo.file})
}

impl<T: FnMut(Event)> Live<T> {
    fn now(&self) -> f64 {
        self.ms(Instant::now())
    }
    fn ms(&self, at: Instant) -> f64 {
        at.saturating_duration_since(self.start).as_secs_f64() * 1000.
    }
    fn send(&self, message: Value) {
        let _ = self.link.send(message);
    }

    fn hear_server(&mut self, message: &Value, at: Instant) {
        let now = self.ms(at);
        match message["type"].as_str().unwrap_or_default() {
            "welcome" => {
                self.view.me = message["id"].as_str().unwrap_or_default().into();
                if let Some(code) = message["code"].as_str().and_then(letters) {
                    self.invite.code = code;
                    self.view.code = self.invite.shared(super::usual().as_deref());
                    self.view.link = self.invite.link();
                }
                self.view.status = Status::In;
                self.view.knocks.clear();
                self.follower.connected();
                self.clocks = (0..5)
                    .map(|i| Instant::now() + i * Duration::from_millis(150))
                    .collect();
                self.state(&message["state"], now);
                // The server forgot it with the old connection.
                self.say_away();
            }
            "state" => self.state(&message["state"], now),
            "knocking" => {
                self.view.status = Status::Knocking;
                self.publish();
            }
            "knock" => {
                if let Some(knock) = Knock::read(&self.keys, message) {
                    self.view.knocks.retain(|k| k.id != knock.id);
                    self.view.knocks.push(knock);
                    self.publish();
                }
            }
            "knock-over" => {
                self.view.knocks.retain(|k| message["id"] != k.id);
                self.publish();
            }
            "clock" => {
                if let (Some(t0), Some(t1)) = (message["t0"].as_f64(), message["t1"].as_f64()) {
                    let first = self.trip.is_none();
                    self.trip = Some(self.follower.clock(t0, t1, now));
                    self.follower.drive(now);
                    if first {
                        self.publish();
                    }
                }
            }
            "say" => self.said(message),
            "error" => {
                let re = message["re"].as_str().unwrap_or_default();
                // A newer queue will have prompted another automatic report.
                if re == "available" {
                    return;
                }
                if matches!(re, "play" | "pause" | "seek" | "rate") {
                    self.follower.refused(now);
                }
                self.refuse(message["code"].as_str().unwrap_or_default(), re);
            }
            _ => {}
        }
    }
    fn state(&mut self, state: &Value, now: f64) {
        let (Ok(rules), Ok(raw)) = (State::deserialize(state), Raw::deserialize(state)) else {
            return;
        };
        if !rules.makes_sense() {
            return;
        }
        if self.follower.n() != rules.media.map(|m| m.n) {
            // Whoever wasn't going to watch the last one may want this one.
            self.away = None;
        }
        self.view.update(&self.keys, raw);
        self.photos
            .look(&self.view.people, &self.view.me, Instant::now());
        self.follower.room(rules, now);
        self.publish();
    }
    fn said(&mut self, message: &Value) {
        let from = message["from"].as_str().unwrap_or_default();
        let body = message["body"]
            .as_str()
            .and_then(|body| self.keys.open::<Value>(Kind::Body, body));
        let Some(body) = body else { return };
        if body["photo"].is_object() || body["want"].is_array() {
            if from != self.view.me {
                let people = &self.view.people;
                if let Some(photo) = self.photos.hear(&body, from, people, Instant::now()) {
                    self.show_photo(photo);
                }
            }
            return;
        }
        let body = Body::deserialize(body).ok().and_then(Body::clean);
        let (Some(body), Some(card)) = (body, self.view.card(from)) else {
            return;
        };
        let at = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        let mut line = json!(body);
        line["type"] = json!("said");
        line["from"] = json!(from);
        line["name"] = json!(card.name);
        line["color"] = json!(card.color);
        line["photo"] = json!(card.photo);
        line["at"] = json!(at);
        line["mine"] = json!(from == self.view.me);
        if let Some(pipe) = &self.pipe {
            pipe.tell(&line);
        }
        if line["text"].is_string() {
            line["old"] = json!(true);
            self.messages.push_back(line);
            if self.messages.len() > RECENT {
                self.messages.pop_front();
            }
        }
    }
    fn show_photo(&mut self, photo: Photo) {
        if let Some(pipe) = &self.pipe {
            pipe.tell(&told(&photo));
        }
        (self.tell)(Event::Photo(photo.id, photo.url));
    }
    fn refuse(&mut self, code: &str, re: &str) {
        let refused = json!({"type": "refused", "code": code, "re": re});
        if let Some(pipe) = &self.pipe {
            pipe.tell(&refused);
        }
        (self.tell)(Event::Refused(refused));
    }

    /// The window receives everything, and the player what fits on top of the video.
    fn publish(&mut self) {
        let (starts, position) = self.follower.place(self.now()).unwrap_or_default();
        self.view.position = position / 1000.;
        self.view.watching = self.follower.opened();
        if let Some(pipe) = &self.pipe {
            let v = &self.view;
            let last = v.last.as_ref().map(|last| {
                let mut last = json!(last);
                last["position"] = json!(v.position);
                last
            });
            let ends_in = v
                .episode
                .as_ref()
                .filter(|e| e.episode.duration > 0. && v.phase == "playing")
                .map(|e| (e.episode.duration - v.position) / v.rate + starts / 1000.);
            pipe.tell(&json!({
                "type": "view", "phase": v.phase, "startsIn": starts.round(), "rate": v.rate, "me": v.me,
                "host": v.host, "can": v.can, "lead": v.leads(), "lost": v.status != Status::In,
                "link": v.link, "code": v.code, "check": v.check, "people": v.people, "waiting": v.waiting,
                "knocks": v.knocks, "last": last,
                "media": self.follower.n(), "offset": self.follower.video_offset(), "endsIn": ends_in,
                "queue": v.queue, "revision": v.revision, "editors": v.editors, "availability": v.availability,
                "returning": v.returning, "undo": v.undo,
            }));
        }
        (self.tell)(Event::View(Box::new(self.view.clone())));
    }

    fn ask(&mut self, ask: Ask) {
        let n = self.follower.n().unwrap_or(0);
        if let Ask::Hello = ask {
            if let Some(pipe) = &self.pipe {
                self.photos.known().iter().for_each(|p| pipe.tell(&told(p)));
                self.messages.iter().for_each(|line| pipe.tell(line));
            }
            return self.publish();
        }
        if let Ask::Reactions { kinds } = ask {
            return (self.tell)(Event::Reactions(kinds));
        }
        if self.view.status != Status::In
            && !matches!(ask, Ask::Open { .. } | Ask::Close | Ask::Pick { .. })
        {
            // The answer to what is asked during a cut would come when it no longer matters.
            if let Ask::Away { missing } = ask {
                self.away = Some(missing);
                return;
            }
            if matches!(ask, Ask::Available { .. }) {
                return;
            }
            return self.refuse("lost", "");
        }
        let message = match ask {
            Ask::Media {
                after,
                episode,
                position,
            } => {
                let Some(episode) = episode.clean() else {
                    return;
                };
                let info = self.keys.seal(Kind::Info, &json!(episode));
                let position = (position.unwrap_or(0.).clamp(0., 604_800.) * 1000.).round();
                json!({"type": "media", "after": after, "info": info, "position": position, "play": true})
            }
            Ask::Away { missing } => {
                self.away = Some(missing);
                return self.say_away();
            }
            Ask::Open { id } => {
                if let Some(pipe) = &self.pipe {
                    pipe.tell(&json!({"type": "open", "id": id}));
                }
                return;
            }
            Ask::Close => {
                if let Some(pipe) = &self.pipe {
                    pipe.tell(&json!({"type": "close"}));
                }
                return;
            }
            Ask::Pick { id } => return (self.tell)(Event::Pick(id)),
            Ask::Add { id } => return (self.tell)(Event::Add(id)),
            Ask::Enqueue { episode } => {
                let Some(episode) = episode.clean() else {
                    return;
                };
                let info = self.keys.seal(Kind::Info, &json!(episode));
                json!({"type": "enqueue", "info": info})
            }
            Ask::Move {
                id,
                index,
                revision,
            } => json!({"type":"move", "id":id, "index":index, "revision":revision}),
            Ask::Remove { id, revision } => json!({"type":"remove", "id":id, "revision":revision}),
            Ask::Advance {
                id,
                revision,
                after,
            } => json!({"type":"advance", "id":id, "revision":revision, "after":after}),
            Ask::Available { revision, ids } => {
                let Some(body) = self.view.available(&self.keys, revision, &ids) else {
                    return;
                };
                json!({"type":"available", "revision":revision, "body":body})
            }
            Ask::Undo { media, action } => json!({"type":"undo", "media":media, "action":action}),
            Ask::Offset { seconds } => {
                self.follower.adjust(seconds, self.now());
                return self.publish();
            }
            Ask::Play => json!({"type": "play", "media": n}),
            Ask::Force => json!({"type": "play", "media": n, "force": true}),
            Ask::Pause => json!({"type": "pause", "media": n}),
            Ask::Rate { rate } if rate.is_finite() => {
                json!({"type": "rate", "media": n, "rate": rate.clamp(0.5, 2.)})
            }
            Ask::Rate { .. } => return,
            Ask::Say { text } => {
                let text = clean(&text, 300);
                if text.is_empty() {
                    return;
                }
                let body = self.keys.seal(Kind::Body, &json!({ "text": text }));
                json!({"type": "say", "body": body})
            }
            Ask::React { kind, times } => {
                let mut react = json!({ "react": kind });
                if let Some(times) = times.filter(|n| *n > 1) {
                    react["times"] = json!(times.min(TIMES));
                }
                let body = self.keys.seal(Kind::Body, &react);
                json!({"type": "say", "body": body})
            }
            Ask::Check { on } => json!({"type": "check", "on": on}),
            Ask::Prepared { on } => json!({"type": "prepared", "on": on}),
            Ask::Admit { id } => json!({"type": "admit", "id": id}),
            Ask::Deny { id } => json!({"type": "deny", "id": id}),
            Ask::Kick { id } => json!({"type": "kick", "id": id}),
            Ask::Host { id } => json!({"type": "host", "id": id}),
            Ask::Room {
                door,
                control,
                editors,
                breaks,
            } => {
                let mut message = json!({"type": "room"});
                if let Some(door) = door {
                    message["door"] = json!(door);
                }
                if let Some(control) = control {
                    message["control"] = json!(control);
                }
                if let Some(editors) = editors {
                    message["editors"] = json!(editors);
                }
                if let Some(breaks) = breaks {
                    message["breaks"] = json!(breaks);
                }
                message
            }
            Ask::Card { me } => {
                let Some(mut card) = me.card.clean() else {
                    return;
                };
                let (photo, own) = self.photos.own(me.picture.as_deref());
                card.photo = photo;
                if let Some(own) = own {
                    self.show_photo(own);
                }
                json!({"type": "card", "body": self.keys.seal(Kind::Card, &json!(card))})
            }
            Ask::End => json!({"type": "end"}),
            Ask::Hello | Ask::Reactions { .. } => return,
        };
        self.send(message);
    }
    fn say_away(&self) {
        let (Some(missing), Some(state)) = (self.away, self.follower.state()) else {
            return;
        };
        if state.media.is_some() {
            let mut message = json!({"type": "status", "hold": state.hold, "player": "away"});
            if missing {
                message["match"] = json!("missing");
            }
            self.send(message);
        }
    }

    fn hear_player(&mut self, line: &Value, at: Instant) {
        if let Some(request) = pipe::request(line) {
            if let Ok(ask) = Ask::deserialize(request) {
                self.ask(ask);
            }
            return;
        }
        let start = self.start;
        let ms = |at: Instant| at.saturating_duration_since(start).as_secs_f64() * 1000.;
        let Some(pipe) = &mut self.pipe else { return };
        if let Some(event) = pipe.event(line, at, ms) {
            if let Player::Duration(duration) = event {
                self.duration = duration;
                // Whoever joins while the others watch has already said that this player is ready.
                if self.fits() != self.fits {
                    self.follower.report_again();
                }
            }
            self.follower.player(event, ms(at));
        }
    }
    /// The person closed the player, or it is closing to open another episode.
    fn player_left(&mut self) {
        if self.pipe.take().is_none() {
            return;
        }
        if self.follower.opened() == self.follower.n() {
            self.away = Some(false);
        }
        self.follower.detach();
        self.say_away();
        self.publish();
    }

    fn ask_time(&mut self) {
        self.clocks.remove(0);
        if self.clocks.is_empty() {
            self.clocks.push(Instant::now() + CLOCK);
        }
        let mut message = json!({"type": "clock", "t0": self.now()});
        if let Some(trip) = self.trip {
            message["rtt"] = json!(trip);
        }
        self.send(message);
    }
    /// Whether this copy lasts as long as the one that the room chose.
    fn fits(&self) -> Option<&'static str> {
        let theirs = self.view.episode.as_ref()?.episode.duration * 1000.;
        (theirs > 0. && self.duration > 0.).then(|| {
            if (theirs - self.duration).abs() > 2000. {
                "different"
            } else {
                "same"
            }
        })
    }
    fn carry_out(&mut self) {
        for out in std::mem::take(&mut self.follower.out) {
            let command = match out {
                Out::Room(mut message) => {
                    if message["type"] == "status" {
                        // The room doesn't wait for whoever stays with the last episode.
                        if self.away.is_some() && self.follower.opened() != self.follower.n() {
                            continue;
                        }
                        self.fits = self.fits();
                        if let Some(fits) = self.fits {
                            message["match"] = json!(fits);
                        }
                    }
                    self.send(message);
                    continue;
                }
                Out::Pause(on) => json!(["set_property", "pause", on]),
                Out::Speed(speed) => json!(["set_property", "speed", speed]),
                Out::Seek(to) => json!(["seek", to / 1000., "absolute+exact"]),
            };
            if let Some(pipe) = &self.pipe {
                pipe.command(command);
            }
        }
    }
}

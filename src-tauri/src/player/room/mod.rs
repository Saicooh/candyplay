//! Watching an episode together: joins the player's pipe, the room server and the rules in `follow.rs`.
mod follow;
mod link;

use follow::{Follower, Out, Player, State};
use link::News;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    sync::mpsc,
    time::{sleep, sleep_until},
};

const POLL: Duration = Duration::from_millis(200);
const CLOCK: Duration = Duration::from_secs(60);
/// Requests carry a number so that their answers can be told apart from the rest.
const POSITION: u64 = 1;
const FRAME: u64 = 2;
const PAUSED: u64 = 3;

pub struct Entry {
    /// `wss://…`, without a path.
    pub server: String,
    /// Without a code, a new room is created.
    pub code: Option<String>,
    /// The first message: `create` or `enter`.
    pub first: Value,
}

/// Follows the room until it ends or the player closes. `tell` receives what the screens have to know.
pub async fn run(
    pipe: &str,
    entry: Entry,
    mut orders: mpsc::UnboundedReceiver<Value>,
    mut tell: impl FnMut(&Value),
) -> std::io::Result<String> {
    let (reader, mut writer) = tokio::io::split(open(pipe).await?);
    let mut lines = BufReader::new(reader).lines();
    for (i, name) in ["pause", "speed", "paused-for-cache", "duration"]
        .iter()
        .enumerate()
    {
        send(
            &mut writer,
            json!({"command": ["observe_property", i + 1, name]}),
        )
        .await?;
    }
    let (to_link, from_here) = mpsc::unbounded_channel();
    let (to_here, mut news) = mpsc::unbounded_channel();
    tokio::spawn(link::run(
        entry.server,
        entry.code,
        entry.first,
        from_here,
        to_here,
    ));

    let start = Instant::now();
    let ms = |at: Instant| at.duration_since(start).as_secs_f64() * 1000.;
    let mut follower = Follower::default();
    let (mut asked, mut poll) = (Instant::now(), Instant::now());
    let mut clocks: Vec<Instant> = vec![];
    let mut trip = None;
    let mut silent = false;
    loop {
        let now = ms(Instant::now());
        let wake = follower.wake().filter(|at| *at > now);
        let wake = start + Duration::from_secs_f64(wake.unwrap_or(now + 1000.) / 1000.);
        tokio::select! {
            line = lines.next_line() => {
                let Ok(Some(line)) = line else { return Ok("closed".into()) };
                let at = Instant::now();
                let Ok(value) = serde_json::from_str::<Value>(&line) else { continue };
                // Without sound there is only the time of the frame on screen, which moves in steps.
                if value["request_id"] == POSITION {
                    silent = !value["data"].is_number();
                }
                if value["request_id"] == FRAME && !silent {
                    continue;
                }
                if let Some(event) = read(&value, ms(asked), ms(at)) {
                    follower.player(event, ms(at));
                }
            }
            message = news.recv() => match message {
                Some(News::Message(value, at)) => {
                    let at = ms(at);
                    match value["type"].as_str() {
                        Some("welcome") => {
                            follower.connected();
                            clocks = (0..5).map(|i| Instant::now() + i * Duration::from_millis(150)).collect();
                        }
                        Some("clock") => {
                            if let (Some(t0), Some(t1)) = (value["t0"].as_f64(), value["t1"].as_f64()) {
                                trip = Some(follower.clock(t0, t1, at));
                                follower.drive(at);
                            }
                        }
                        _ => {}
                    }
                    if let Ok(state) = State::deserialize(&value["state"]) {
                        follower.room(state, at);
                    }
                    tell(&value);
                }
                Some(News::Lost) => tell(&json!({"type": "lost"})),
                Some(News::Over(reason)) => return Ok(reason),
                None => return Ok("ended".into()),
            },
            order = orders.recv() => match order {
                Some(order) => drop(to_link.send(order)),
                None => return Ok("left".into()),
            },
            _ = sleep_until(poll.into()) => {
                poll = Instant::now() + POLL;
                asked = Instant::now();
                send(&mut writer, json!({"command": ["get_property", "audio-pts/full"], "request_id": POSITION})).await?;
                send(&mut writer, json!({"command": ["get_property", "time-pos/full"], "request_id": FRAME})).await?;
                send(&mut writer, json!({"command": ["get_property", "pause"], "request_id": PAUSED})).await?;
                follower.drive(now);
            }
            _ = sleep_until(wake.into()) => follower.drive(ms(Instant::now())),
        }
        if clocks.first().is_some_and(|at| *at <= Instant::now()) {
            clocks.remove(0);
            if clocks.is_empty() {
                clocks.push(Instant::now() + CLOCK);
            }
            let mut message = json!({"type": "clock", "t0": ms(Instant::now())});
            if let Some(trip) = trip {
                message["rtt"] = json!(trip);
            }
            let _ = to_link.send(message);
        }
        for out in std::mem::take(&mut follower.out) {
            let command = match out {
                Out::Room(message) => {
                    let _ = to_link.send(message);
                    continue;
                }
                Out::Pause(on) => json!(["set_property", "pause", on]),
                Out::Speed(speed) => json!(["set_property", "speed", speed]),
                Out::Seek(to) => json!(["seek", to / 1000., "absolute+exact"]),
            };
            send(&mut writer, json!({ "command": command })).await?;
        }
    }
}

fn read(value: &Value, asked: f64, now: f64) -> Option<Player> {
    let data = &value["data"];
    if (value["request_id"] == POSITION || value["request_id"] == FRAME) && value["event"].is_null()
    {
        return Some(Player::At(data.as_f64()? * 1000., (asked + now) / 2.));
    }
    if value["request_id"] == PAUSED && value["event"].is_null() {
        return Some(Player::Paused(data.as_bool()?));
    }
    match value["event"].as_str()? {
        "seek" => Some(Player::Seeking),
        "playback-restart" => Some(Player::Restarted),
        "property-change" => match value["name"].as_str()? {
            "pause" => Some(Player::Paused(data.as_bool()?)),
            "speed" => Some(Player::Speed(data.as_f64()?)),
            "paused-for-cache" => Some(Player::Starved(data.as_bool()?)),
            "duration" => Some(Player::Loaded {
                duration: data.as_f64()? * 1000.,
            }),
            _ => None,
        },
        _ => None,
    }
}

async fn send(pipe: &mut (impl AsyncWriteExt + Unpin), message: Value) -> std::io::Result<()> {
    pipe.write_all(format!("{message}\n").as_bytes()).await
}

/// mpv takes a moment to create it.
async fn open(pipe: &str) -> std::io::Result<NamedPipeClient> {
    let start = Instant::now();
    loop {
        match ClientOptions::new().open(pipe) {
            Err(_) if start.elapsed() < Duration::from_secs(8) => {
                sleep(Duration::from_millis(20)).await
            }
            result => return result,
        }
    }
}

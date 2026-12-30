//! mpv's own pipe. Reading and writing happen apart, so a player that hangs doesn't stop the room.
use super::follow::Player;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    sync::mpsc,
    time::sleep,
};

/// mpv takes a moment to create it, and longer if an antivirus looks at it first.
const OPENING: Duration = Duration::from_secs(20);
/// Messages that a hung mpv can leave unread.
const UNREAD: usize = 200;
const WATCHED: [&str; 6] = [
    "file-format",
    "duration",
    "pause",
    "speed",
    "paused-for-cache",
    "eof-reached",
];
/// Kinds of question. The number of each request is `4 * turn + kind`.
const POSITION: u64 = 0;
const FRAME: u64 = 1;
const PAUSED: u64 = 2;

pub enum News {
    Line(Value, Instant),
    Closed,
}
/// The player that is open now.
pub struct Pipe {
    /// Tells its news apart from those of the player before it.
    pub id: u64,
    to: mpsc::Sender<String>,
    turn: u64,
    asked: Instant,
    /// Answers that are still to come.
    due: u64,
    /// There is no sound to go by.
    silent: bool,
}

impl Pipe {
    pub fn open(name: String, id: u64, news: mpsc::UnboundedSender<(u64, News)>) -> Self {
        let (to, from) = mpsc::channel(UNREAD);
        tokio::spawn(async move {
            if let Some(pipe) = connect(&name).await {
                read(pipe, id, from, &news).await;
            }
            let _ = news.send((id, News::Closed));
        });
        let pipe = Self {
            id,
            to,
            turn: 0,
            asked: Instant::now(),
            due: 0,
            silent: false,
        };
        for (i, name) in WATCHED.iter().enumerate() {
            pipe.command(json!(["observe_property", i + 1, name]));
        }
        pipe
    }
    pub fn command(&self, command: Value) {
        self.send(json!({ "command": command }));
    }
    fn send(&self, message: Value) {
        let _ = self.to.try_send(format!("{message}\n"));
    }
    /// Speaks to the Lua controls.
    pub fn tell(&self, message: &Value) {
        self.command(json!([
            "script-message-to",
            "candy",
            "room",
            message.to_string()
        ]));
    }
    /// Asks for the position. While mpv is busy, one question is enough.
    pub fn ask(&mut self) {
        if self.due > 0 && self.asked.elapsed() < Duration::from_secs(5) {
            return;
        }
        self.turn += 1;
        self.asked = Instant::now();
        self.due = 3;
        for (kind, name) in [
            (POSITION, "audio-pts/full"),
            (FRAME, "time-pos/full"),
            (PAUSED, "pause"),
        ] {
            let id = 4 * self.turn + kind;
            self.send(json!({"command": ["get_property", name], "request_id": id}));
        }
    }
    /// What a line says about the player. `ms` turns an instant into the follower's time.
    pub fn event(
        &mut self,
        line: &Value,
        at: Instant,
        ms: impl Fn(Instant) -> f64,
    ) -> Option<Player> {
        let data = &line["data"];
        let Some(event) = line["event"].as_str() else {
            // Orders answer with request 0.
            let id = line["request_id"]
                .as_u64()
                .filter(|id| id / 4 == self.turn && *id >= 4)?;
            self.due = self.due.saturating_sub(1);
            let (asked, now) = (ms(self.asked), ms(at));
            if id % 4 == PAUSED {
                return Some(Player::Paused(data.as_bool()?, asked));
            }
            if id % 4 == POSITION {
                self.silent = !data.is_number();
            } else if !self.silent {
                // Without sound there is only the time of the frame on screen, which moves in steps.
                return None;
            }
            return Some(Player::At(data.as_f64()? * 1000., (asked + now) / 2.));
        };
        match event {
            "seek" => Some(Player::Seeking),
            "playback-restart" => Some(Player::Restarted),
            "property-change" => match line["name"].as_str()? {
                "file-format" => Some(Player::Open(data.is_string())),
                "duration" => Some(Player::Duration(data.as_f64()? * 1000.)),
                "pause" => Some(Player::Paused(data.as_bool()?, ms(at))),
                "speed" => Some(Player::Speed(data.as_f64()?)),
                "paused-for-cache" => Some(Player::Starved(data == true)),
                "eof-reached" => Some(Player::Ended(data == true)),
                _ => None,
            },
            _ => None,
        }
    }
}
/// What the Lua controls ask for.
pub fn request(line: &Value) -> Option<Value> {
    let args = line["args"]
        .as_array()
        .filter(|_| line["event"] == "client-message")?;
    match &args[..] {
        [name, message] if name == "candy-room" => serde_json::from_str(message.as_str()?).ok(),
        _ => None,
    }
}

async fn read(
    pipe: NamedPipeClient,
    id: u64,
    mut from: mpsc::Receiver<String>,
    news: &mpsc::UnboundedSender<(u64, News)>,
) {
    let (reader, mut writer) = tokio::io::split(pipe);
    // It ends when the player is forgotten, and mpv closing ends the loop below.
    tokio::spawn(async move {
        while let Some(line) = from.recv().await {
            if writer.write_all(line.as_bytes()).await.is_err() {
                break;
            }
        }
    });
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let now = Instant::now();
        let Ok(value) = serde_json::from_str(&line) else {
            continue;
        };
        if news.send((id, News::Line(value, now))).is_err() {
            break;
        }
    }
}
async fn connect(name: &str) -> Option<NamedPipeClient> {
    let start = Instant::now();
    loop {
        match ClientOptions::new().open(name) {
            Err(_) if start.elapsed() < OPENING => sleep(Duration::from_millis(20)).await,
            result => return result.ok(),
        }
    }
}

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
#[derive(Clone, Copy, PartialEq)]
enum What {
    Position,
    Frame,
    Paused,
    Speed,
}

pub enum News {
    Line(Value, Instant),
    Closed,
}
/// The player that is open now.
pub struct Pipe {
    /// Tells its news apart from those of the player before it.
    pub id: u64,
    to: mpsc::Sender<String>,
    /// Questions without an answer yet: number, what and when.
    asked: Vec<(u64, What, Instant)>,
    last: u64,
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
            asked: vec![],
            last: 0,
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
        match self.asked.first() {
            Some((_, _, at)) if at.elapsed() < Duration::from_secs(5) => return,
            _ => self.asked.clear(),
        }
        for what in [What::Position, What::Frame, What::Paused] {
            self.question(what);
        }
    }
    fn question(&mut self, what: What) {
        let name = match what {
            What::Position => "audio-pts/full",
            What::Frame => "time-pos/full",
            What::Paused => "pause",
            What::Speed => "speed",
        };
        // Orders have no number, so mpv answers them with 0.
        self.last += 1;
        self.asked.push((self.last, what, Instant::now()));
        self.send(json!({"command": ["get_property", name], "request_id": self.last}));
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
            let id = line["request_id"].as_u64()?;
            let place = self.asked.iter().position(|(n, ..)| *n == id)?;
            let (_, what, asked) = self.asked.remove(place);
            let (asked, now) = (ms(asked), ms(at));
            match what {
                What::Paused => return Some(Player::Paused(data.as_bool()?, asked)),
                What::Speed => return Some(Player::Speed(data.as_f64()?, asked)),
                What::Position => self.silent = !data.is_number(),
                // Without sound there is only the time of the frame on screen, which moves in steps.
                What::Frame if !self.silent => return None,
                What::Frame => {}
            }
            return Some(Player::At(data.as_f64()? * 1000., (asked + now) / 2.));
        };
        match event {
            "seek" => Some(Player::Seeking),
            "playback-restart" => Some(Player::Restarted),
            "property-change" => match line["name"].as_str()? {
                "file-format" => Some(Player::Open(data.is_string())),
                "duration" => Some(Player::Duration(data.as_f64()? * 1000.)),
                // It may be about the value before our last order, so ask what it is now.
                "pause" => {
                    self.question(What::Paused);
                    None
                }
                "speed" => {
                    self.question(What::Speed);
                    None
                }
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

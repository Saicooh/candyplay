//! The connection to the room server. It comes back by itself, as `server/PROTOCOL.md` asks.
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::{
    sync::mpsc,
    time::{interval, sleep, timeout, Instant},
};
use tokio_tungstenite::{
    connect_async_with_config,
    tungstenite::{http::Response, protocol::WebSocketConfig, Error, Message},
};

const PING: Duration = Duration::from_secs(20);
/// The server lets go of whoever is quiet for longer. `ASLEEP` in `follow.rs` depends on it.
const SILENT: Duration = Duration::from_secs(50);
const ANSWER: Duration = Duration::from_secs(10);

/// How long to insist on a server that has never answered.
const FIRST: Duration = Duration::from_secs(8);

pub struct Entry {
    /// `wss://…`, without a path.
    pub server: String,
    /// Without a code, a new room is created.
    pub code: Option<String>,
    /// The first message: `create` or `enter`.
    pub first: Value,
    /// To come in again if the place was lost, for example after the computer slept for a while.
    pub enter: Value,
}
#[derive(Debug)]
pub enum News {
    /// Goes with the time it arrived.
    Message(Value, std::time::Instant),
    Lost,
    /// It won't come back. The server's reason, or why it couldn't be reached.
    Over(String),
}

/// Whatever is in front of the server also answers with an error when the server is down.
fn is_ours(answer: &Response<Option<Vec<u8>>>) -> bool {
    let body = answer.body().as_deref().unwrap_or_default();
    serde_json::from_slice::<Value>(body).is_ok_and(|v| v["error"].is_string())
}

/// Ends when the room does, or when nobody is left to listen.
pub async fn run(
    entry: Entry,
    mut orders: mpsc::UnboundedReceiver<Value>,
    news: mpsc::UnboundedSender<News>,
) {
    let Entry {
        server,
        mut code,
        mut first,
        enter,
    } = entry;
    let (mut tries, mut entered, start) = (0, false, Instant::now());
    // What to say if it never works.
    let mut why = "unreachable";
    loop {
        let path = code.as_ref().map(|c| format!("/{c}")).unwrap_or_default();
        let url = format!("{server}/v1/rooms{path}");
        // A full room can include 32 sealed episode descriptions and their authors.
        let limits = WebSocketConfig::default()
            .max_message_size(Some(1 << 17))
            .max_frame_size(Some(1 << 17));
        match timeout(ANSWER, connect_async_with_config(&url, Some(limits), true)).await {
            Ok(Ok((mut socket, _))) => {
                // Whatever was asked for during the cut no longer applies.
                while orders.try_recv().is_ok() {}
                let mut sent = socket.send(Message::text(first.to_string())).await;
                let mut ping = interval(PING);
                let (mut pinged, mut answered) = (Instant::now(), true);
                while sent.is_ok() {
                    let late = !answered && pinged.elapsed() > ANSWER;
                    // The computer has been asleep.
                    if late || pinged.elapsed() > SILENT {
                        break;
                    }
                    tokio::select! {
                        _ = ping.tick() => {
                            if pinged.elapsed() > SILENT {
                                break;
                            }
                            (pinged, answered) = (Instant::now(), false);
                            sent = socket.send(Message::text("ping")).await;
                        }
                        _ = sleep(Duration::from_secs(1)) => {}
                        order = orders.recv() => match order {
                            Some(order) => sent = socket.send(Message::text(order.to_string())).await,
                            None => {
                                let _ = socket.send(Message::text(json!({"type": "leave"}).to_string())).await;
                                let _ = socket.close(None).await;
                                return;
                            }
                        },
                        message = socket.next() => {
                            let now = std::time::Instant::now();
                            let Some(Ok(message)) = message else { break };
                            let Message::Text(text) = message else { continue };
                            if text.as_str() == "pong" {
                                answered = true;
                                continue;
                            }
                            let Ok(value) = serde_json::from_str::<Value>(&text) else { continue };
                            match value["type"].as_str() {
                                Some("welcome") => {
                                    (tries, entered) = (0, true);
                                    code = value["code"].as_str().map(Into::into);
                                    first = json!({"type": "resume", "v": 1, "id": value["id"], "token": value["token"]});
                                }
                                Some("bye") => {
                                    let reason = value["reason"].as_str().unwrap_or_default();
                                    if matches!(reason, "silent" | "too-fast") {
                                        break;
                                    }
                                    // The room may still be there, although the place isn't.
                                    if reason == "no-seat" && first != enter {
                                        first = enter.clone();
                                        break;
                                    }
                                    let _ = news.send(News::Over(reason.into()));
                                    return;
                                }
                                // Somebody has to answer the door, so it isn't the server that fails.
                                Some("knocking") => (tries, entered) = (0, true),
                                _ => {}
                            }
                            if news.send(News::Message(value, now)).is_err() {
                                return;
                            }
                        }
                    }
                }
            }
            Ok(Err(Error::Http(answer))) => {
                why = match answer.status().as_u16() {
                    404 if code.is_some() && is_ours(&answer) => {
                        let _ = news.send(News::Over("no-room".into()));
                        return;
                    }
                    409 => "full",
                    429 => "slow-down",
                    503 if is_ours(&answer) => "busy",
                    _ => "unreachable",
                };
            }
            _ => why = "unreachable",
        }
        if !entered && start.elapsed() > FIRST {
            let _ = news.send(News::Over(why.into()));
            return;
        }
        if news.send(News::Lost).is_err() {
            return;
        }
        // Not everybody at once after a cut.
        let spread = u64::from(uuid::Uuid::new_v4().as_bytes()[0]);
        sleep(Duration::from_millis(
            (500 << tries.min(5)).min(14_000) + 4 * spread,
        ))
        .await;
        tries += 1;
    }
}

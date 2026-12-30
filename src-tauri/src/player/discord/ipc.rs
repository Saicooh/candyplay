use super::{layout::LOGO, APPLICATION_ID};
use serde_json::{json, Value};
use std::{io, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    sync::{watch, Mutex},
    time::{sleep, sleep_until, timeout, timeout_at, Instant},
};
use uuid::Uuid;

const DEADLINE: Duration = Duration::from_secs(5);

pub(super) fn open() -> Option<NamedPipeClient> {
    // Rehearsals talk to a pretend Discord, because the real one would show them on a profile.
    #[cfg(debug_assertions)]
    if let Ok(pipe) = std::env::var("CANDYPLAY_DISCORD") {
        return ClientOptions::new().open(pipe).ok();
    }
    (0..10).find_map(|i| {
        ClientOptions::new()
            .open(format!(r"\\.\pipe\discord-ipc-{i}"))
            .ok()
            .filter(same_session)
    })
}

/// Pipe names are shared by the whole computer, so another signed-in user can take Discord's.
fn same_session(pipe: &NamedPipeClient) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::{
        Pipes::GetNamedPipeServerSessionId, RemoteDesktop::ProcessIdToSessionId,
    };
    let (mut theirs, mut ours) = (0, 0);
    // The pipe handle stays open during the call.
    unsafe {
        GetNamedPipeServerSessionId(pipe.as_raw_handle() as _, &mut theirs) != 0
            && ProcessIdToSessionId(std::process::id(), &mut ours) != 0
            && theirs == ours
    }
}

/// Shows the activity after `wait`, until the sender is dropped.
pub fn publish(activity: Value, wait: Duration) -> watch::Sender<Value> {
    let (tx, rx) = watch::channel(activity);
    tauri::async_runtime::spawn(async move {
        sleep(wait).await;
        run(rx, open, DEADLINE).await;
    });
    tx
}

async fn run(
    mut rx: watch::Receiver<Value>,
    connect: impl Fn() -> Option<NamedPipeClient>,
    retry_after: Duration,
) {
    // Serialize sessions so the previous episode's cleanup cannot clear the new activity.
    static SESSION: Mutex<()> = Mutex::const_new(());
    let mut delay = retry_after;
    while rx.has_changed().is_ok() {
        {
            let _session = SESSION.lock().await;
            if rx.has_changed().is_err() {
                return;
            }
            if let Some(mut pipe) = connect() {
                if handshake(&mut pipe).await.is_ok() {
                    delay = retry_after;
                    if serve(pipe, &mut rx).await.is_ok() {
                        return;
                    }
                }
            }
        }
        let retry = Instant::now() + delay;
        delay = (delay * 2).min(Duration::from_secs(60));
        // Keep the retry deadline fixed across pause and seek events.
        while let Ok(changed) = timeout_at(retry, rx.changed()).await {
            if changed.is_err() {
                return;
            }
        }
    }
}

async fn write(pipe: &mut (impl AsyncWrite + Unpin), op: u32, body: &Value) -> io::Result<()> {
    let data = serde_json::to_vec(body)?;
    let mut packet = Vec::with_capacity(8 + data.len());
    packet.extend_from_slice(&op.to_le_bytes());
    packet.extend_from_slice(&(data.len() as u32).to_le_bytes());
    packet.extend_from_slice(&data);
    timeout(DEADLINE, pipe.write_all(&packet)).await?
}

async fn read(pipe: &mut (impl AsyncRead + Unpin)) -> io::Result<(u32, Value)> {
    let op = pipe.read_u32_le().await?;
    let size = pipe.read_u32_le().await?;
    if size > 1024 * 1024 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut data = vec![0; size as usize];
    pipe.read_exact(&mut data).await?;
    Ok((op, serde_json::from_slice(&data)?))
}

fn command(activity: Option<Value>) -> Value {
    let mut args = json!({"pid": std::process::id()});
    if let Some(activity) = activity {
        args["activity"] = activity;
    }
    json!({"cmd":"SET_ACTIVITY", "args":args, "nonce":Uuid::new_v4().to_string()})
}

pub(super) async fn handshake(pipe: &mut NamedPipeClient) -> io::Result<()> {
    write(pipe, 0, &json!({"v":1, "client_id":APPLICATION_ID})).await?;
    let deadline = Instant::now() + DEADLINE;
    loop {
        let (op, body) = timeout_at(deadline, read(pipe)).await??;
        match op {
            1 if body["evt"] == "READY" => return Ok(()),
            3 => write(pipe, 4, &body).await?,
            _ => return Err(io::ErrorKind::ConnectionRefused.into()),
        }
    }
}

async fn serve(stream: NamedPipeClient, rx: &mut watch::Receiver<Value>) -> io::Result<()> {
    let mut pipe = BufReader::new(stream);
    let mut pending = None;
    let mut deadline = Instant::now();
    let mut dirty = true;
    let mut text_only = false;
    let mut rejected_poster = None;
    loop {
        if rx.has_changed().is_err() {
            write(&mut pipe, 1, &command(None)).await?;
            return Ok(());
        }
        if dirty && pending.is_none() {
            let mut activity = rx.borrow_and_update().clone();
            if text_only {
                if let Some(obj) = activity.as_object_mut() {
                    obj.remove("assets");
                    obj.remove("buttons");
                }
            } else if rejected_poster.as_ref() == Some(&activity["assets"]["large_image"]) {
                activity["assets"]["large_image"] = json!(LOGO.as_str());
            }
            let packet = command(Some(activity));
            write(&mut pipe, 1, &packet).await?;
            pending = Some((
                packet["nonce"].clone(),
                packet["args"]["activity"]["assets"]["large_image"].clone(),
            ));
            deadline = Instant::now() + DEADLINE;
            dirty = false;
        }
        tokio::select! {
            _ = rx.changed() => dirty = true,
            _ = sleep_until(deadline), if pending.is_some() => {
                return Err(io::ErrorKind::TimedOut.into());
            }
            // Wait for data in select! so an activity change cannot interrupt a partial packet read.
            bytes = pipe.fill_buf() => {
                if bytes?.is_empty() {
                    return Err(io::ErrorKind::UnexpectedEof.into());
                }
                let (op, body) = timeout(DEADLINE, read(&mut pipe)).await??;
                match op {
                    3 => write(&mut pipe, 4, &body).await?,
                    4 => {}
                    1 if pending.as_ref().is_some_and(|(nonce, _)| nonce == &body["nonce"]) => {
                        let (_, poster) = pending.take().unwrap();
                        if body["evt"] == "ERROR" {
                            if !poster.is_string() {
                                return Err(io::ErrorKind::InvalidData.into());
                            }
                            if poster == LOGO.as_str() {
                                text_only = true;
                            } else {
                                rejected_poster = Some(poster);
                            }
                            dirty = true;
                        }
                    }
                    1 => {}
                    _ => return Err(io::ErrorKind::ConnectionAborted.into()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::windows::named_pipe::ServerOptions;

    #[tokio::test]
    async fn discord_session() {
        let name = format!(r"\\.\pipe\candyplay-test-{}", Uuid::new_v4());
        let mut server = ServerOptions::new().create(&name).unwrap();
        let mut pipe = ClientOptions::new().open(&name).unwrap();
        server.connect().await.unwrap();
        let first = json!({"details":"星空", "type":3});
        let (tx, mut rx) = watch::channel(first.clone());
        let client = tokio::spawn(async move {
            handshake(&mut pipe).await?;
            serve(pipe, &mut rx).await
        });
        timeout(DEADLINE, async {
            assert_eq!(
                read(&mut server).await.unwrap(),
                (0, json!({"v":1,"client_id":APPLICATION_ID}))
            );
            write(&mut server, 1, &json!({"evt":"READY"}))
                .await
                .unwrap();
            let (op, msg) = read(&mut server).await.unwrap();
            assert_eq!(op, 1);
            assert_eq!(msg["cmd"], "SET_ACTIVITY");
            assert_eq!(msg["args"]["activity"], first);
            assert_eq!(msg["args"]["pid"], std::process::id());
            tx.send(json!({"state":"old"})).unwrap();
            tx.send(json!({"state":"paused"})).unwrap();
            write(&mut server, 1, &json!({"nonce":"otro"}))
                .await
                .unwrap();
            write(&mut server, 3, &json!({"ping":42})).await.unwrap();
            assert_eq!(read(&mut server).await.unwrap(), (4, json!({"ping":42})));
            write(&mut server, 1, &json!({"nonce":msg["nonce"]}))
                .await
                .unwrap();
            let (_, next) = read(&mut server).await.unwrap();
            assert_eq!(next["args"]["activity"]["state"], "paused");
            drop(tx);
            let (_, clear) = read(&mut server).await.unwrap();
            assert_eq!(clear["cmd"], "SET_ACTIVITY");
            assert_eq!(clear["args"], json!({"pid":std::process::id()}));
            client.await.unwrap().unwrap();
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn reconnects_with_latest_card_and_falls_back_to_text() {
        let name = format!(r"\\.\pipe\candyplay-test-{}", Uuid::new_v4());
        let path = name.clone();
        let connect = move || ClientOptions::new().open(&path).ok();
        let (tx, rx) = watch::channel(json!({"details":"Serie"}));
        let client = tokio::spawn(run(rx, connect, Duration::from_millis(10)));
        timeout(DEADLINE, async {
            let mut first = ServerOptions::new().create(&name).unwrap();
            first.connect().await.unwrap();
            assert_eq!(read(&mut first).await.unwrap().0, 0);
            write(&mut first, 1, &json!({"evt":"READY"})).await.unwrap();
            assert_eq!(
                read(&mut first).await.unwrap().1["args"]["activity"]["details"],
                "Serie"
            );
            drop(first);
            let next = json!({"details":"Otra serie", "assets":{"large_image":"rejected","small_text":"Playing"}});
            tx.send(next.clone()).unwrap();
            let mut second = ServerOptions::new().create(&name).unwrap();
            second.connect().await.unwrap();
            assert_eq!(read(&mut second).await.unwrap().0, 0);
            write(&mut second, 1, &json!({"evt":"READY"}))
                .await
                .unwrap();
            let (_, packet) = read(&mut second).await.unwrap();
            assert_eq!(packet["args"]["activity"], next);
            write(
                &mut second,
                1,
                &json!({"nonce":packet["nonce"],"evt":"ERROR"}),
            )
            .await
            .unwrap();
            let (_, retry) = read(&mut second).await.unwrap();
            assert_eq!(retry["args"]["activity"]["assets"]["large_image"], LOGO.as_str());
            assert_eq!(retry["args"]["activity"]["assets"]["small_text"], "Playing");
            write(&mut second, 1, &json!({"nonce":retry["nonce"],"evt":"ERROR"})).await.unwrap();
            let (_, text) = read(&mut second).await.unwrap();
            assert_eq!(text["args"]["activity"], json!({"details":"Otra serie"}));
            drop(tx);
            assert!(read(&mut second).await.unwrap().1["args"]
                .get("activity")
                .is_none());
            client.await.unwrap();
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn rejects_an_oversized_frame_before_reading_the_body() {
        let mut bytes = &[1, 0, 0, 0, 255, 255, 255, 255][..];
        assert_eq!(
            read(&mut bytes).await.unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}

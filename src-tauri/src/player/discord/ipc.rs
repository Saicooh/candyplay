use super::{
    layout::{self, FALLBACK, LOGO},
    APPLICATION_ID,
};
use serde_json::{json, Value};
use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    sync::{mpsc, watch, Mutex},
    time::{sleep, sleep_until, timeout, timeout_at, Instant},
};
use uuid::Uuid;

const DEADLINE: Duration = Duration::from_secs(5);
static CONNECTED: AtomicBool = AtomicBool::new(false);

pub(super) fn connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

pub(super) fn open() -> Option<NamedPipeClient> {
    // Rehearsals talk to a pretend Discord, because the real one would show them on a profile.
    #[cfg(debug_assertions)]
    if let Ok(pipe) = std::env::var("CANDYPLAY_DISCORD") {
        return ClientOptions::new().open(pipe).ok();
    }
    // Other clients may own the first pipe but support only SET_ACTIVITY.
    let mut fallback = None;
    for i in 0..10 {
        let Some(pipe) = ClientOptions::new()
            .open(format!(r"\\.\pipe\discord-ipc-{i}"))
            .ok()
            .filter(same_session)
        else {
            continue;
        };
        if desktop(&pipe) {
            return Some(pipe);
        }
        fallback.get_or_insert(pipe);
    }
    fallback
}

// A selection hint, not an identity or security check.
fn desktop(pipe: &NamedPipeClient) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::{
            Pipes::GetNamedPipeServerProcessId,
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    };
    let mut pid = 0;
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    // The pipe remains open, and the process handle is released even if the query fails.
    unsafe {
        if GetNamedPipeServerProcessId(pipe.as_raw_handle() as _, &mut pid) == 0 {
            return false;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let ok = QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(handle);
        if ok == 0 {
            return false;
        }
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    matches!(
        path.rsplit('\\')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "discord.exe" | "discordptb.exe" | "discordcanary.exe" | "discorddevelopment.exe"
    )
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

/// One RPC connection stays subscribed between episodes, including in the library.
/// An idle listener must never set an activity.
pub fn connect(on_join: impl Fn(String) + Send + Sync + 'static) -> watch::Sender<Value> {
    let (tx, rx) = watch::channel(Value::Null);
    tauri::async_runtime::spawn(run(rx, open, DEADLINE, on_join));
    tx
}

/// Shows the activity after `wait`, until the sender is dropped.
pub fn publish(
    client: &watch::Sender<Value>,
    activity: Value,
    wait: Duration,
) -> watch::Sender<Value> {
    let (tx, mut rx) = watch::channel(activity);
    let client = client.clone();
    tauri::async_runtime::spawn(async move {
        // The previous episode's cleanup must not clear the next activity.
        static SESSION: Mutex<()> = Mutex::const_new(());
        sleep(wait).await;
        let _session = SESSION.lock().await;
        if rx.has_changed().is_err() {
            return;
        }
        loop {
            client.send_replace(rx.borrow_and_update().clone());
            if rx.changed().await.is_err() {
                client.send_replace(Value::Null);
                return;
            }
        }
    });
    tx
}

async fn run(
    mut rx: watch::Receiver<Value>,
    connect: impl Fn() -> Option<NamedPipeClient>,
    retry_after: Duration,
    on_join: impl Fn(String) + Send + Sync,
) {
    let mut delay = retry_after;
    while rx.has_changed().is_ok() {
        if let Some(mut pipe) = connect() {
            if handshake(&mut pipe).await.is_ok() {
                delay = retry_after;
                CONNECTED.store(true, Ordering::Relaxed);
                let served = serve(pipe, &mut rx, &on_join, crate::artwork::discord_shows).await;
                CONNECTED.store(false, Ordering::Relaxed);
                if served.is_ok() {
                    return;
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
            // Discord may have started since the last attempt in the library.
            if !rx.borrow().is_null() && delay > retry_after * 2 {
                delay = retry_after;
                break;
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

fn subscribe() -> Value {
    json!({"cmd":"SUBSCRIBE", "evt":"ACTIVITY_JOIN", "nonce":Uuid::new_v4().to_string()})
}

/// A successful handshake alone doesn't mean this client supports Discord invites.
pub(super) async fn check_invites(pipe: &mut NamedPipeClient) -> io::Result<bool> {
    let packet = subscribe();
    write(pipe, 1, &packet).await?;
    let deadline = Instant::now() + DEADLINE;
    loop {
        let (op, body) = timeout_at(deadline, read(pipe)).await??;
        match op {
            3 => write(pipe, 4, &body).await?,
            1 if body["nonce"] == packet["nonce"] => {
                return Ok(body["cmd"] == "SUBSCRIBE" && body["evt"] != "ERROR");
            }
            1 | 4 => (),
            _ => return Err(io::ErrorKind::ConnectionAborted.into()),
        }
    }
}

pub(in crate::player) fn invitation(body: &Value) -> Option<String> {
    if body["cmd"] != "DISPATCH" || body["evt"] != "ACTIVITY_JOIN" {
        return None;
    }
    let link = body["data"]["secret"].as_str()?;
    crate::room::discord_link(link).then(|| link.to_owned())
}

async fn serve(
    stream: NamedPipeClient,
    rx: &mut watch::Receiver<Value>,
    on_join: &impl Fn(String),
    shows: fn(&str) -> bool,
) -> io::Result<()> {
    let mut pipe = BufReader::new(stream);
    let subscription = subscribe();
    write(&mut pipe, 1, &subscription).await?;
    let mut pending = None;
    let mut deadline = Instant::now();
    let mut dirty = !rx.borrow_and_update().is_null();
    let mut active = false;
    let mut buttons_only = false;
    let mut text_only = false;
    let mut rejected: Vec<Value> = Vec::new();
    let mut last_check = Value::Null;
    let (checked, mut checks) = mpsc::unbounded_channel::<(Value, bool)>();
    loop {
        if rx.has_changed().is_err() {
            if active {
                write(&mut pipe, 1, &command(None)).await?;
            }
            return Ok(());
        }
        if dirty && pending.is_none() {
            let mut activity = rx.borrow_and_update().clone();
            let fallback = activity.as_object_mut().and_then(|a| a.remove(FALLBACK));
            let thumbnail = fallback.is_some();
            if buttons_only {
                layout::use_button(&mut activity);
            }
            if text_only {
                if let Some(obj) = activity.as_object_mut() {
                    obj.remove("assets");
                    obj.remove("buttons");
                }
            } else if rejected.contains(&activity["assets"]["large_image"]) {
                activity["assets"]["large_image"] = fallback
                    .filter(|poster| !rejected.contains(poster))
                    .unwrap_or_else(|| json!(LOGO.as_str()));
            }
            active = !activity.is_null();
            if !active {
                write(&mut pipe, 1, &command(None)).await?;
                dirty = false;
                continue;
            }
            let native = activity["secrets"]["join"].is_string();
            let packet = command(Some(activity));
            write(&mut pipe, 1, &packet).await?;
            pending = Some((
                packet["nonce"].clone(),
                packet["args"]["activity"]["assets"]["large_image"].clone(),
                native,
                thumbnail,
            ));
            deadline = Instant::now() + DEADLINE;
            dirty = false;
        }
        tokio::select! {
            _ = rx.changed() => dirty = true,
            _ = sleep_until(deadline), if pending.is_some() => {
                return Err(io::ErrorKind::TimedOut.into());
            }
            Some((image, shown)) = checks.recv() => if !shown {
                rejected.push(image);
                // Discord can keep the broken image when only that changes.
                write(&mut pipe, 1, &command(None)).await?;
                dirty = !rx.borrow().is_null();
            },
            // Wait for data in select! so an activity change cannot interrupt a partial packet read.
            bytes = pipe.fill_buf() => {
                if bytes?.is_empty() {
                    return Err(io::ErrorKind::UnexpectedEof.into());
                }
                let (op, body) = timeout(DEADLINE, read(&mut pipe)).await??;
                match op {
                    3 => write(&mut pipe, 4, &body).await?,
                    4 => {}
                    1 if body["nonce"] == subscription["nonce"] => {
                        if body["evt"] == "ERROR" {
                            buttons_only = true;
                            dirty |= rx.borrow()["secrets"]["join"].is_string();
                        }
                    }
                    1 if pending.as_ref().is_some_and(|(nonce, ..)| nonce == &body["nonce"]) => {
                        let (_, poster, native, thumbnail) = pending.take().unwrap();
                        if body["evt"] == "ERROR" {
                            if native {
                                buttons_only = true;
                                dirty = true;
                                continue;
                            }
                            if !poster.is_string() {
                                return Err(io::ErrorKind::InvalidData.into());
                            }
                            if poster == LOGO.as_str() {
                                text_only = true;
                            } else {
                                rejected.push(poster);
                            }
                            dirty = true;
                        } else if let Some(asset) = body["data"]["assets"]["large_image"]
                            .as_str()
                            .filter(|_| thumbnail && last_check != poster)
                        {
                            last_check = poster.clone();
                            let (checked, asset) = (checked.clone(), asset.to_owned());
                            tokio::task::spawn_blocking(move || {
                                let _ = checked.send((poster, shows(&asset)));
                            });
                        }
                    }
                    1 => {
                        if let Some(link) = invitation(&body) {
                            on_join(link);
                        }
                    }
                    _ => return Err(io::ErrorKind::ConnectionAborted.into()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    const LINK: &str = "https://rooms.example.org/r/ABCDEFGH#JKMNPQRS";

    async fn subscribed(server: &mut NamedPipeServer) {
        let (op, packet) = read(server).await.unwrap();
        assert_eq!(op, 1);
        assert_eq!(packet["cmd"], "SUBSCRIBE");
        assert_eq!(packet["evt"], "ACTIVITY_JOIN");
        write(
            server,
            1,
            &json!({"cmd":"SUBSCRIBE","data":{"evt":"ACTIVITY_JOIN"},"nonce":packet["nonce"]}),
        )
        .await
        .unwrap();
    }

    #[test]
    fn only_canonical_room_links_from_accepted_invites() {
        let dispatch = |secret: &str| json!({"cmd":"DISPATCH", "evt":"ACTIVITY_JOIN","data":{"secret":secret}});
        assert_eq!(invitation(&dispatch(LINK)).as_deref(), Some(LINK));
        for invalid in [
            "javascript:alert(1)",
            "https://example.org",
            "ABCDEFGHJKMNPQRS",
            "https://rooms.example.org/r/ABCDEFGH?other=1#JKMNPQRS",
            "https://rooms.example.org/r/ABCDEFGH#JKMNPQR0",
            "file://local/r/ABCDEFGH#JKMNPQRS",
        ] {
            assert!(invitation(&dispatch(invalid)).is_none());
        }
        let mut other = dispatch(LINK);
        other["evt"] = json!("ACTIVITY_JOIN_REQUEST");
        assert!(invitation(&other).is_none());
        other["evt"] = json!("ACTIVITY_JOIN");
        other["cmd"] = json!("SUBSCRIBE");
        assert!(invitation(&other).is_none());
    }

    #[tokio::test]
    async fn receives_in_library_and_during_playback_without_publishing_at_rest() {
        let name = format!(r"\\.\pipe\candyplay-test-{}", Uuid::new_v4());
        let mut server = ServerOptions::new().create(&name).unwrap();
        let pipe = ClientOptions::new().open(&name).unwrap();
        server.connect().await.unwrap();
        let (tx, mut rx) = watch::channel(Value::Null);
        let (send, mut joins) = tokio::sync::mpsc::unbounded_channel();
        let client = tokio::spawn(async move {
            serve(pipe, &mut rx, &move |link| send.send(link).unwrap(), |_| {
                true
            })
            .await
        });
        timeout(DEADLINE, async {
            subscribed(&mut server).await;
            let event = json!({"cmd":"DISPATCH","evt":"ACTIVITY_JOIN","data":{"secret":LINK}});
            write(&mut server, 1, &event).await.unwrap();
            assert_eq!(joins.recv().await.as_deref(), Some(LINK));
            tx.send(json!({"type":0,"secrets":{"join":LINK},"party":{"id":"abc","size":[1,16],"privacy":1}})).unwrap();
            let (_, activity) = read(&mut server).await.unwrap();
            assert_eq!(activity["args"]["activity"]["secrets"]["join"], LINK);
            write(&mut server, 1, &event).await.unwrap();
            assert_eq!(joins.recv().await.as_deref(), Some(LINK));
            // If the client rejects a native invite, fall back to the previous profile button.
            write(&mut server, 1, &json!({"nonce":activity["nonce"],"evt":"ERROR"})).await.unwrap();
            let (_, fallback) = read(&mut server).await.unwrap();
            let card = &fallback["args"]["activity"];
            assert!(card.get("secrets").is_none());
            assert_eq!(card["buttons"][0]["url"], LINK);
            write(&mut server, 1, &json!({"nonce":fallback["nonce"]})).await.unwrap();
            tx.send(Value::Null).unwrap();
            let (_, cleared) = read(&mut server).await.unwrap();
            assert_eq!(cleared["args"], json!({"pid":std::process::id()}));
            write(&mut server, 1, &event).await.unwrap();
            assert_eq!(joins.recv().await.as_deref(), Some(LINK));
            drop(tx);
            client.await.unwrap().unwrap();
        }).await.unwrap();
    }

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
            serve(pipe, &mut rx, &|_| {}, |_| true).await
        });
        timeout(DEADLINE, async {
            assert_eq!(
                read(&mut server).await.unwrap(),
                (0, json!({"v":1,"client_id":APPLICATION_ID}))
            );
            write(&mut server, 1, &json!({"evt":"READY"}))
                .await
                .unwrap();
            subscribed(&mut server).await;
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
    async fn an_image_that_discord_cannot_show_gives_way_to_the_poster() {
        let name = format!(r"\\.\pipe\candyplay-test-{}", Uuid::new_v4());
        let mut server = ServerOptions::new().create(&name).unwrap();
        let pipe = ClientOptions::new().open(&name).unwrap();
        server.connect().await.unwrap();
        let card =
            json!({"details":"Serie", "assets":{"large_image":"frame"}, "fallback":"poster"});
        let (tx, mut rx) = watch::channel(card);
        let client = tokio::spawn(async move { serve(pipe, &mut rx, &|_| {}, |_| false).await });
        timeout(DEADLINE, async {
            subscribed(&mut server).await;
            let (_, first) = read(&mut server).await.unwrap();
            let shown = &first["args"]["activity"];
            assert_eq!(shown["assets"]["large_image"], "frame");
            assert!(shown.get("fallback").is_none());
            let asset = json!({"assets":{"large_image":"mp:external/a"}});
            write(
                &mut server,
                1,
                &json!({"nonce":first["nonce"], "data":asset}),
            )
            .await
            .unwrap();
            let (_, cleared) = read(&mut server).await.unwrap();
            assert!(cleared["args"].get("activity").is_none());
            let (_, next) = read(&mut server).await.unwrap();
            assert_eq!(next["args"]["activity"]["assets"]["large_image"], "poster");
            drop(tx);
            write(&mut server, 1, &json!({"nonce":next["nonce"]}))
                .await
                .unwrap();
            let _ = read(&mut server).await;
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
        let client = tokio::spawn(run(rx, connect, Duration::from_millis(10), |_| {}));
        timeout(DEADLINE, async {
            let mut first = ServerOptions::new().create(&name).unwrap();
            first.connect().await.unwrap();
            assert_eq!(read(&mut first).await.unwrap().0, 0);
            write(&mut first, 1, &json!({"evt":"READY"})).await.unwrap();
            subscribed(&mut first).await;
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
            subscribed(&mut second).await;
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

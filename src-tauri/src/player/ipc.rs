//! mpv's newline-delimited JSON protocol. Hand the child an already connected
//! endpoint as stdin. No listening socket or public mpv command server remains.
use super::{host::View, Report};
use crate::catalog::{err, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs::File,
    io::{self, Read, Write},
    process::Command,
    sync::{
        mpsc::{sync_channel, Receiver, SyncSender},
        Mutex,
    },
};

pub(super) enum Event {
    Status(Box<Report>),
    Room(Value),
    Window(View),
    Title(String),
    Cast,
    Subtitle,
}

fn event(line: &[u8]) -> Option<Event> {
    let message: Value = serde_json::from_slice(line).ok()?;
    if message.get("request_id").is_some()
        || matches!(
            message["event"].as_str(),
            Some("property-change" | "playback-restart" | "seek" | "file-loaded" | "end-file")
        )
        || message["args"][0] == "candy-ask"
    {
        return Some(Event::Room(message));
    }
    if message["event"] != "client-message" {
        return None;
    }
    let args = message["args"].as_array()?;
    let data = args.get(1)?.as_str()?;
    match args.first()?.as_str()? {
        "candy-status" => Some(Event::Status(serde_json::from_str(data).ok()?)),
        "candy-window" => Some(Event::Window(serde_json::from_str(data).ok()?)),
        "candy-title" => Some(Event::Title(serde_json::from_str(data).ok()?)),
        "candy-request-cast" => Some(Event::Cast),
        "candy-subtitle" => Some(Event::Subtitle),
        _ => None,
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", content = "value", rename_all = "camelCase")]
pub enum Control {
    Pause(bool),
    Seek(f64),
    Speed(f64),
}
impl Control {
    pub(super) fn command(self) -> Option<Value> {
        match self {
            Self::Pause(on) => Some(json!(["set_property", "pause", on])),
            Self::Seek(at) if at.is_finite() && at >= 0. => {
                Some(json!(["seek", at, "absolute+exact"]))
            }
            Self::Speed(rate) if (0.5..=2.).contains(&rate) => {
                Some(json!(["set_property", "speed", rate]))
            }
            _ => None,
        }
    }
}

// A command queued for one player must never reach the next episode.
static ACTIVE: Mutex<Option<(String, SyncSender<Value>)>> = Mutex::new(None);

pub(super) struct Active {
    pub token: String,
    queue: Receiver<Value>,
}
impl Active {
    pub fn new() -> Result<Self> {
        let token = uuid::Uuid::new_v4().to_string();
        let (sender, queue) = sync_channel(16);
        *ACTIVE.lock().map_err(err)? = Some((token.clone(), sender));
        Ok(Self { token, queue })
    }
    pub fn forward(&self, channel: &mut Channel) -> Result<()> {
        for cmd in self.queue.try_iter().take(16) {
            channel.send(cmd)?;
        }
        Ok(())
    }
}
impl Drop for Active {
    fn drop(&mut self) {
        if let Ok(mut active) = ACTIVE.lock() {
            if active
                .as_ref()
                .is_some_and(|(token, _)| token == &self.token)
            {
                active.take();
            }
        }
    }
}

#[tauri::command]
pub fn control_playback(token: String, control: Control) -> Result<bool> {
    let Some(command) = control.command() else {
        return Ok(false);
    };
    let active = ACTIVE.lock().map_err(err)?;
    Ok(active
        .as_ref()
        .is_some_and(|(current, tx)| *current == token && tx.try_send(command).is_ok()))
}

pub(super) struct Channel {
    file: File,
    pending: Vec<u8>,
    input: Vec<u8>,
}

#[cfg(windows)]
fn pair(cmd: &mut Command) -> io::Result<File> {
    use std::{
        fs::OpenOptions,
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::Stdio,
        ptr::null,
    };
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        Storage::FileSystem::{
            FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX,
        },
        System::Pipes::{
            CreateNamedPipeW, SetNamedPipeHandleState, PIPE_NOWAIT, PIPE_REJECT_REMOTE_CLIENTS,
        },
    };
    let name = format!(r"\\.\pipe\candyplay-{}", uuid::Uuid::new_v4());
    let path: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: the name is NUL terminated. Transfer ownership of the only
    // instance to Stdio so Command handles inheritance only during spawn.
    let server = unsafe {
        let h = CreateNamedPipeW(
            path.as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
            PIPE_REJECT_REMOTE_CLIENTS,
            1,
            262144,
            65536,
            0,
            null(),
        );
        if h == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        OwnedHandle::from_raw_handle(h)
    };
    let file = OpenOptions::new().read(true).write(true).open(name)?;
    // SAFETY: the client stays open throughout this synchronous call. mpv
    // uses overlapped I/O on its own end. Neither end blocks the host window.
    if unsafe { SetNamedPipeHandleState(file.as_raw_handle(), &PIPE_NOWAIT, null(), null()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    cmd.stdin(Stdio::from(server))
        .arg("--input-ipc-client=fd://0");
    Ok(file)
}
#[cfg(not(windows))]
fn pair(_: &mut Command) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

/// ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED or a broken pipe: mpv is closing its end.
fn closing(e: &io::Error) -> bool {
    matches!(e.raw_os_error(), Some(232 | 233)) || e.kind() == io::ErrorKind::BrokenPipe
}

impl Channel {
    pub fn attach(cmd: &mut Command) -> Result<Self> {
        Ok(Self {
            file: pair(cmd).map_err(err)?,
            input: Vec::new(),
            pending: Vec::new(),
        })
    }
    pub fn send(&mut self, command: Value) -> Result<()> {
        self.send_message(json!({"command":command}))
    }
    pub fn send_message(&mut self, message: Value) -> Result<()> {
        let data = message.to_string();
        if self.pending.len() + data.len() > 256 * 1024 {
            return Err(io::Error::from(io::ErrorKind::WouldBlock).to_string());
        }
        self.pending.extend(data.bytes());
        self.pending.push(b'\n');
        self.flush()
    }
    fn flush(&mut self) -> Result<()> {
        if !self.pending.is_empty() {
            match self.file.write(&self.pending) {
                Ok(n) => drop(self.pending.drain(..n)),
                // Nobody is left to read it. Whoever watches the process sees it end.
                Err(e) if closing(&e) => self.pending.clear(),
                Err(e) => return Err(err(e)),
            }
        }
        Ok(())
    }
    pub fn receive(&mut self) -> Result<Vec<Event>> {
        let mut events = vec![];
        let mut buf = [0u8; 16384];
        // Bound the work per frame. IPC can split one report across several reads.
        for _ in 0..64 {
            match self.file.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    self.input.extend_from_slice(&buf[..n]);
                    let mut start = 0;
                    for (i, &byte) in self.input.iter().enumerate().skip(self.input.len() - n) {
                        if byte == b'\n' {
                            if let Some(msg) = event(&self.input[start..i]) {
                                events.push(msg);
                            }
                            start = i + 1;
                        }
                    }
                    self.input.drain(..start);
                    if self.input.len() > 8 * 1024 * 1024 {
                        return Err(io::Error::from(io::ErrorKind::InvalidData).to_string());
                    }
                }
                // An idle PIPE_NOWAIT client answers the same as one that is closing.
                Err(e) if closing(&e) => break,
                Err(e) => return Err(err(e)),
            }
        }
        self.flush()?;
        Ok(events)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::child::Worker;
    use std::time::{Duration, Instant};

    #[test]
    fn commands_are_scoped_to_the_current_public_session() {
        let active = Active::new().unwrap();
        let token = active.token.clone();
        assert!(!control_playback("old".into(), Control::Pause(true)).unwrap());
        assert!(!control_playback(token.clone(), Control::Seek(-1.)).unwrap());
        assert!(!control_playback(token.clone(), Control::Speed(3.)).unwrap());
        assert!(control_playback(token.clone(), Control::Pause(true)).unwrap());
        assert_eq!(
            active.queue.try_recv().unwrap(),
            json!(["set_property", "pause", true])
        );
        drop(active);
        assert!(!control_playback(token, Control::Pause(false)).unwrap());
    }

    /// A room never stops sending, and mpv closes its end a moment before it exits.
    #[test]
    fn what_is_sent_while_mpv_closes_is_not_an_error() {
        let Ok(executable) = super::super::executable() else {
            return;
        };
        for _ in 0..3 {
            let mut cmd = Command::new(&executable);
            cmd.args([
                "--no-config",
                "--no-terminal",
                "--idle=yes",
                "--force-window=no",
                "--vo=null",
                "--ao=null",
            ]);
            let mut ipc = Channel::attach(&mut cmd).unwrap();
            let mut child = Worker::spawn(&mut cmd).unwrap();
            drop(cmd);
            ipc.send(json!(["quit"])).unwrap();
            let start = Instant::now();
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                ipc.send(json!(["get_property", "time-pos"])).unwrap();
                ipc.receive().unwrap();
                // Poll as a player would. A tight loop can fill the bounded
                // command queue before Windows has even scheduled mpv.
                std::thread::sleep(Duration::from_millis(1));
                assert!(
                    start.elapsed() < Duration::from_secs(10),
                    "mpv is still open"
                );
            };
            assert!(status.success());
            ipc.send(json!(["get_property", "time-pos"])).unwrap();
        }
    }

    #[test]
    fn private_pipe_round_trip() {
        let Ok(executable) = super::super::executable() else {
            return;
        };
        let mut cmd = Command::new(executable);
        cmd.args([
            "--no-config",
            "--no-terminal",
            "--idle=yes",
            "--force-window=no",
            "--vo=null",
            "--ao=null",
        ]);
        let mut ipc = Channel::attach(&mut cmd).unwrap();
        let mut child = Worker::spawn(&mut cmd).unwrap();
        drop(cmd);
        ipc.send(json!(["script-message", "candy-title", "\"ping\""]))
            .unwrap();
        let start = Instant::now();
        loop {
            assert!(child.try_wait().unwrap().is_none());
            if ipc
                .receive()
                .unwrap()
                .iter()
                .any(|e| matches!(e,Event::Title(s) if s=="ping"))
            {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "mpv did not answer"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

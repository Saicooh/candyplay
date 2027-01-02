//! Watching together. `live.rs` follows a room, and this is what the rest of Candyplay uses of it.
mod follow;
mod invite;
mod link;
mod live;
mod photo;
mod pipe;
mod seal;
mod view;

#[cfg(all(test, windows))]
pub(crate) mod test_support {
    pub(crate) use super::photo::tests::picture;
    pub(crate) use super::{
        invite::Invite,
        live::{run, Ask, Entry, Event, Order},
        pipe::Endpoint,
        seal::{new_secret, Keys},
        view::{Card, Me, Status, View},
    };
}

use crate::{
    catalog::{err, Result},
    texts::t,
};
use invite::Invite;
use live::{Ask, Entry, Event, Order};
use seal::Keys;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::{
    sync::{mpsc, watch},
    time::sleep,
};
use view::{Me, Status, View};

/// The usual server. Each build says which one, as with the ids of AniList and MyAnimeList.
const SERVER: Option<&str> = option_env!("CANDYPLAY_ROOMS");

#[derive(Default)]
pub struct Rooms {
    live: Mutex<Option<Live>>,
    invites: Mutex<Invites>,
    discord: Mutex<Discord>,
}
/// Whether the room can be joined from Discord.
#[derive(Default)]
struct Discord {
    enabled: bool,
    on: bool,
    launch: Option<tokio::time::Instant>,
    client: Option<watch::Sender<serde_json::Value>>,
    players: usize,
    lobby: Option<watch::Sender<serde_json::Value>>,
}
/// What Discord shows of a room.
#[derive(Clone, Debug, PartialEq)]
pub struct Party {
    pub id: String,
    pub people: usize,
    pub seats: usize,
    /// None if nobody else can come in.
    pub link: Option<String>,
}
impl Party {
    /// As in `server/src/protocol.ts`.
    const SEATS: usize = 16;
    pub(crate) fn of(view: &View) -> Option<Self> {
        if !matches!(view.status, Status::In | Status::Lost) || view.link.is_empty() {
            return None;
        }
        let people = view.people.len().clamp(1, Self::SEATS);
        let open = matches!(view.status, Status::In)
            && matches!(view.door.as_str(), "ask" | "link")
            && people < Self::SEATS;
        Some(Self {
            // The same for everybody in the room, and it says nothing about how to enter.
            id: Sha256::digest(&view.link)[..16]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
            people,
            seats: Self::SEATS,
            link: open.then(|| view.link.clone()),
        })
    }
}
struct Live {
    orders: mpsc::UnboundedSender<Order>,
    task: tauri::async_runtime::JoinHandle<()>,
    view: Option<Box<View>>,
    photos: HashMap<String, String>,
}
#[derive(Default)]
struct Invites {
    /// The window hasn't asked for this one yet.
    waiting: Option<String>,
    /// The window is ready to receive the next ones as they come.
    ready: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Door {
    Ask,
    Link,
    Closed,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    Everyone,
    Host,
}
#[derive(Serialize)]
pub struct Defaults {
    server: Option<String>,
}

impl Rooms {
    pub fn discord_client(&self) -> Option<watch::Sender<serde_json::Value>> {
        let discord = self.discord.lock().ok()?;
        discord.enabled.then_some(())?;
        discord.client.clone()
    }
    fn order(&self, order: Order) -> bool {
        let live = self.live.lock().ok();
        live.is_some_and(|live| live.as_ref().is_some_and(|l| l.orders.send(order).is_ok()))
    }
    /// A player opens for the room's episode `n`. None if there is no room any more.
    pub fn sit(&self, n: u64) -> Option<Seat<'_>> {
        let (to, commands) = tokio::sync::mpsc::channel(200);
        let (events, from) = tokio::sync::mpsc::channel(256);
        self.order(Order::Attach(pipe::Endpoint { to, from }, n))
            .then(|| Seat {
                rooms: self,
                commands,
                events,
            })
    }
}
impl Rooms {
    /// The room for Discord, if this person wants others to join from there.
    pub fn party(&self) -> Option<Party> {
        self.discord.lock().ok()?.on.then_some(())?;
        Party::of(self.live.lock().ok()?.as_ref()?.view.as_ref()?)
    }
    /// A player is open, in the room or not, so the lobby isn't shown.
    pub fn player(&self) -> Shown<'_> {
        self.count(1);
        Shown(self)
    }
    fn count(&self, more: isize) {
        if let Ok(mut discord) = self.discord.lock() {
            discord.players = discord.players.saturating_add_signed(more);
        }
        self.show();
    }
    fn show(&self) {
        let party = self.party();
        let Ok(mut discord) = self.discord.lock() else {
            return;
        };
        match party.filter(|_| discord.players == 0) {
            None => discord.lobby = None,
            Some(party) => match &discord.lobby {
                None => {
                    if let Some(client) = &discord.client {
                        discord.lobby = Some(crate::player::show_lobby(client, &party));
                    }
                }
                Some(lobby) => {
                    let card = crate::player::lobby(&party);
                    lobby.send_if_modified(|shown| {
                        let changed = *shown != card;
                        *shown = card;
                        changed
                    });
                }
            },
        }
    }
}
pub struct Shown<'a>(&'a Rooms);
impl Drop for Shown<'_> {
    fn drop(&mut self) {
        self.0.count(-1);
    }
}
/// A player's place in the room, until it closes.
pub struct Seat<'a> {
    rooms: &'a Rooms,
    pub commands: tokio::sync::mpsc::Receiver<serde_json::Value>,
    pub events: tokio::sync::mpsc::Sender<(serde_json::Value, std::time::Instant)>,
}
impl Drop for Seat<'_> {
    fn drop(&mut self) {
        self.rooms.order(Order::Detach);
    }
}

fn usual() -> Option<String> {
    SERVER.and_then(invite::host)
}
fn me(me: Me) -> Result<Me> {
    let card = me.card.clean().ok_or_else(|| t("room.noName"))?;
    Ok(Me { card, ..me })
}

#[tauri::command]
pub fn room_defaults() -> Defaults {
    Defaults { server: usual() }
}
#[tauri::command]
pub async fn room_create(
    app: AppHandle,
    me: Me,
    door: Door,
    control: Control,
    server: Option<String>,
) -> Result<()> {
    let me = self::me(me)?;
    let server = match server.filter(|s| !s.trim().is_empty()) {
        Some(server) => invite::host(&server).ok_or_else(|| t("room.badServer"))?,
        None => usual().ok_or_else(|| t("room.noServer"))?,
    };
    let invite = Invite {
        server,
        code: String::new(),
        secret: seal::new_secret(),
    };
    start(app, invite, me, door, control).await
}
#[tauri::command]
pub async fn room_join(app: AppHandle, invite: String, me: Me) -> Result<()> {
    let me = self::me(me)?;
    let invite = Invite::read(&invite, usual().as_deref()).ok_or_else(|| t("room.badInvite"))?;
    start(app, invite, me, Door::Link, Control::Everyone).await
}
#[tauri::command]
pub fn room_send(rooms: State<'_, Rooms>, order: Ask) -> Result<()> {
    if rooms.order(Order::Ask(order)) {
        Ok(())
    } else {
        Err(t("room.none"))
    }
}
#[tauri::command]
pub async fn room_leave(app: AppHandle) {
    leave(&app).await;
    let _ = app.emit("room", None::<View>);
}
#[tauri::command]
pub fn room_view(rooms: State<'_, Rooms>) -> Option<Box<View>> {
    rooms.live.lock().ok()?.as_ref()?.view.clone()
}
/// For a window that has just loaded.
#[tauri::command]
pub fn room_photos(rooms: State<'_, Rooms>) -> HashMap<String, String> {
    let live = rooms.live.lock().ok();
    live.and_then(|l| l.as_ref().map(|l| l.photos.clone()))
        .unwrap_or_default()
}
impl Discord {
    fn sync(&mut self, app: &AppHandle) {
        if !self.enabled && self.launch.is_none() {
            self.client = None;
        } else if self.client.is_none() {
            let app = app.clone();
            self.client = Some(crate::player::connect_discord(move |link| {
                receive(&app, link)
            }));
        }
    }
}

#[tauri::command]
pub fn room_discord(app: AppHandle, rooms: State<'_, Rooms>, enabled: bool, on: bool) {
    if let Ok(mut discord) = rooms.discord.lock() {
        discord.enabled = enabled;
        discord.on = enabled && on;
        discord.sync(&app);
    }
    rooms.show();
}
#[tauri::command]
pub fn room_invite(rooms: State<'_, Rooms>) -> Option<String> {
    let mut invites = rooms.invites.lock().ok()?;
    invites.ready = true;
    invites.waiting.take()
}

async fn start(app: AppHandle, invite: Invite, me: Me, door: Door, control: Control) -> Result<()> {
    let secret = invite.secret.clone();
    let keys = crate::run(move || Ok(Keys::new(&secret))).await?;
    leave(&app).await;
    let faces = app.state::<crate::Library>().dir().join("faces");
    // If Candyplay was cut short, the photos of that room are still there.
    let _ = std::fs::remove_dir_all(&faces);
    let entry = Entry {
        invite,
        keys,
        me,
        photos: faces.join(uuid::Uuid::new_v4().to_string()),
        door: match door {
            Door::Ask => "ask",
            Door::Link => "link",
            Door::Closed => "closed",
        }
        .into(),
        control: match control {
            Control::Everyone => "everyone",
            Control::Host => "host",
        }
        .into(),
    };
    let (orders, inbox) = mpsc::unbounded_channel();
    let rooms = app.state::<Rooms>();
    // Locked until it is in its place, so the first view finds where to stay.
    let mut place = rooms.live.lock().map_err(err)?;
    let task = tauri::async_runtime::spawn(follow(app.clone(), entry, inbox, orders.clone()));
    *place = Some(Live {
        orders,
        task,
        view: None,
        photos: HashMap::new(),
    });
    Ok(())
}
async fn follow(
    app: AppHandle,
    entry: Entry,
    inbox: mpsc::UnboundedReceiver<Order>,
    own: mpsc::UnboundedSender<Order>,
) {
    // Another room may have taken its place by the time this one ends.
    let mine = |live: &Option<Live>| live.as_ref().is_some_and(|l| l.orders.same_channel(&own));
    let rooms = app.state::<Rooms>();
    live::run(entry, inbox, |event| {
        let _ = match event {
            Event::View(view) => {
                let sent = app.emit("room", &view);
                if let Ok(mut live) = rooms.live.lock() {
                    if mine(&live) {
                        live.as_mut().unwrap().view = Some(view);
                    }
                }
                rooms.show();
                sent
            }
            Event::Photo(id, url) => {
                let sent = app.emit("room-photo", serde_json::json!({"id": id, "url": url}));
                if let Ok(mut live) = rooms.live.lock() {
                    if mine(&live) {
                        live.as_mut().unwrap().photos.insert(id, url);
                    }
                }
                sent
            }
            Event::Refused(refused) => app.emit("room-refused", refused),
            Event::Reactions(kinds) => app.emit("room-reactions", kinds),
            Event::Pick(id) => app.emit("room-pick", serde_json::json!({ "id": id })),
            Event::Add(id) => app.emit("room-add", serde_json::json!({ "id": id })),
            Event::Over(reason) => {
                if let Ok(mut live) = rooms.live.lock() {
                    if mine(&live) {
                        *live = None;
                    }
                }
                rooms.show();
                let _ = app.emit("room", None::<View>);
                app.emit("room-over", serde_json::json!({ "reason": reason }))
            }
        };
    })
    .await;
}
/// Says goodbye, so that the others don't see someone who may come back.
async fn leave(app: &AppHandle) {
    let live = app
        .state::<Rooms>()
        .live
        .lock()
        .ok()
        .and_then(|mut l| l.take());
    let Some(live) = live else { return };
    app.state::<Rooms>().show();
    let _ = live.orders.send(Order::Leave);
    let _ = tokio::time::timeout(Duration::from_secs(1), live.task).await;
}
/// The window is closing. The connection needs a moment to send the last message.
pub fn goodbye(app: &AppHandle) {
    let known = app.state::<Rooms>().live.lock().is_ok_and(|l| l.is_some());
    if known {
        tauri::async_runtime::block_on(async {
            leave(app).await;
            sleep(Duration::from_millis(250)).await;
        });
    }
}

const SCHEME: &str = "candyplay:";
// The Windows launch command contains no user-supplied text. The invitation arrives over RPC.
const DISCORD: &str = "discord";

/// Only accept the exact room links Candyplay generates. Never open a URL received from RPC.
pub(crate) fn discord_link(link: &str) -> bool {
    link.len() <= 128 && Invite::read(link, None).is_some_and(|invite| invite.link() == link)
}

/// Accepting a Discord invitation also works without sharing activity. In this case the
/// connection lasts only long enough for Discord to deliver the pending ACTIVITY_JOIN.
fn discord_launch(app: &AppHandle) {
    let until = tokio::time::Instant::now() + Duration::from_secs(60);
    if let Ok(mut discord) = app.state::<Rooms>().discord.lock() {
        discord.launch = Some(until);
        discord.sync(app);
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep_until(until).await;
        if let Ok(mut discord) = app.state::<Rooms>().discord.lock() {
            if discord.launch == Some(until) {
                discord.launch = None;
                discord.sync(&app);
            }
        };
    });
}
/// The installer registers `candyplay://` with this in front. Whatever else such an address
/// brings to the command line is ignored, because anyone can write one.
pub const FLAG: &str = "--invite";

/// The invitation that Windows started Candyplay with.
fn from_command_line() -> Option<String> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != *FLAG {
        return None;
    }
    let link = args.next()?.into_string().ok()?;
    if link == DISCORD {
        return Some(link);
    }
    let head = link.get(..SCHEME.len())?;
    (head.eq_ignore_ascii_case(SCHEME) && Invite::read(&link, None).is_some()).then_some(link)
}
fn doorbell() -> Option<String> {
    use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    let mut session = 0;
    // Pipe names are shared by everyone who uses the computer.
    let known = unsafe { ProcessIdToSessionId(std::process::id(), &mut session) } != 0;
    known.then(|| format!(r"\\.\pipe\candyplay-invitations-{session}"))
}
/// Gives the invitation to the Candyplay that is already open. False if this one has to go on.
pub fn hand_over() -> bool {
    use std::{io::Write, os::windows::io::AsRawHandle};
    use windows_sys::Win32::{
        System::Pipes::GetNamedPipeServerProcessId,
        UI::WindowsAndMessaging::AllowSetForegroundWindow,
    };
    let (Some(link), Some(bell)) = (from_command_line(), doorbell()) else {
        return false;
    };
    let Ok(mut pipe) = std::fs::OpenOptions::new().write(true).open(bell) else {
        return false;
    };
    let mut owner = 0;
    // Only the program that the person has just used can bring another one to the front.
    unsafe {
        if GetNamedPipeServerProcessId(pipe.as_raw_handle() as _, &mut owner) != 0 {
            AllowSetForegroundWindow(owner);
        }
    }
    pipe.write_all(link.as_bytes()).is_ok()
}
/// Waits for invitations opened while Candyplay is running.
pub fn listen(app: &AppHandle) {
    let launch = from_command_line();
    if launch.as_deref() == Some(DISCORD) {
        discord_launch(app);
    } else if let Ok(mut invites) = app.state::<Rooms>().invites.lock() {
        invites.waiting = launch;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        use tokio::{io::AsyncReadExt, net::windows::named_pipe::ServerOptions};
        let Some(bell) = doorbell() else { return };
        loop {
            // Only one Candyplay listens. If it closes, another one takes over.
            let options = ServerOptions::new()
                .access_outbound(false)
                .first_pipe_instance(true)
                .create(&bell);
            let Ok(mut pipe) = options else {
                sleep(Duration::from_secs(10)).await;
                continue;
            };
            if pipe.connect().await.is_err() {
                continue;
            }
            let mut link = vec![];
            let mut start = (&mut pipe).take(400);
            let read = start.read_to_end(&mut link);
            let _ = tokio::time::timeout(Duration::from_secs(2), read).await;
            let link = String::from_utf8(link).unwrap_or_default();
            if link == DISCORD {
                discord_launch(&app);
            } else if Invite::read(&link, None).is_some() {
                receive(&app, link);
            }
        }
    });
}
fn receive(app: &AppHandle, link: String) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    let rooms = app.state::<Rooms>();
    let Ok(mut invites) = rooms.invites.lock() else {
        return;
    };
    if invites.ready {
        let _ = app.emit("room-invite", link);
    } else {
        invites.waiting = Some(link);
    }
}

#[cfg(test)]
mod tests {
    use super::{view::Card, *};

    #[test]
    fn discord_only_gets_a_link_while_others_can_join() {
        let link = "https://rooms.example.org/r/ABCDEFGH#JKMNPQRS";
        let mut view = View::new("ABCDEFGH".into(), link.into());
        assert!(Party::of(&view).is_none());
        view.status = Status::In;
        view.door = "ask".into();
        let party = Party::of(&view).unwrap();
        assert_eq!(party.link.as_deref(), Some(link));
        assert!(!party.id.contains("JKMNPQRS"));
        view.status = Status::Lost;
        assert!(Party::of(&view).unwrap().link.is_none());
        view.status = Status::In;
        view.door = "closed".into();
        assert!(Party::of(&view).unwrap().link.is_none());
        view.door = "link".into();
        view.people = (0..Party::SEATS)
            .map(|i| view::Person {
                id: i.to_string(),
                card: Card {
                    name: "Guest".into(),
                    color: "#ff79a6".into(),
                    photo: None,
                },
                player: "away".into(),
                fits: None,
                here: true,
                prepared: false,
            })
            .collect();
        assert!(Party::of(&view).unwrap().link.is_none());
        view.people.pop();
        assert_eq!(Party::of(&view).unwrap().link.as_deref(), Some(link));
    }
}

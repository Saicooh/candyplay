//! Two independent room clients, two real mpv processes and the local room server.
use super::{follow_room, ipc, Session};
use crate::{child::Worker, room::test_support::*};
use serde_json::{json, Value};
use std::{
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};
use tokio::sync::mpsc;

struct Member {
    orders: mpsc::UnboundedSender<Order>,
    news: mpsc::UnboundedReceiver<Event>,
}
impl Member {
    fn join(invite: Invite, name: &str) -> Self {
        let entry = Entry {
            keys: Keys::new(&invite.secret),
            invite,
            me: Me {
                card: Card {
                    name: name.to_owned(),
                    color: "#ef6532".into(),
                    photo: None,
                },
                picture: Some(picture(name.len() as u8 * 40)),
            },
            photos: std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
            door: "link".into(),
            control: "everyone".into(),
        };
        let (orders, rx) = mpsc::unbounded_channel();
        let (tx, news) = mpsc::unbounded_channel();
        tauri::async_runtime::spawn(run(entry, rx, move |event| {
            let _ = tx.send(event);
        }));
        Self { orders, news }
    }
    fn wait(&mut self, accept: impl Fn(&View) -> bool) -> Box<View> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(8) {
            match self.news.try_recv() {
                Ok(Event::View(view)) if accept(&view) => return view,
                Ok(Event::Over(why)) => panic!("room closed: {why}"),
                Ok(Event::Refused(reply)) => panic!("refused: {reply}"),
                _ => sleep(Duration::from_millis(10)),
            }
        }
        panic!("no matching room update");
    }
    fn play(&self, n: u64, video: &Path) -> Player {
        let (to, commands) = mpsc::channel(200);
        let (events, from) = mpsc::channel(256);
        self.orders
            .send(Order::Attach(Endpoint { to, from }, n))
            .unwrap();
        let session = Session::new(&std::env::temp_dir()).unwrap();
        let mut cmd=session.background(&json!({
            "ipc":true,"path":video,"label":"1","title":"Test","smooth":false,
            "opts":{"room":n,"queue":[],"remember":true,"keys":{},"controls":[],"episodes":[],
            "accent":"#ff79a6","size":100,"scale":"off","thumbs":"off","audio":"jpn","subs":"spa","hide":3,"seek":10}
        }),video).unwrap();
        follow_room(&mut cmd, false);
        let pipe = ipc::Channel::attach(&mut cmd).unwrap();
        let process =
            Worker::spawn(cmd.args(["--ao=null", "--keep-open=yes", "--"]).arg(video)).unwrap();
        Player {
            process,
            _session: session,
            pipe,
            commands,
            events,
            playing: false,
            pos: 0.,
            hello: false,
            chat: false,
        }
    }
}
struct Player {
    process: Worker,
    _session: Session,
    pipe: ipc::Channel,
    commands: mpsc::Receiver<Value>,
    events: mpsc::Sender<(Value, Instant)>,
    playing: bool,
    pos: f64,
    hello: bool,
    chat: bool,
}
impl Player {
    fn pump(&mut self) {
        assert!(self.process.try_wait().unwrap().is_none());
        while let Ok(msg) = self.commands.try_recv() {
            if let Some(line) = msg["command"][3].as_str() {
                let line = serde_json::from_str::<Value>(line).unwrap_or_default();
                self.chat |=
                    line["type"] == "said" && line["name"] == "Host" && line["text"] == "Test";
            }
            self.pipe.send_message(msg).unwrap();
        }
        for event in self.pipe.receive().unwrap() {
            match event {
                ipc::Event::Room(line) => {
                    self.hello |= line["args"][0] == "candy-ask";
                    self.events.try_send((line, Instant::now())).unwrap();
                }
                ipc::Event::Status(r) => {
                    self.playing = !r.paused;
                    self.pos = r.pos;
                }
                _ => {}
            }
        }
    }
}
#[test]
#[ignore = "requires a local Node room server, bundled mpv, CANDYPLAY_TEST_PORT and CANDYPLAY_TEST_VIDEO"]
fn two_players_share_chat_play_and_pause() {
    let video = std::path::PathBuf::from(std::env::var_os("CANDYPLAY_TEST_VIDEO").unwrap());
    let port = std::env::var("CANDYPLAY_TEST_PORT")
        .unwrap()
        .parse::<u16>()
        .unwrap();
    let mut host = Member::join(
        Invite {
            server: format!("127.0.0.1:{port}"),
            code: String::new(),
            secret: new_secret(),
        },
        "Host",
    );
    let view = host.wait(|v| v.status == Status::In);
    // Simulate Discord delivering only the join secret from the host's actual activity.
    let party = crate::room::Party::of(&view).unwrap();
    let card = super::discord::lobby(&party);
    let link = super::discord::invitation(&json!({
        "cmd":"DISPATCH", "evt":"ACTIVITY_JOIN", "data":{"secret":card["secrets"]["join"]}
    }))
    .unwrap();
    assert_eq!(link, view.link);
    let mut guest = Member::join(Invite::read(&link, None).unwrap(), "Guest");
    guest.wait(|v| v.people.len() == 2);
    host.wait(|v| v.people.len() == 2);
    let episode = serde_json::from_value(json!({"title":"Test","season":1,"episode":1})).unwrap();
    host.orders
        .send(Order::Ask(Ask::Media {
            after: 0,
            episode,
            position: Some(0.),
        }))
        .unwrap();
    let n = guest.wait(|v| v.episode.is_some()).episode.unwrap().n;
    host.wait(|v| v.episode.as_ref().is_some_and(|e| e.n == n));
    let mut a = host.play(n, &video);
    let mut b = guest.play(n, &video);
    let start = Instant::now();
    let mut sought = false;
    let mut paused = false;
    while start.elapsed() < Duration::from_secs(14) {
        a.pump();
        b.pump();
        while let Ok(event) = guest.news.try_recv() {
            if let Event::Over(why) = event {
                panic!("room closed: {why}");
            }
        }
        if !sought && a.playing && b.playing && a.pos > 0.1 && b.pos > 0.1 {
            // A guest with shared controls seeks. Both copies should follow.
            b.pipe.send(json!(["seek", 16, "absolute+exact"])).unwrap();
            sought = true;
        }
        if sought && !paused && a.playing && b.playing && a.pos >= 15.5 && b.pos >= 15.5 {
            a.pipe
                .send(json!([
                    "script-message",
                    "candy-ask",
                    json!({"type":"say","text":"Test"}).to_string()
                ]))
                .unwrap();
            a.pipe.send(json!(["set_property", "pause", true])).unwrap();
            paused = true;
        }
        if paused && !a.playing && !b.playing && b.chat && a.hello && b.hello {
            assert!((a.pos - b.pos).abs() < 0.5, "{} vs {}", a.pos, b.pos);
            host.orders.send(Order::Ask(Ask::End)).unwrap();
            return;
        }
        sleep(Duration::from_millis(10));
    }
    panic!(
        "host={} at {} guest={} at {} sought={sought} paused={paused} chat={} hello={}/{}",
        a.playing, a.pos, b.playing, b.pos, b.chat, a.hello, b.hello
    );
}

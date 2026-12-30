//! The profile photos. They travel sealed, in pieces, as the messages of the chat do, so the server neither
//! sees nor keeps them and its limits are the same. A card only says which photo it is.
use super::{
    seal::{Keys, Kind},
    view::Person,
};
use base64::{prelude::BASE64_STANDARD as BASE64, Engine};
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    io::Cursor,
    path::PathBuf,
    time::{Duration, Instant},
};

/// Pixels on each side.
pub const SIDE: u32 = 320;
/// For the player, which shows them small and reads the file again each time that one moves.
const FACE: u32 = 96;
/// What fits in a sealed message, in base64, next to the rest of the piece.
const PIECE: usize = 1360;
const PIECES: usize = 16;
/// `src/lib/photo.ts` makes them this small.
const BYTES: usize = PIECE * PIECES / 4 * 3;
/// The server lets each person say one thing a second, and the chat needs its part.
const PACE: Duration = Duration::from_millis(1500);
/// It also lets through a few at once, so the first ones go together.
const START: usize = 3;
const TOGETHER: Duration = Duration::from_millis(150);
/// Several people may ask for the same photo at once, and one answer is for everybody.
const AGAIN: Duration = Duration::from_secs(10);
/// Most photos arrive without asking.
const PATIENCE: Duration = Duration::from_secs(6);
const RETRY: Duration = Duration::from_secs(30);
const TRIES: u8 = 3;
/// More than fit in a room, for those who come and go.
const KEPT: usize = 48;

#[derive(Debug, Deserialize, Serialize)]
struct Piece {
    id: String,
    part: usize,
    of: usize,
    data: String,
}
/// One that can be shown.
#[derive(Clone)]
pub struct Photo {
    pub id: String,
    /// For the window.
    pub url: String,
    /// For the player: `FACE` rows of BGRA, already round.
    pub file: PathBuf,
}
struct Wanted {
    at: Instant,
    tries: u8,
}

pub fn valid_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
fn id_of(jpeg: &[u8]) -> String {
    Sha256::digest(jpeg)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
/// Someone else made this file, so it is decoded within limits and never passed on as it came.
fn open(jpeg: &[u8]) -> Option<image::RgbImage> {
    if jpeg.len() > BYTES {
        return None;
    }
    let mut reader = ImageReader::with_format(Cursor::new(jpeg), ImageFormat::Jpeg);
    let mut limits = Limits::default();
    limits.max_image_width = Some(SIDE);
    limits.max_image_height = Some(SIDE);
    limits.max_alloc = Some(1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    Some(
        image
            .resize_to_fill(SIDE, SIDE, FilterType::Triangle)
            .into_rgb8(),
    )
}
fn round(image: &image::RgbImage) -> Vec<u8> {
    let middle = FACE as f32 / 2.;
    image::imageops::resize(image, FACE, FACE, FilterType::CatmullRom)
        .enumerate_pixels()
        .flat_map(|(x, y, image::Rgb([r, g, b]))| {
            let far = (x as f32 + 0.5 - middle).hypot(y as f32 + 0.5 - middle);
            let alpha = (middle - far + 0.5).clamp(0., 1.);
            [*b, *g, *r, 255].map(|part| (f32::from(part) * alpha).round() as u8)
        })
        .collect()
}

pub struct Photos {
    folder: PathBuf,
    mine: Option<(String, Vec<String>)>,
    known: Vec<Photo>,
    /// By the person who sends it.
    arriving: HashMap<String, (String, Vec<Option<String>>)>,
    wanted: HashMap<String, Wanted>,
    outgoing: VecDeque<Value>,
    next: Instant,
    /// When to send mine, because someone needs it, and when its last piece left.
    due: Option<Instant>,
    sent: Option<Instant>,
}
impl Photos {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            mine: None,
            known: vec![],
            arriving: HashMap::new(),
            wanted: HashMap::new(),
            outgoing: VecDeque::new(),
            next: Instant::now(),
            due: None,
            sent: None,
        }
    }
    pub fn known(&self) -> &[Photo] {
        &self.known
    }

    /// The photo in this person's settings. Returns what the card says of it.
    pub fn own(&mut self, picture: Option<&str>) -> (Option<String>, Option<Photo>) {
        let jpeg = picture.and_then(|p| BASE64.decode(p).ok());
        let Some((jpeg, image)) = jpeg.and_then(|j| open(&j).map(|image| (j, image))) else {
            self.mine = None;
            self.outgoing.clear();
            return (None, None);
        };
        let id = id_of(&jpeg);
        if self.mine.as_ref().is_some_and(|(mine, _)| *mine == id) {
            return (Some(id), None);
        }
        let text = BASE64.encode(&jpeg);
        let pieces = text.as_bytes().chunks(PIECE);
        let pieces = pieces.map(|p| String::from_utf8_lossy(p).into_owned());
        self.mine = Some((id.clone(), pieces.collect()));
        self.outgoing.clear();
        self.sent = None;
        (Some(id.clone()), self.keep(id, &image, &[]))
    }
    fn keep(&mut self, id: String, image: &image::RgbImage, people: &[Person]) -> Option<Photo> {
        if let Some(photo) = self.known.iter().find(|p| p.id == id) {
            return Some(photo.clone());
        }
        let mut jpeg = vec![];
        JpegEncoder::new_with_quality(&mut jpeg, 88)
            .encode_image(image)
            .ok()?;
        fs::create_dir_all(&self.folder).ok()?;
        let file = self.folder.join(format!("{id}.bgra"));
        fs::write(&file, round(image)).ok()?;
        let photo = Photo {
            url: format!("data:image/jpeg;base64,{}", BASE64.encode(jpeg)),
            id,
            file,
        };
        if self.known.len() >= KEPT {
            let mine = self.mine.as_ref().map(|(id, _)| id);
            let used = |p: &Photo| {
                mine == Some(&p.id) || people.iter().any(|q| q.card.photo.as_ref() == Some(&p.id))
            };
            if let Some(old) = self.known.iter().position(|p| !used(p)) {
                let _ = fs::remove_file(self.known.remove(old).file);
            }
        }
        self.known.push(photo.clone());
        Some(photo)
    }

    /// The people of the room, every time that something changes.
    pub fn look(&mut self, people: &[Person], me: &str, now: Instant) {
        let ids = |p: &Person| p.card.photo.clone().filter(|_| p.id != me && p.here);
        let needed: Vec<_> = people
            .iter()
            .filter_map(ids)
            .filter(|id| !self.known.iter().any(|k| k.id == *id))
            .collect();
        self.wanted.retain(|id, _| needed.contains(id));
        self.arriving
            .retain(|from, _| people.iter().any(|p| p.id == *from));
        for id in needed {
            let at = now + PATIENCE;
            self.wanted.entry(id).or_insert(Wanted { at, tries: 0 });
        }
        // Those who were already here haven't seen it.
        if self.sent.is_none() && people.iter().any(|p| p.id != me && p.here) {
            self.due.get_or_insert(now);
        }
    }
    /// A message about photos. Returns the one that it completes.
    pub fn hear(
        &mut self,
        message: &Value,
        from: &str,
        people: &[Person],
        now: Instant,
    ) -> Option<Photo> {
        if let Some(want) = message["want"].as_array() {
            let mine = self.mine.as_ref()?;
            if want.iter().take(16).any(|id| *id == json!(mine.0)) {
                let soon = self.sent.map_or(now, |at| (at + AGAIN).max(now));
                self.due.get_or_insert(soon);
            }
            return None;
        }
        let Piece { id, part, of, data } = Piece::deserialize(&message["photo"]).ok()?;
        let card = &people.iter().find(|p| p.id == from)?.card;
        if card.photo.as_ref() != Some(&id)
            || self.known.iter().any(|k| k.id == id)
            || !(1..=PIECES).contains(&of)
            || part >= of
            || data.len() > PIECE
        {
            return None;
        }
        let (arriving, parts) = self
            .arriving
            .entry(from.into())
            .or_insert_with(|| (id.clone(), vec![None; of]));
        if *arriving != id || parts.len() != of {
            (*arriving, *parts) = (id.clone(), vec![None; of]);
        }
        parts[part] = Some(data);
        if let Some(wanted) = self.wanted.get_mut(&id) {
            // It is on its way.
            wanted.at = wanted.at.max(now + PATIENCE);
        }
        let text = parts.iter().cloned().collect::<Option<String>>()?;
        self.arriving.remove(from);
        let jpeg = BASE64.decode(text).ok()?;
        if id_of(&jpeg) != id {
            return None;
        }
        let photo = self.keep(id.clone(), &open(&jpeg)?, people);
        self.wanted.remove(&id);
        photo
    }

    /// When there will be something to send.
    pub fn wake(&self) -> Option<Instant> {
        let asking = self.wanted.values().filter(|w| w.tries < TRIES);
        let soonest = asking
            .map(|w| w.at)
            .chain(self.due.filter(|_| self.mine.is_some()))
            .chain((!self.outgoing.is_empty()).then_some(self.next))
            .min()?;
        Some(soonest.max(self.next))
    }
    /// The next message, already sealed.
    pub fn say(&mut self, keys: &Keys, now: Instant) -> Option<String> {
        if now < self.next {
            return None;
        }
        if self.outgoing.is_empty() && self.due.is_some_and(|at| at <= now) {
            self.due = None;
            if let Some((id, pieces)) = &self.mine {
                self.sent = Some(now);
                let of = pieces.len();
                self.outgoing = pieces
                    .iter()
                    .enumerate()
                    .map(|(part, data)| json!({"photo": {"id": id, "part": part, "of": of, "data": data}}))
                    .collect();
            }
        }
        let piece = self.outgoing.pop_front();
        let mut pace = PACE;
        if let Some(piece) = &piece {
            self.sent = Some(now);
            if piece["photo"]["part"].as_u64() < Some(START as u64 - 1) {
                pace = TOGETHER;
            }
        }
        let message = piece.or_else(|| {
            let mut ids = vec![];
            for (id, wanted) in &mut self.wanted {
                if wanted.tries < TRIES && wanted.at <= now {
                    wanted.tries += 1;
                    wanted.at = now + RETRY;
                    ids.push(id.clone());
                }
            }
            (!ids.is_empty()).then(|| json!({ "want": ids }))
        })?;
        self.next = now + pace;
        Some(keys.seal(Kind::Body, &message))
    }
}
impl Drop for Photos {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::room::view::Card;

    pub fn picture(tone: u8) -> String {
        let image = image::RgbImage::from_fn(SIDE, SIDE, |x, y| {
            image::Rgb([tone, (x * 2) as u8, (y * 2) as u8])
        });
        let mut jpeg = vec![];
        JpegEncoder::new_with_quality(&mut jpeg, 80)
            .encode_image(&image)
            .unwrap();
        BASE64.encode(jpeg)
    }
    fn photos() -> Photos {
        Photos::new(std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()))
    }
    fn person(id: &str, photo: Option<String>) -> Person {
        Person {
            id: id.into(),
            card: Card {
                name: id.into(),
                color: "#ff79a6".into(),
                photo,
            },
            here: true,
            player: "away".into(),
            fits: None,
            prepared: false,
        }
    }

    #[test]
    fn a_photo_reaches_the_others_in_messages_that_the_server_accepts() {
        let keys = Keys::new("JKMNPQRS");
        let (mut ana, mut beto) = (photos(), photos());
        let (id, own) = ana.own(Some(&picture(200)));
        assert!(own.is_some());
        let people = [person("ana", id.clone()), person("beto", None)];
        let mut now = Instant::now();
        ana.look(&people, "ana", now);
        beto.look(&people, "beto", now);
        let mut got = None;
        while let Some(at) = ana.wake() {
            now = at.max(now);
            let body = ana.say(&keys, now).unwrap();
            assert!(body.len() <= 2048, "{}", body.len());
            let message = keys.open::<Value>(Kind::Body, &body).unwrap();
            got = beto.hear(&message, "ana", &people, now).or(got);
        }
        let got = got.unwrap();
        assert_eq!(Some(&got.id), id.as_ref());
        assert_eq!(fs::read(&got.file).unwrap().len(), 96 * 96 * 4);
        assert!(beto.wake().is_none());

        // Whoever comes later asks for it, and many at once get one answer.
        let mut late = photos();
        late.look(&people, "late", now);
        now = late.wake().unwrap();
        let ask = keys
            .open::<Value>(Kind::Body, &late.say(&keys, now).unwrap())
            .unwrap();
        for _ in 0..5 {
            ana.hear(&ask, "late", &people, now);
        }
        let mut count = 0;
        while let Some(at) = ana.wake() {
            now = at.max(now);
            ana.say(&keys, now).unwrap();
            count += 1;
        }
        assert!((1..=PIECES).contains(&count));
    }

    #[test]
    fn what_a_stranger_sends_is_checked() {
        let (mut ana, now) = (photos(), Instant::now());
        let mut bad = |photo: Option<&str>, piece: Value| {
            let people = [person("x", photo.map(Into::into))];
            ana.hear(&json!({ "photo": piece }), "x", &people, now)
                .is_none()
        };
        let id = "0123456789abcdef";
        let piece = |part: usize, of: usize, data: &str| json!({"id": id, "part": part, "of": of, "data": data});
        assert!(bad(None, piece(0, 1, &picture(1))));
        // The content has to be what the card says.
        assert!(bad(Some(id), piece(0, 1, &picture(1))));
        assert!(bad(Some(id), piece(9, 2, "AAAA")));
        assert!(bad(Some(id), piece(0, 5_000_000, "AAAA")));
        assert!(bad(Some(id), piece(0, 1, &"A".repeat(PIECE + 1))));
        assert!(!valid_id("../../etc/passwd"));
        assert!(open(b"<svg onload=alert(1)>").is_none());
        let mut large = vec![];
        JpegEncoder::new_with_quality(&mut large, 5)
            .encode_image(&image::RgbImage::new(SIDE + 1, 8))
            .unwrap();
        assert!(open(&large).is_none());
    }

    #[test]
    fn nobody_answers_forever() {
        let (keys, mut now) = (Keys::new("JKMNPQRS"), Instant::now());
        let mut ana = photos();
        let people = [person("x", Some("0123456789abcdef".into()))];
        ana.look(&people, "ana", now);
        let mut asked = 0;
        while let Some(at) = ana.wake() {
            now = at.max(now);
            ana.say(&keys, now).unwrap();
            ana.look(&people, "ana", now);
            asked += 1;
        }
        assert_eq!(asked, TRIES);
    }
}

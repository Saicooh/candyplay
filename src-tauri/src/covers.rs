use crate::{
    catalog::{err, names::season_dir, rows, Result},
    texts::t,
    Library,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use tauri::{
    http::{header, Response, StatusCode},
    Manager, UriSchemeContext, UriSchemeResponder, Wry,
};

pub const IMAGES: &[&str] = &["jpg", "jpeg", "png", "webp"];
const LIMIT: u64 = 20_000_000;
/// A small file can describe an image that takes gigabytes once decoded.
const PIXELS: u64 = 50_000_000;

fn usable(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() < LIMIT)
}

fn shared(dir: &Path) -> Option<PathBuf> {
    let up = dir.parent().filter(|_| season_dir(dir));
    [Some(dir), up]
        .into_iter()
        .flatten()
        .flat_map(|dir| {
            ["poster", "cover", "folder"]
                .into_iter()
                .flat_map(move |name| {
                    IMAGES
                        .iter()
                        .map(move |ext| dir.join(format!("{name}.{ext}")))
                })
        })
        .find(|p| usable(p))
}

/// Path of a file that is still there. A backup can restore entries with someone else's paths.
fn present(db: &Connection, id: i64) -> Result<Option<PathBuf>> {
    db.query_row(
        "SELECT path FROM media WHERE id=? AND missing=0",
        [id],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map(|path| path.map(PathBuf::from))
    .map_err(err)
}
fn beside(db: &Connection, id: i64, video: &Path) -> Result<Option<PathBuf>> {
    let own = IMAGES
        .iter()
        .map(|ext| video.with_extension(ext))
        .find(|p| usable(p));
    if let Some(found) = own.or_else(|| shared(video.parent()?)) {
        return Ok(Some(found));
    }
    // NOCASE matches the by_episode index. BINARY distinguishes titles that differ only in case.
    let others = rows(
        db,
        "SELECT m.path FROM media origin JOIN media m
           ON m.title=origin.title COLLATE NOCASE AND m.title=origin.title COLLATE BINARY
         WHERE origin.id=? AND origin.unsure=0 AND m.unsure=0 AND m.missing=0
         ORDER BY m.season,m.episode",
        [id],
        |r| r.get::<_, String>(0),
    )?;
    let mut seen: HashSet<_> = video.parent().into_iter().collect();
    for dir in others.iter().filter_map(|p| Path::new(p).parent()) {
        if seen.insert(dir) {
            if let Some(found) = shared(dir) {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}
fn find(db: &Connection, covers: &Path, id: i64) -> Result<Option<PathBuf>> {
    let chosen: Option<String> = db
        .query_row(
            "SELECT s.cover FROM media m JOIN series s ON s.title=m.title WHERE m.id=? AND s.cover IS NOT NULL",
            [id],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    match chosen.map(|name| covers.join(name)).filter(|p| usable(p)) {
        Some(cover) => Ok(Some(cover)),
        None => match present(db, id)? {
            Some(video) => beside(db, id, &video),
            None => Ok(None),
        },
    }
}
fn resolve(file: &Path, covers: &Path, request: &str) -> Option<PathBuf> {
    let parts = request.split('/').collect::<Vec<_>>();
    match parts.as_slice() {
        [kind @ ("artwork" | "frames"), name] => {
            let (hash, ext) = name.split_once('.')?;
            if hash.len() != 16
                || !hash.bytes().all(|c| c.is_ascii_hexdigit())
                || !IMAGES.contains(&ext)
            {
                return None;
            }
            let path = file.parent()?.join(kind).join(name);
            usable(&path).then_some(path)
        }
        [kind @ ("banner" | "logo"), id] => {
            let db = crate::catalog::connect(file).ok()?;
            let video = present(&db, id.parse().ok()?).ok()??;
            let dir = video.parent()?;
            let names: &[&str] = if *kind == "logo" {
                &["logo", "clearlogo"]
            } else {
                &["banner", "fanart", "backdrop", "background"]
            };
            for folder in [Some(dir), dir.parent().filter(|_| season_dir(dir))]
                .into_iter()
                .flatten()
            {
                for n in names {
                    for ext in IMAGES {
                        let p = folder.join(format!("{n}.{ext}"));
                        if usable(&p) {
                            return Some(p);
                        }
                    }
                }
            }
            None
        }
        [id] => find(
            &crate::catalog::connect(file).ok()?,
            covers,
            id.parse().ok()?,
        )
        .ok()?,
        _ => None,
    }
}

/// Width and height from the header of a PNG, JPEG or WebP image.
fn dimensions(data: &[u8]) -> Option<(u64, u64)> {
    let big = |at: usize, n: usize| {
        let bytes = data.get(at..at + n)?;
        Some(bytes.iter().fold(0, |v, &b| v << 8 | u64::from(b)))
    };
    let little = |at: usize, n: usize| {
        let bytes = data.get(at..at + n)?;
        Some(bytes.iter().rev().fold(0, |v, &b| v << 8 | u64::from(b)))
    };
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((big(16, 4)?, big(20, 4)?));
    }
    if data.starts_with(b"RIFF") && data.get(8..12)? == b"WEBP" {
        return match data.get(12..16)? {
            b"VP8 " => Some((little(26, 2)? & 0x3fff, little(28, 2)? & 0x3fff)),
            b"VP8L" => {
                let bits = little(21, 4)?;
                Some(((bits & 0x3fff) + 1, (bits >> 14 & 0x3fff) + 1))
            }
            b"VP8X" => Some((little(24, 3)? + 1, little(27, 3)? + 1)),
            _ => None,
        };
    }
    if !data.starts_with(b"\xff\xd8") {
        return None;
    }
    let mut at = 2;
    loop {
        // Browsers skip stray bytes before a marker, and padding can follow its first byte.
        while *data.get(at)? != 0xff {
            at += 1;
        }
        while *data.get(at)? == 0xff {
            at += 1;
        }
        let marker = data[at];
        // These markers have no content.
        if matches!(marker, 0x00 | 0x01 | 0xd0..=0xd7) {
            continue;
        }
        // Frame headers carry the size. C4, C8 and CC are other segments in the same range.
        if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            return Some((big(at + 6, 2)?, big(at + 4, 2)?));
        }
        if marker == 0xda {
            return None;
        }
        at += 1 + big(at + 1, 2)?.max(2) as usize;
    }
}
/// Browsers also open other formats under these extensions, so refuse what cannot be measured.
fn fits(data: &[u8]) -> bool {
    dimensions(data).is_some_and(|(width, height)| width * height <= PIXELS)
}

pub fn serve(
    ctx: UriSchemeContext<'_, Wry>,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let library = ctx.app_handle().state::<Library>();
    let (file, covers) = (library.file.clone(), library.covers());
    let path = request.uri().path().trim_matches('/').to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let found = resolve(&file, &covers, &path).and_then(|p| {
            let ext = p.extension()?.to_str()?.to_lowercase();
            let kind = if ext == "jpg" { "jpeg".into() } else { ext };
            Some((fs::read(&p).ok().filter(|data| fits(data))?, kind))
        });
        let response = match found {
            Some((bytes, kind)) => Response::builder()
                .header(header::CONTENT_TYPE, format!("image/{kind}"))
                .header(header::CACHE_CONTROL, "max-age=600")
                .body(bytes),
            None => Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(vec![]),
        };
        if let Ok(response) = response {
            responder.respond(response);
        }
    });
}

pub fn choose(db: &Connection, covers: &Path, id: i64, image: Option<&Path>) -> Result<()> {
    let name = match image {
        Some(image) => {
            let ext = image
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_lowercase)
                .filter(|e| IMAGES.contains(&e.as_str()) && usable(image))
                .filter(|_| fs::read(image).is_ok_and(|data| fits(&data)))
                .ok_or_else(|| t("images.badCover"))?;
            fs::create_dir_all(covers).map_err(err)?;
            let name = format!("{}.{ext}", uuid::Uuid::new_v4());
            fs::copy(image, covers.join(&name)).map_err(err)?;
            Some(name)
        }
        None => None,
    };
    let title: String = db
        .query_row("SELECT title FROM media WHERE id=?", [id], |r| r.get(0))
        .map_err(err)?;
    let old: Option<String> = db
        .query_row("SELECT cover FROM series WHERE title=?", [&title], |r| {
            r.get(0)
        })
        .optional()
        .map_err(err)?
        .flatten();
    db.execute(
        "INSERT INTO series(title,cover) VALUES(?1,?2) ON CONFLICT(title) DO UPDATE SET cover=?2",
        params![title, name],
    )
    .map_err(err)?;
    if let Some(old) = old {
        let _ = fs::remove_file(covers.join(old));
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{memory, upsert};
    #[test]
    fn local_and_cached_art() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let season = dir.join("Serie/Season 2");
        fs::create_dir_all(&season).unwrap();
        let file = dir.join("library.sqlite");
        let covers = dir.join("covers");
        let db = crate::catalog::connect(&file).unwrap();
        crate::catalog::init(&db).unwrap();
        let id = upsert(&db, &season.join("Serie - 03.mkv"), None).unwrap();
        fs::write(dir.join("Serie/fanart.jpg"), b"bg").unwrap();
        fs::write(season.join("clearlogo.png"), b"logo").unwrap();
        assert_eq!(
            resolve(&file, &covers, &format!("banner/{id}")),
            Some(dir.join("Serie/fanart.jpg"))
        );
        assert_eq!(
            resolve(&file, &covers, &format!("logo/{id}")),
            Some(season.join("clearlogo.png"))
        );
        for kind in ["artwork", "frames"] {
            fs::create_dir_all(dir.join(kind)).unwrap();
            let name = format!("{kind}/0123456789abcdef.jpg");
            fs::write(dir.join(&name), b"img").unwrap();
            assert_eq!(resolve(&file, &covers, &name), Some(dir.join(name)));
        }
        assert!(find(&db, &covers, id).unwrap().is_none());
        fs::write(season.join("poster.jpg"), b"poster").unwrap();
        assert!(find(&db, &covers, id).unwrap().is_some());
        db.execute("UPDATE media SET missing=1", []).unwrap();
        assert!(find(&db, &covers, id).unwrap().is_none());
        for kind in ["banner", "logo"] {
            assert!(resolve(&file, &covers, &format!("{kind}/{id}")).is_none());
        }
        assert!(resolve(&file, &covers, "artwork/../library.sqlite").is_none());
        assert!(resolve(&file, &covers, "frames/library.sqlite").is_none());
        drop(db);
        let _ = fs::remove_dir_all(dir);
    }
    fn png(side: u32) -> Vec<u8> {
        let mut data = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        data.extend(side.to_be_bytes());
        data.extend(side.to_be_bytes());
        data
    }
    #[test]
    fn huge_images_are_not_served() {
        assert!(fits(&png(4000)) && !fits(&png(23000)));
        let jpeg = |side: u16| {
            let mut data =
                b"\xff\xd8\xff\xe0\0\x04ab\xff\xc4\0\x03a\xff\xff\xc2\0\x0b\x08".to_vec();
            data.extend(side.to_be_bytes());
            data.extend(1000u16.to_be_bytes());
            data
        };
        assert_eq!(dimensions(&jpeg(1500)), Some((1000, 1500)));
        assert!(!fits(&jpeg(60000)));
        // Browsers ignore these bytes. The last ones hide a small size inside a comment.
        let decoy = b"\xff\x01\0\x06\xff\xfe\0\x0f\xff\xc0\0\x0b\x08\0\x10\0\x10\x01\0\0\0";
        for noise in [&b"\xff\x01"[..], b"\xff\xd0", b"\xff\0", b"\xda", decoy] {
            let data = [&b"\xff\xd8"[..], noise, &jpeg(60000)[2..]].concat();
            assert_eq!(dimensions(&data), Some((1000, 60000)));
        }
        let webp = |kind: &[u8], body: &[u8]| [b"RIFF\0\0\0\0WEBP", kind, body].concat();
        let extended = webp(b"VP8X", b"\x0a\0\0\0\0\0\0\0\xff\x3f\0\xff\x3f\0");
        assert_eq!(dimensions(&extended), Some((16384, 16384)));
        let lossless = webp(b"VP8L", b"\0\0\0\0\x2f\xff\xff\xff\x0f");
        assert_eq!(dimensions(&lossless), Some((16384, 16384)));
        let lossy = webp(b"VP8 ", b"\0\0\0\0\0\0\0\x9d\x01\x2a\x80\x07\x38\x04");
        assert_eq!(dimensions(&lossy), Some((1920, 1080)));
        let gif = b"GIF89a\xff\xff\xff\xff";
        for unknown in [&b""[..], b"\xff\xd8", b"\xff\xd8\xff\xe0\xff", gif] {
            assert!(!fits(unknown));
        }
    }
    #[test]
    fn lookup() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let season = dir.join("Serie/Temporada 1");
        fs::create_dir_all(&season).unwrap();
        let (video, covers) = (season.join("Serie - 01.mkv"), dir.join("covers"));
        for f in ["Serie/poster.jpg", "poster.jpg"] {
            fs::write(dir.join(f), f).unwrap();
        }
        fs::write(dir.join("elegida.png"), png(600)).unwrap();
        fs::write(dir.join("enorme.png"), png(23000)).unwrap();
        let db = memory();
        let id = upsert(&db, &video, None).unwrap();
        let read = |db: &Connection| find(db, &covers, id).unwrap().map(|p| fs::read(p).unwrap());
        assert_eq!(read(&db).unwrap(), b"Serie/poster.jpg");
        choose(&db, &covers, id, Some(&dir.join("elegida.png"))).unwrap();
        for bad in [&video, &dir.join("enorme.png")] {
            assert!(choose(&db, &covers, id, Some(bad)).is_err());
        }
        assert_eq!(read(&db).unwrap(), png(600));
        choose(&db, &covers, id, None).unwrap();
        assert_eq!(read(&db).unwrap(), b"Serie/poster.jpg");
        assert_eq!(fs::read_dir(&covers).unwrap().count(), 0);
        let other = dir.join("[Grupo] Serie [720p]/Serie - 02.mkv");
        let other = upsert(&db, &other, None).unwrap();
        let found = find(&db, &covers, other).unwrap().unwrap();
        assert_eq!(fs::read(found).unwrap(), b"Serie/poster.jpg");
        db.execute("UPDATE media SET title='SERIE' WHERE id=?", [other])
            .unwrap();
        assert_eq!(find(&db, &covers, other).unwrap(), None);
        fs::remove_dir_all(dir).unwrap();
    }
}

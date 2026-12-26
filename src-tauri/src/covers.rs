//! Portadas. La interfaz las pide como imágenes normales y solo cuando van a verse.
use crate::{
    catalog::{err, names::season_dir, path_of, rows, Result},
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

fn usable(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && m.len() < LIMIT)
}
/// La imagen de la carpeta de la temporada o de la serie.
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
/// Una imagen con el nombre del vídeo, la de su carpeta o la de otra carpeta de la misma serie.
fn beside(db: &Connection, id: i64, video: &Path) -> Result<Option<PathBuf>> {
    let own = IMAGES
        .iter()
        .map(|ext| video.with_extension(ext))
        .find(|p| usable(p));
    if let Some(found) = own.or_else(|| shared(video.parent()?)) {
        return Ok(Some(found));
    }
    // NOCASE permite recorrer by_episode en orden. La segunda comparación mantiene
    // la coincidencia exacta del título, incluso si dos series solo difieren en mayúsculas.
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
    let path = path_of(db, id)?;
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
        None => beside(db, id, Path::new(&path)),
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
            let video = PathBuf::from(path_of(&db, id.parse().ok()?).ok()?);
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
/// Solo rutas relativas verificadas de caché o recursos asociados a un episodio.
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
            Some((fs::read(&p).ok()?, kind))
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
/// Copia la imagen elegida para la serie de un episodio. Sin imagen, vuelve a la automática.
pub fn choose(db: &Connection, covers: &Path, id: i64, image: Option<&Path>) -> Result<()> {
    let name = match image {
        Some(image) => {
            let ext = image
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_lowercase)
                .filter(|e| IMAGES.contains(&e.as_str()) && usable(image))
                .ok_or("Elige una imagen JPG, PNG o WebP de menos de 20 MB.")?;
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
        assert!(resolve(&file, &covers, "artwork/../library.sqlite").is_none());
        assert!(resolve(&file, &covers, "frames/library.sqlite").is_none());
        drop(db);
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn lookup() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let season = dir.join("Serie/Temporada 1");
        fs::create_dir_all(&season).unwrap();
        let (video, covers) = (season.join("Serie - 01.mkv"), dir.join("covers"));
        for f in ["Serie/poster.jpg", "poster.jpg", "elegida.png"] {
            fs::write(dir.join(f), f).unwrap();
        }
        let db = memory();
        let id = upsert(&db, &video, None).unwrap();
        let read = |db: &Connection| find(db, &covers, id).unwrap().map(|p| fs::read(p).unwrap());
        assert_eq!(read(&db).unwrap(), b"Serie/poster.jpg");
        choose(&db, &covers, id, Some(&dir.join("elegida.png"))).unwrap();
        assert_eq!(read(&db).unwrap(), b"elegida.png");
        assert!(choose(&db, &covers, id, Some(&video)).is_err());
        choose(&db, &covers, id, None).unwrap();
        assert_eq!(read(&db).unwrap(), b"Serie/poster.jpg");
        assert_eq!(fs::read_dir(&covers).unwrap().count(), 0);
        // Otra versión en una carpeta sin imagen usa la de la serie.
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

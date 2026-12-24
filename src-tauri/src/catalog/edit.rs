//! Cambios en los episodios y en su progreso.
use super::{
    err,
    names::{infer, Guess},
    path_of, rows, Result,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

/// Lo que se puede cambiar de un episodio o de su serie desde la biblioteca.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum Change {
    Watched,
    Reset,
    /// Quita la entrada del historial. Conserva el minuto y la marca de visto.
    Unlist,
    Remove,
    #[serde(rename_all = "camelCase")]
    Edit {
        title: String,
        season: u32,
        episode: u32,
        /// Aplicar la misma diferencia a los episodios siguientes, también a los que lleguen.
        #[serde(default)]
        following: bool,
    },
    Link {
        target: i64,
    },
    /// Nuevo nombre de la serie. Si ya existe, se unen.
    Rename {
        title: String,
    },
    Pause {
        on: bool,
    },
    /// Episodios que tiene la temporada completa. Cero si no se sabe.
    Total {
        season: u32,
        total: u32,
    },
}
/// El mismo episodio puede estar en varios archivos.
const SAME: &str = "(id=?1 OR (unsure=0 AND (title COLLATE NOCASE,season,episode)=
    (SELECT title,season,episode FROM media WHERE id=?1 AND unsure=0)))";

fn named(title: &str) -> Result<&str> {
    let title = title.trim();
    if title.is_empty() || title.len() > 500 {
        return Err("Revisa el nombre y la numeración.".into());
    }
    Ok(title)
}
fn title_of(db: &Connection, id: i64) -> Result<String> {
    db.query_row("SELECT title FROM media WHERE id=?", [id], |r| r.get(0))
        .map_err(err)
}
pub fn change(db: &mut Connection, id: i64, change: Change) -> Result<()> {
    match change {
        Change::Watched => db.execute(
            &format!(
                "UPDATE media SET watched=1,position=duration,
                 played=CAST(unixepoch('subsec')*1000 AS INTEGER)-(id<>?1) WHERE {SAME}"
            ),
            [id],
        ),
        Change::Reset => db.execute(
            &format!("UPDATE media SET watched=0,position=0,played=0,reviewed=0 WHERE {SAME}"),
            [id],
        ),
        Change::Unlist => db.execute(
            &format!("UPDATE media SET played=0,reviewed=0 WHERE {SAME}"),
            [id],
        ),
        Change::Remove => db.execute("DELETE FROM media WHERE id=?", [id]),
        Change::Edit {
            title,
            season,
            episode,
            following,
        } => {
            let title = named(&title)?;
            return if following {
                renumber(db, id, title, season, episode)
            } else {
                identify(db, id, title, season, episode)
            };
        }
        Change::Link { target } => return link(db, id, target),
        Change::Rename { title } => return rename(db, &title_of(db, id)?, named(&title)?),
        Change::Pause { on } => db.execute(
            "INSERT INTO series(title,paused) VALUES(?1,?2) ON CONFLICT(title) DO UPDATE SET paused=?2",
            params![title_of(db, id)?, on],
        ),
        Change::Total { season, total: 0 } => db.execute(
            "DELETE FROM seasons WHERE title=?1 AND season=?2",
            params![title_of(db, id)?, season],
        ),
        Change::Total { season, total } => db.execute(
            "INSERT OR REPLACE INTO seasons(title,season,total) VALUES(?1,?2,?3)",
            params![title_of(db, id)?, season, total],
        ),
    }
    .map_err(err)?;
    Ok(())
}
/// Lo que el usuario ha corregido y se aplica a los archivos nuevos.
pub struct Corrections {
    aliases: HashMap<String, String>,
    /// Por serie y temporada, desde qué número cambia y a cuál.
    numbering: HashMap<(String, i64), Vec<(i64, i64, i64)>>,
}
impl Corrections {
    pub fn load(db: &Connection) -> Result<Self> {
        let mut numbering: HashMap<_, Vec<_>> = HashMap::new();
        for (key, rule) in rows(
            db,
            "SELECT title,season,first,to_season,to_first FROM numbering ORDER BY first",
            [],
            |r| {
                Ok((
                    (r.get::<_, String>(0)?.to_lowercase(), r.get(1)?),
                    (r.get(2)?, r.get(3)?, r.get(4)?),
                ))
            },
        )? {
            numbering.entry(key).or_default().push(rule);
        }
        Ok(Self {
            aliases: rows(db, "SELECT name,title FROM aliases", [], |r| {
                Ok((r.get::<_, String>(0)?.to_lowercase(), r.get(1)?))
            })?
            .into_iter()
            .collect(),
            numbering,
        })
    }
    pub fn guess(&self, path: &Path) -> Guess {
        let mut g = infer(path);
        if g.unsure {
            return g;
        }
        if let Some(title) = self.aliases.get(&g.title.to_lowercase()) {
            g.title = title.clone();
        }
        let rules = self.numbering.get(&(g.title.to_lowercase(), g.season));
        if let Some((first, season, to)) = rules
            .into_iter()
            .flatten()
            .rfind(|(first, ..)| g.episode >= *first)
        {
            g.season = *season;
            g.episode += to - first;
        }
        g
    }
}
/// Enlaza un episodio y los siguientes con otra numeración: del 14 en adelante, T2 E1, T2 E2…
fn renumber(db: &mut Connection, id: i64, title: &str, season: u32, episode: u32) -> Result<()> {
    let (old, from, first): (String, i64, i64) = db
        .query_row(
            "SELECT title,season,episode FROM media WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(err)?;
    let list = rows(
        db,
        "SELECT id,episode FROM media WHERE unsure=0 AND title=?1 COLLATE NOCASE AND season=?2 AND episode>=?3 AND id<>?4
         ORDER BY episode",
        params![old, from, first, id],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
    )?;
    // La regla se guarda con el número que lleva el nombre del archivo.
    let g = infer(Path::new(&path_of(db, id)?));
    if !g.unsure {
        if g.title.to_lowercase() != title.to_lowercase() {
            alias(db, &g.title, title)?;
        }
        db.execute(
            "INSERT OR REPLACE INTO numbering(title,season,first,to_season,to_first) VALUES(?,?,?,?,?)",
            params![title, g.season, g.episode, season, episode],
        )
        .map_err(err)?;
    }
    identify(db, id, title, season, episode)?;
    for (other, n) in list {
        let to = u32::try_from(n - first + i64::from(episode)).map_err(err)?;
        identify(db, other, title, season, to)?;
    }
    Ok(())
}
fn alias(db: &Connection, name: &str, title: &str) -> Result<()> {
    db.execute(
        "UPDATE aliases SET title=?2 WHERE title=?1 COLLATE NOCASE",
        [name, title],
    )
    .and_then(|_| {
        db.execute(
            "INSERT OR REPLACE INTO aliases(name,title) VALUES(?,?)",
            [name, title],
        )
    })
    .and_then(|_| db.execute("DELETE FROM aliases WHERE name=title COLLATE NOCASE", []))
    .map_err(err)?;
    Ok(())
}
/// Cambia el nombre de una serie. Los archivos nuevos con el nombre anterior también la siguen.
fn rename(db: &mut Connection, from: &str, to: &str) -> Result<()> {
    if from == to {
        return Ok(());
    }
    if from.to_lowercase() != to.to_lowercase() {
        let list = rows(
            db,
            "SELECT id,season,episode FROM media WHERE unsure=0 AND title=? COLLATE NOCASE ORDER BY id",
            [from],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        for (id, season, episode) in list {
            identify(db, id, to, season, episode)?;
        }
        alias(db, from, to)?;
        // Lo que ya tuviera la serie de destino se respeta.
        for table in [
            "series",
            "seasons",
            "delays",
            "tracks",
            "numbering",
            "artwork",
        ] {
            db.execute(
                &format!("UPDATE OR IGNORE {table} SET title=?2 WHERE title=?1 COLLATE NOCASE"),
                [from, to],
            )
            .and_then(|_| {
                db.execute(
                    &format!("DELETE FROM {table} WHERE title=? COLLATE NOCASE"),
                    [from],
                )
            })
            .map_err(err)?;
        }
    } else {
        db.execute(
            "UPDATE media SET title=?2 WHERE title=?1 COLLATE NOCASE AND unsure=0",
            [from, to],
        )
        .map_err(err)?;
        db.execute(
            "UPDATE OR IGNORE tracks SET title=?2 WHERE title=?1",
            [from, to],
        )
        .map_err(err)?;
    }
    Ok(())
}
/// Usa el archivo de `from` para el episodio `to`, que conserva su progreso.
pub fn link(db: &mut Connection, from: i64, to: i64) -> Result<()> {
    if from == to {
        return Ok(());
    }
    let tx = db.transaction().map_err(err)?;
    let (path, folder): (String, Option<i64>) = tx
        .query_row("SELECT path,folder FROM media WHERE id=?", [from], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(err)?;
    tx.execute(
        "UPDATE media SET (position,duration,watched,played)=
           (SELECT position,duration,watched,played FROM media WHERE id=?1)
         WHERE id=?2 AND played=0",
        [from, to],
    )
    .map_err(err)?;
    tx.execute("DELETE FROM media WHERE id=?", [from])
        .map_err(err)?;
    tx.execute(
        "UPDATE media SET path=?1,folder=?2,missing=0,unsure=0,info=NULL,found=NULL WHERE id=?3",
        params![path, folder, to],
    )
    .map_err(err)?;
    tx.commit().map_err(err)
}
/// Corrige la serie y el número. Si ese episodio existía sin archivo, recupera su progreso.
pub fn identify(
    db: &mut Connection,
    id: i64,
    title: &str,
    season: u32,
    episode: u32,
) -> Result<()> {
    let absent: Option<i64> = db
        .query_row(
            "SELECT id FROM media WHERE id<>?1 AND missing=1 AND unsure=0 AND season=?3 AND episode=?4
             AND title=?2 COLLATE NOCASE ORDER BY played DESC LIMIT 1",
            params![id, title, season, episode],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    let fresh: bool = db
        .query_row("SELECT played=0 FROM media WHERE id=?", [id], |r| r.get(0))
        .map_err(err)?;
    if let Some(to) = absent.filter(|_| fresh) {
        return link(db, id, to);
    }
    db.execute(
        "UPDATE media SET title=?,season=?,episode=?,unsure=0 WHERE id=?",
        params![title, season, episode, id],
    )
    .map_err(err)?;
    Ok(())
}

pub fn progress(
    db: &Connection,
    id: i64,
    position: f64,
    duration: f64,
    complete: bool,
) -> Result<()> {
    if !position.is_finite() || position < 0.0 || !duration.is_finite() || duration < 0.0 {
        return Err("Tiempo no válido".into());
    }
    // Repasar un episodio visto solo cambia su fecha en el historial.
    db.execute(
        "UPDATE media SET duration=CASE WHEN ?2>0 THEN ?2 ELSE duration END,
         position=CASE WHEN watched THEN position ELSE ?1 END,
         played=CASE WHEN watched THEN played ELSE CAST(unixepoch('subsec')*1000 AS INTEGER) END,
         reviewed=CASE WHEN watched THEN CAST(unixepoch('subsec')*1000 AS INTEGER) ELSE reviewed END,
         watched=MAX(watched,?3) WHERE id=?4",
        params![position, duration, complete, id],
    )
    .map_err(err)?;
    // Volver a ver una serie en pausa la devuelve a Continuar.
    db.execute(
        "UPDATE series SET paused=0 WHERE paused AND title=(SELECT title FROM media WHERE id=?)",
        [id],
    )
    .map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{scan::upsert, snapshot, store::memory};
    use std::path::Path;
    fn add(db: &Connection, path: &str) -> i64 {
        upsert(db, Path::new(path), None).unwrap()
    }
    #[test]
    fn reviewing() {
        let db = memory();
        let id = add(&db, "D:/Serie - 01.mkv");
        progress(&db, id, 99., 100., true).unwrap();
        let first = snapshot(&db).unwrap().items[0].played;
        std::thread::sleep(std::time::Duration::from_millis(5));
        progress(&db, id, 12., 100., false).unwrap();
        let m = &snapshot(&db).unwrap().items[0];
        assert!(m.watched && m.reviewed > first);
        assert_eq!((m.position, m.played), (99., first));
    }
    #[test]
    fn identifying() {
        let mut db = memory();
        let old = add(&db, "D:/Frieren S02E09.mkv");
        progress(&db, old, 80., 1400., false).unwrap();
        db.execute("UPDATE media SET missing=1", []).unwrap();
        let found = add(&db, "D:/Sin clasificar/T02E09.mkv");
        identify(&mut db, found, "frieren", 2, 9).unwrap();
        let snap = snapshot(&db).unwrap();
        assert_eq!(snap.items.len(), 1);
        let m = &snap.items[0];
        assert_eq!((m.id, m.position, m.missing), (old, 80., false));
        assert!(m.path.ends_with("T02E09.mkv"));
        // Una corrección manual sobrevive a otra exploración.
        identify(&mut db, old, "Otra", 1, 4).unwrap();
        add(&db, "D:/Sin clasificar/T02E09.mkv");
        assert_eq!(snapshot(&db).unwrap().items[0].title, "Otra");
    }
    fn list(db: &Connection) -> Vec<(String, i64, i64)> {
        let mut l: Vec<_> = snapshot(db)
            .unwrap()
            .items
            .into_iter()
            .map(|m| (m.title, m.season, m.episode))
            .collect();
        l.sort();
        l
    }
    fn edit(title: &str, season: u32, episode: u32) -> Change {
        Change::Edit {
            title: title.into(),
            season,
            episode,
            following: true,
        }
    }
    #[test]
    fn numbering() {
        let mut db = memory();
        add(&db, "D:/Serie - 13.mkv");
        let id = add(&db, "D:/Serie - 14.mkv");
        let next = add(&db, "D:/Serie - 15.mkv");
        progress(&db, next, 80., 1400., false).unwrap();
        change(&mut db, id, edit("Serie", 2, 1)).unwrap();
        let s = |a, b| ("Serie".to_string(), a, b);
        assert_eq!(list(&db), [s(1, 13), s(2, 1), s(2, 2)]);
        // El progreso sigue en su episodio y el nombre del archivo no cambia.
        let snap = snapshot(&db).unwrap();
        let m = snap.items.iter().find(|m| m.id == next).unwrap();
        assert_eq!((m.position, m.path.as_str()), (80., "D:/Serie - 15.mkv"));
        // Los que lleguen después usan la misma equivalencia.
        add(&db, "D:/Serie - 16.mkv");
        assert_eq!(list(&db)[3], s(2, 3));
    }
    #[test]
    fn renaming() {
        let mut db = memory();
        let id = add(&db, "D:/Sousou no Frieren - 01.mkv");
        add(&db, "D:/Frieren - 02.mkv");
        change(&mut db, id, Change::Pause { on: true }).unwrap();
        change(
            &mut db,
            id,
            Change::Rename {
                title: "Frieren".into(),
            },
        )
        .unwrap();
        add(&db, "D:/Sousou no Frieren - 03.mkv");
        let f = |e| ("Frieren".to_string(), 1, e);
        assert_eq!(list(&db), [f(1), f(2), f(3)]);
        assert!(snapshot(&db).unwrap().series[0].paused);
        // Ver un episodio saca la serie de la pausa.
        progress(&db, id, 5., 100., false).unwrap();
        assert!(snapshot(&db).unwrap().series.is_empty());
    }
    #[test]
    fn editions() {
        let mut db = memory();
        let a = add(&db, "D:/[A] Serie - 04.mkv");
        add(&db, "D:/[B] Serie - 04.mkv");
        add(&db, "D:/Serie - 05.mkv");
        change(&mut db, a, Change::Watched).unwrap();
        let seen = |db: &Connection| {
            snapshot(db)
                .unwrap()
                .items
                .iter()
                .filter(|m| m.watched)
                .count()
        };
        assert_eq!(seen(&db), 2);
        change(&mut db, a, Change::Unlist).unwrap();
        assert_eq!((seen(&db), snapshot(&db).unwrap().items[0].played), (2, 0));
        change(&mut db, a, Change::Reset).unwrap();
        assert_eq!(seen(&db), 0);
    }
}

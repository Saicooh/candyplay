//! Lo que se recuerda de una reproducción.
use super::Report;
use crate::catalog::{err, names::edition, rows, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Un episodio y las preferencias con las que se abre.
pub struct Episode {
    pub path: String,
    pub title: String,
    pub season: i64,
    pub episode: i64,
    pub position: f64,
    pub watched: bool,
    pub sub: Option<String>,
    pub choice: Option<Value>,
    pub intro: Option<Value>,
    /// Desfase propio de los subtítulos y el que comparte su grupo.
    pub delay: Option<f64>,
    pub shared_delay: Option<f64>,
}
fn object(text: Option<String>) -> Option<Value> {
    serde_json::from_str(&text?).ok().filter(Value::is_object)
}
pub fn load(db: &Connection, id: i64, remember: bool) -> Result<Episode> {
    let mut own = None;
    let mut e = db
        .query_row(
            "SELECT path,title,season,episode,position,watched,sub,choice,intro,delay FROM media WHERE id=?",
            [id],
            |r| {
                own = r.get(7)?;
                Ok(Episode {
                    path: r.get(0)?,
                    title: r.get(1)?,
                    season: r.get(2)?,
                    episode: r.get(3)?,
                    position: r.get(4)?,
                    watched: r.get(5)?,
                    sub: r.get(6)?,
                    choice: None,
                    intro: object(r.get(8)?),
                    delay: r.get(9)?,
                    shared_delay: None,
                })
            },
        )
        .map_err(err)?;
    // La elección hecha solo para este episodio va antes que la de la serie.
    let series = db
        .query_row("SELECT choice FROM tracks WHERE title=?", [&e.title], |r| {
            r.get(0)
        })
        .optional()
        .map_err(err)?
        .filter(|_| remember);
    e.choice = object(own.or(series));
    e.shared_delay = db
        .query_row(
            "SELECT delay FROM delays WHERE title=? AND edition=?",
            [&e.title, &edition(Path::new(&e.path))],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    Ok(e)
}
pub fn store_info(db: &Connection, id: i64, info: &Value) -> Result<()> {
    if info.is_object() {
        db.execute(
            "UPDATE media SET info=?1 WHERE id=?2",
            params![info.to_string(), id],
        )
        .map_err(err)?;
    }
    Ok(())
}
pub fn remember(db: &Connection, id: i64, title: &str, choice: &Value, series: bool) -> Result<()> {
    if series {
        db.execute(
            "INSERT OR REPLACE INTO tracks(title,choice) VALUES(?,?)",
            params![title, choice.to_string()],
        )
        .map_err(err)?;
    }
    db.execute(
        "UPDATE media SET choice=?1 WHERE id=?2",
        params![(!series).then(|| choice.to_string()), id],
    )
    .map_err(err)?;
    Ok(())
}
/// Desfase de los subtítulos en segundos, solo para este archivo o para todo su grupo.
#[derive(Deserialize)]
pub struct Delay {
    value: f64,
    shared: bool,
}
fn save_delay(db: &Connection, id: i64, e: &Episode, delay: &Delay) -> Result<()> {
    let group = edition(Path::new(&e.path));
    if delay.shared {
        db.execute(
            "INSERT OR REPLACE INTO delays(title,edition,delay) VALUES(?,?,?)",
            params![e.title, group, delay.value],
        )
        .map_err(err)?;
    }
    let same = delay.shared || e.shared_delay.unwrap_or(0.) == delay.value;
    db.execute(
        "UPDATE media SET delay=?1 WHERE id=?2",
        params![(!same).then_some(delay.value), id],
    )
    .map_err(err)?;
    Ok(())
}
/// Instante en el que se vio un artefacto y cómo se estaba mostrando la imagen.
#[derive(Serialize, Deserialize)]
pub struct Defect {
    #[serde(default)]
    id: i64,
    at: f64,
    profile: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    created: i64,
}
pub fn defects(db: &Connection, id: i64) -> Result<Vec<Defect>> {
    rows(
        db,
        "SELECT id,at,profile,file,created FROM defects WHERE media=? ORDER BY at",
        [id],
        |r| {
            Ok(Defect {
                id: r.get(0)?,
                at: r.get(1)?,
                profile: r.get(2)?,
                file: r.get(3)?,
                created: r.get(4)?,
            })
        },
    )
}
/// Guarda lo que se cambió durante el vídeo. En privado solo cuenta lo que se marcó a propósito.
pub fn finish(db: &Connection, id: i64, e: &Episode, r: &Report, private: bool) -> Result<()> {
    store_info(db, id, &r.info)?;
    for d in &r.defects {
        db.execute(
            "INSERT INTO defects(media,at,file,profile,created) VALUES(?,?,?,?,CAST(unixepoch('subsec')*1000 AS INTEGER))",
            params![id, d.at, e.path, d.profile],
        )
        .map_err(err)?;
    }
    if let Some(intro) = &r.intro {
        db.execute(
            "UPDATE media SET intro=?1 WHERE id=?2",
            params![intro.is_object().then(|| intro.to_string()), id],
        )
        .map_err(err)?;
    }
    if let Some(delay) = r.delay.as_ref().filter(|d| d.value.is_finite()) {
        save_delay(db, id, e, delay)?;
    }
    if private {
        return Ok(());
    }
    if r.sub.is_some() {
        db.execute("UPDATE media SET sub=?1 WHERE id=?2", params![r.sub, id])
            .map_err(err)?;
    }
    if r.forget {
        db.execute("DELETE FROM tracks WHERE title=?", [&e.title])
            .map_err(err)?;
    }
    if r.changed && r.choice.is_object() {
        remember(db, id, &e.title, &r.choice, r.remember)?;
    }
    Ok(())
}

use super::Report;
use crate::catalog::{err, names::edition, rows, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap, path::Path};

const KINDS: [&str; 2] = ["intro", "ending"];
pub struct Episode {
    pub path: String,
    pub title: String,
    pub season: i64,
    pub kind: String,
    pub episode: i64,
    pub unsure: bool,
    pub position: f64,
    pub watched: bool,
    pub sub: Option<String>,
    pub choice: Option<Value>,
    pub marks: HashMap<&'static str, Value>,
    pub found: Option<Value>,
    duration: f64,
    pub delay: Option<f64>,
    pub shared_delay: Option<f64>,
}
impl Episode {
    /// Cutoff for previews that could reveal later scenes.
    pub fn reached(&self) -> f64 {
        if self.watched {
            self.duration.max(self.position)
        } else {
            self.position
        }
    }
}
fn object(text: Option<String>) -> Option<Value> {
    serde_json::from_str(&text?).ok().filter(Value::is_object)
}
/// Drop the parts of a saved choice that the Lua controls cannot use. Backups can carry any JSON.
fn choice(text: Option<String>) -> Option<Value> {
    let mut choice = object(text)?;
    choice
        .as_object_mut()?
        .retain(|key, value| match key.as_str() {
            "audio" | "sub" => value.is_object(),
            "scale" => value.is_string(),
            "smooth" => value.is_boolean(),
            "tune" => value
                .as_object()
                .is_some_and(|engines| engines.values().all(Value::is_object)),
            _ => true,
        });
    Some(choice)
}
fn span(mark: &Value) -> bool {
    mark["from"].is_number() && mark["to"].is_number()
}
pub fn load(db: &Connection, id: i64, remember: bool) -> Result<Episode> {
    let mut own = None;
    let mut e = db
        .query_row(
            "SELECT path,title,season,episode,position,watched,sub,choice,delay,duration,found,intro,ending,unsure,kind FROM media WHERE id=?",
            [id],
            |r| {
                own = r.get(7)?;
                Ok(Episode {
                    path: r.get(0)?,
                    title: r.get(1)?,
                    season: r.get(2)?,
                    episode: r.get(3)?,
                    unsure: r.get(13)?,
                    kind:r.get(14)?,
                    position: r.get(4)?,
                    watched: r.get(5)?,
                    sub: r.get(6)?,
                    choice: None,
                    marks: KINDS
                        .iter()
                        .enumerate()
                        .filter_map(|(i, kind)| Some((*kind, object(r.get(11 + i).ok()?)?)))
                        .filter(|(_, mark)| mark["off"] == true || span(mark))
                        .collect(),
                    found: object(r.get(10)?).map(|mut found| {
                        if let Some(marks) = found.as_object_mut() {
                            marks.retain(|_, mark| span(mark));
                        }
                        found
                    }),
                    duration: r.get(9)?,
                    delay: r.get(8)?,
                    shared_delay: None,
                })
            },
        )
        .map_err(err)?;
    let series = db
        .query_row("SELECT choice FROM tracks WHERE title=?", [&e.title], |r| {
            r.get(0)
        })
        .optional()
        .map_err(err)?
        .filter(|_| remember);
    e.choice = choice(own.or(series));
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
/// Subtitle offset in seconds, scoped to one file or its release group.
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
/// Private playback still saves metadata, reported defects, skip marks and subtitle offsets.
pub fn finish(db: &Connection, id: i64, e: &Episode, r: &Report, private: bool) -> Result<()> {
    store_info(db, id, &r.info)?;
    for d in &r.defects {
        db.execute(
            "INSERT INTO defects(media,at,file,profile,created) VALUES(?,?,?,?,CAST(unixepoch('subsec')*1000 AS INTEGER))",
            params![id, d.at, e.path, d.profile],
        )
        .map_err(err)?;
    }
    for (kind, mark) in r.marks.iter().flatten() {
        // SQL identifiers must come from the allowed column names.
        if let Some(column) = KINDS.iter().find(|k| *k == kind) {
            db.execute(
                &format!("UPDATE media SET {column}=?1 WHERE id=?2"),
                params![mark.is_object().then(|| mark.to_string()), id],
            )
            .map_err(err)?;
        }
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

pub(crate) mod cast;
pub(crate) mod discovery;
pub(crate) mod episodes;
mod filler;
mod http;
pub(crate) mod parts;
mod providers;
mod stills;
pub(crate) mod token;
use crate::{
    catalog::{err, rows, Result},
    texts::t,
    with_db, Library,
};
pub(crate) use http::{authenticated_graphql, body, id_for, image_url, interactive_graphql};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path};
pub(crate) use stills::{discord_shows, episode_still, upload_frame};
use tauri::State;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Selection {
    source: String,
    id: u64,
}
#[derive(Clone, Default, Serialize)]
pub struct Anime {
    selection: Selection,
    #[serde(rename = "malId")]
    mal_id: Option<u64>,
    title: String,
    native: String,
    aliases: Vec<String>,
    format: String,
    year: Option<u64>,
    episodes: Option<u64>,
    score: Option<u64>,
    genres: Vec<String>,
    synopsis: String,
    color: String,
    poster: String,
    #[serde(rename = "posterUrl")]
    poster_url: String,
    banner: String,
    logo: String,
    details: BTreeMap<String, Value>,
    tmdb: bool,
}
fn download(dir: &Path, a: &mut Anime) -> bool {
    if http::image_url(&a.poster) {
        a.poster_url.clone_from(&a.poster);
    }
    let mut complete = true;
    for s in [&mut a.poster, &mut a.banner, &mut a.logo] {
        if !s.is_empty() {
            let next = http::image(dir, s);
            if next.is_none() {
                complete = false
            }
            *s = next.unwrap_or_default();
        }
    }
    complete
}
fn lookup(title: &str, season: u32) -> Result<Option<Anime>> {
    let primary = providers::search(title).map(|rows| providers::choose(title, season, rows));
    if matches!(primary, Ok(Some(_))) || token::current().is_none() {
        return primary;
    }
    let rows = providers::tmdb_search(title)?;
    let Some(hit) = providers::choose(title, season, rows) else {
        return primary;
    };
    Ok(Some(providers::selected(&hit.selection).unwrap_or(hit)))
}
pub(crate) fn safe_query(s: &str) -> Result<&str> {
    let q = s.trim();
    if q.is_empty()
        || q.chars().count() > 180
        || q.contains(['\\', '\n', '\r'])
        || q.starts_with('/')
        || q.contains(":/")
    {
        return Err(t("artwork.titleOnly"));
    }
    Ok(q)
}

#[tauri::command]
pub async fn search_art(query: String) -> Result<Vec<Anime>> {
    crate::run(move || {
        let q = safe_query(&query)?;
        let mut results = providers::search(q);
        if token::current().is_some() {
            if let Ok(mut more) = providers::tmdb_search(q) {
                results = Ok({
                    let mut all = results.unwrap_or_default();
                    all.append(&mut more);
                    all
                })
            }
        }
        let mut rows = results?;
        for a in &mut rows {
            a.poster.clear();
            a.banner.clear();
            a.logo.clear();
            a.synopsis.clear()
        }
        Ok(rows)
    })
    .await
}
#[derive(Serialize)]
struct Entry {
    title: String,
    season: u32,
    anime: Value,
    stale: bool,
    pinned: bool,
}

fn index(db: &Connection, dir: &Path, tmdb: bool) -> Result<Vec<Entry>> {
    let sql = "SELECT title,season,data,pinned,unixepoch()-updated FROM artwork a
               WHERE EXISTS (SELECT 1 FROM media m WHERE a.title=m.title AND a.season=m.season)";
    rows(db, sql, [], |r| {
        let payload: String = r.get(2)?;
        let mut anime: Value = serde_json::from_str(&payload).unwrap_or(Value::Null);
        let pinned: bool = r.get(3)?;
        let title: String = r.get(0)?;
        let season = r.get(1)?;
        if anime.is_object() {
            anime["linkedId"] = json!(linked_id(&title, season, &anime, pinned));
        }
        let age: i64 = r.get(4)?;
        let missing = ["poster", "banner", "logo"].iter().any(|k| {
            anime[*k]
                .as_str()
                .is_some_and(|s| !s.is_empty() && !dir.join(s).is_file())
        });
        // A pinned null records the user's choice to use local files only.
        let ttl = if anime.is_null() { 86_400 } else { 7 * 86_400 };
        let needs_tmdb = tmdb && anime["tmdb"] != true && age > 3600;
        Ok(Entry {
            title,
            season,
            stale: missing || (!pinned && (age > ttl || needs_tmdb)),
            anime,
            pinned,
        })
    })
}
#[tauri::command]
pub async fn artwork_index(state: State<'_, Library>) -> Result<Value> {
    let dir = state.dir().join("artwork");
    let tmdb = token::source();
    with_db(&state, move |db| {
        let items = index(db, &dir, tmdb.configured())?;
        Ok(json!({ "items": items, "tmdb": tmdb }))
    })
    .await
}
fn save(
    db: &Connection,
    title: &str,
    season: u32,
    anime: &Option<Anime>,
    pinned: bool,
    automatic: bool,
) -> Result<()> {
    let sql = "INSERT INTO artwork(title,season,data,pinned) VALUES(?1,?2,?3,?4)
        ON CONFLICT(title,season) DO UPDATE SET data=excluded.data,pinned=excluded.pinned,updated=unixepoch()
        WHERE ?5=0 OR artwork.pinned=0
        OR (?4=1 AND json_extract(artwork.data,'$.selection')=json_extract(excluded.data,'$.selection'))";
    let payload = serde_json::to_string(anime).map_err(err)?;
    db.execute(sql, params![title, season, payload, pinned, automatic])
        .map_err(err)?;
    Ok(())
}

fn cached_entry(db: &Connection, title: &str, season: u32) -> Result<Option<(String, bool)>> {
    use rusqlite::OptionalExtension;
    db.query_row(
        "SELECT data,pinned FROM artwork WHERE title=? AND season=?",
        params![title, season],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)),
    )
    .optional()
    .map_err(err)
}

/// Seasons can share artwork while having separate AniList entries.
pub(crate) fn anilist_id(db: &Connection, title: &str, season: u32) -> Result<Option<u64>> {
    let Some((payload, pinned)) = cached_entry(db, title, season)? else {
        return Ok(None);
    };
    let data: Value = serde_json::from_str(&payload).map_err(err)?;
    Ok(linked_id(title, season, &data, pinned))
}

fn linked_id(title: &str, season: u32, data: &Value, pinned: bool) -> Option<u64> {
    if data["selection"]["source"] != "anilist"
        || (!pinned && !providers::matches_cached(title, season, data))
    {
        return None;
    }
    data["selection"]["id"]
        .as_u64()
        .filter(|&n| n > 0 && n <= i32::MAX as u64)
}

/// Backfill older cache entries using their saved AniList ID.
pub(crate) fn mal_id(db: &Connection, title: &str, season: u32) -> Result<Option<u64>> {
    let Some((payload, pinned)) = cached_entry(db, title, season)? else {
        return Ok(None);
    };
    let data: Value = serde_json::from_str(&payload).map_err(err)?;
    if data["selection"]["source"] != "anilist" {
        return Ok(None);
    }
    if let Some(value) = data.get("malId") {
        return Ok(value.as_u64().filter(|n| *n > 0));
    }
    let selection: Selection = serde_json::from_value(data["selection"].clone()).map_err(err)?;
    let anime = providers::selected(&selection)?;
    let id = if pinned {
        anime.mal_id
    } else {
        providers::choose(title, season, vec![anime]).and_then(|a| a.mal_id)
    };
    let saved = db.execute(
        "UPDATE artwork SET data=json_set(data,'$.malId',?1) WHERE title=?2 AND season=?3 AND data=?4 AND pinned=?5",
        params![id, title, season, payload, pinned],
    ).map_err(err)?;
    Ok(id.filter(|_| saved > 0))
}

#[tauri::command]
pub async fn resolve_art(
    state: State<'_, Library>,
    id: i64,
    selection: Option<Selection>,
    automatic: bool,
) -> Result<Value> {
    let dir = state.dir().join("artwork");
    with_db(&state, move |db| {
        let (title, season): (String, u32) = db
            .query_row(
                "SELECT title,season FROM media WHERE id=? AND unsure=0",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(err)?;
        let local = selection.as_ref().is_some_and(|s| s.source == "local");
        let mut info = match selection.as_ref() {
            _ if local => None,
            Some(selected) => Some(providers::selected(selected)?),
            None => lookup(safe_query(&title)?, season)?,
        };
        let mut complete = true;
        if let Some(a) = &mut info {
            if token::current().is_some() {
                let query = if selection.is_some() {
                    a.title.clone()
                } else {
                    title.clone()
                };
                let _ = providers::enrich(a, &query, season);
            }
            complete = download(&dir, a);
            if !complete && a.poster.is_empty() && a.banner.is_empty() {
                return Err(t("artwork.downloadFailed"));
            }
        }

        let existing: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM artwork WHERE title=? AND season=? AND data!='null')",
                params![title, season],
                |r| r.get(0),
            )
            .map_err(err)?;
        if !local && existing && (info.is_none() || (automatic && !complete)) {
            return Err(t("artwork.noMatch"));
        }
        let current: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM media WHERE id=? AND title=? AND season=? AND unsure=0)",
            params![id,title,season], |r|r.get(0)
        ).map_err(err)?;
        if !current {
            return Err(t("artwork.moved"));
        }
        save(db, &title, season, &info, selection.is_some(), automatic)?;
        let mut data = json!(info);
        if data.is_object() {
            data["linkedId"] = json!(linked_id(&title, season, &data, selection.is_some()));
        }
        Ok(data)
    })
    .await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manual_wins() {
        let db = crate::catalog::memory();
        save(&db, "A", 1, &None, true, false).unwrap();
        save(&db, "A", 1, &Some(Anime::default()), false, true).unwrap();
        let result: String = db
            .query_row("SELECT data FROM artwork", [], |r| r.get(0))
            .unwrap();
        assert_eq!(result, "null");
        assert!(safe_query("D:\\videos\\anime").is_err());
    }
    #[test]
    #[ignore = "Consulta real de AniList y su CDN"]
    fn online() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut a = lookup("Needy Girl Overdose", 1).unwrap().unwrap();
        assert!(a.episodes.unwrap() > 9);
        let rows = providers::search("Frieren").unwrap();
        let second = providers::choose("Frieren", 2, rows.clone()).unwrap();
        let first = providers::choose("Frieren", 1, rows).unwrap();
        assert_ne!(second.selection.id, first.selection.id);
        assert!(second.title.contains("2nd Season"));
        assert!(download(&dir, &mut a));
        assert!(dir.join(a.poster).is_file() && dir.join(a.banner).is_file());
        let _ = std::fs::remove_dir_all(dir);
    }
}

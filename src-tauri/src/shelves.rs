//! Collections and watch orders. The library points at series by local id, so a backup stores
//! titles and looks up the ids again on the PC that restores it.
use crate::catalog::{err, rows, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::HashSet;

const COLLECTIONS: &str = "collections";

/// `K` is a local key in the library and a `Link` in a backup.
#[derive(Serialize, Deserialize)]
pub struct Collection<K> {
    id: String,
    name: String,
    smart: bool,
    selected: Vec<K>,
    status: String,
    genre: String,
    limit: Option<u32>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Air,
    Custom,
    Story,
}
#[derive(Serialize, Deserialize)]
pub struct Order<K> {
    added: Vec<K>,
    omitted: Vec<K>,
    order: Vec<K>,
    chronology: Vec<K>,
    /// Related titles found on AniList, in the format of the window.
    remote: Vec<Related>,
    mode: Mode,
}
#[derive(Serialize, Deserialize, Clone)]
struct Related {
    key: String,
    title: String,
    format: String,
    date: i64,
    anime: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<i64>,
    items: [(); 0],
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Link {
    Series {
        series: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        season: Option<i64>,
        /// Number and kind of a special, which has its own place in a watch order.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        special: Option<(i64, String)>,
    },
    /// Already the same on every PC, like `anime:21`.
    Other(String),
}
impl Link {
    /// Local keys are `id:4`, `id:4/2` for a season and `id:4/e19` for a special.
    fn read(db: &Connection, key: &str) -> Result<Option<Self>> {
        let Some(rest) = key.strip_prefix("id:") else {
            return Ok(Some(Self::Other(key.into())));
        };
        let (id, part) = rest.split_once('/').unwrap_or((rest, ""));
        if let Some(episode) = part.strip_prefix('e') {
            return db
                .query_row(
                    "SELECT s.title,e.episode,e.kind FROM episode_ids e JOIN series_ids s ON s.id=e.series_id
                     WHERE e.id=? AND e.season=0",
                    [episode],
                    |r| {
                        Ok(Self::Series {
                            series: r.get(0)?,
                            season: None,
                            special: Some((r.get(1)?, r.get(2)?)),
                        })
                    },
                )
                .optional()
                .map_err(err);
        }
        db.query_row("SELECT title FROM series_ids WHERE id=?", [id], |r| {
            Ok(Self::Series {
                series: r.get(0)?,
                season: part.parse().ok(),
                special: None,
            })
        })
        .optional()
        .map_err(err)
    }
    /// A series can be in a collection before any of its files reach this PC.
    fn local(&self, db: &Connection) -> Result<String> {
        let (series, season, special) = match self {
            Self::Other(key) => return Ok(key.clone()),
            Self::Series {
                series,
                season,
                special,
            } => (series, season, special),
        };
        let known = "SELECT id FROM series_ids WHERE title=?1
            UNION ALL SELECT s.id FROM aliases a JOIN series_ids s ON s.title=a.title WHERE a.name=?1 LIMIT 1";
        let id: Option<i64> = db
            .query_row(known, [series], |r| r.get(0))
            .optional()
            .map_err(err)?;
        let id = match id {
            Some(id) => id,
            None => {
                db.execute("INSERT INTO series_ids(title) VALUES(?)", [series])
                    .map_err(err)?;
                db.last_insert_rowid()
            }
        };
        if let Some((episode, kind)) = special {
            db.execute(
                "INSERT INTO episode_ids(series_id,season,episode,kind) VALUES(?,0,?,?) ON CONFLICT DO NOTHING",
                params![id, episode, kind],
            )
            .map_err(err)?;
            let special: i64 = db
                .query_row(
                    "SELECT id FROM episode_ids WHERE series_id=? AND season=0 AND episode=? AND kind=?",
                    params![id, episode, kind],
                    |r| r.get(0),
                )
                .map_err(err)?;
            return Ok(format!("id:{id}/e{special}"));
        }
        Ok(season.map_or(format!("id:{id}"), |n| format!("id:{id}/{n}")))
    }
}

impl<K> Collection<K> {
    fn map<T>(self, to: impl FnMut(K) -> Result<Option<T>>) -> Result<Collection<T>> {
        Ok(Collection {
            selected: each(self.selected, to)?,
            id: self.id,
            name: self.name,
            smart: self.smart,
            status: self.status,
            genre: self.genre,
            limit: self.limit,
        })
    }
}
impl<K> Order<K> {
    fn map<T>(self, mut to: impl FnMut(K) -> Result<Option<T>>) -> Result<Order<T>> {
        Ok(Order {
            added: each(self.added, &mut to)?,
            omitted: each(self.omitted, &mut to)?,
            order: each(self.order, &mut to)?,
            chronology: each(self.chronology, &mut to)?,
            remote: self.remote,
            mode: self.mode,
        })
    }
}
fn each<K, T>(list: Vec<K>, to: impl FnMut(K) -> Result<Option<T>>) -> Result<Vec<T>> {
    list.into_iter()
        .map(to)
        .filter_map(Result::transpose)
        .collect()
}

fn read<T: DeserializeOwned>(db: &Connection, name: &str) -> Result<Option<T>> {
    let text: Option<String> = db
        .query_row("SELECT data FROM shelves WHERE name=?", [name], |r| {
            r.get(0)
        })
        .optional()
        .map_err(err)?;
    text.map(|text| serde_json::from_str(&text).map_err(err))
        .transpose()
}
fn write(db: &Connection, name: &str, data: &impl Serialize) -> Result<()> {
    let text = serde_json::to_string(data).map_err(err)?;
    db.execute(
        "INSERT INTO shelves VALUES(?1,?2) ON CONFLICT(name) DO UPDATE SET data=?2",
        [name, &text],
    )
    .map(|_| ())
    .map_err(err)
}

pub fn collections(db: &Connection) -> Result<Vec<Collection<String>>> {
    Ok(read(db, COLLECTIONS)?.unwrap_or_default())
}
pub fn save_collections(db: &Connection, list: &[Collection<String>]) -> Result<()> {
    write(db, COLLECTIONS, &list)
}
/// `origin` is the local key of the series whose menu opens the order.
pub fn order(db: &Connection, origin: &str) -> Result<Option<Order<String>>> {
    read(db, &format!("order:{origin}"))
}
pub fn save_order(db: &Connection, origin: &str, order: &Order<String>) -> Result<()> {
    write(db, &format!("order:{origin}"), order)
}

/// Everything in this file, as it travels in a backup.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Shelves {
    collections: Vec<Collection<Link>>,
    orders: Vec<(Link, Order<Link>)>,
}
impl Shelves {
    pub fn gather(db: &Connection) -> Result<Self> {
        let mut all = Self::default();
        for list in collections(db)? {
            all.collections.push(list.map(|key| Link::read(db, &key))?);
        }
        for origin in origins(db)? {
            let (Some(link), Some(order)) = (Link::read(db, &origin)?, order(db, &origin)?) else {
                continue;
            };
            all.orders
                .push((link, order.map(|key| Link::read(db, &key))?));
        }
        Ok(all)
    }
    /// How many collections and watch orders this library doesn't have yet.
    pub fn fresh(&self, db: &Connection) -> Result<(usize, usize)> {
        let mine = Self::gather(db)?;
        let lists: HashSet<_> = mine.collections.iter().map(|c| &c.id).collect();
        let fresh = |link: &Link| !mine.orders.iter().any(|(known, _)| known == link);
        Ok((
            self.collections
                .iter()
                .filter(|c| !lists.contains(&c.id))
                .count(),
            self.orders.iter().filter(|(link, _)| fresh(link)).count(),
        ))
    }
    /// Adds what is missing here. With `replace`, the backup also wins where both have a version.
    pub fn restore(self, db: &Connection, replace: bool) -> Result<()> {
        let local = |link: Link| link.local(db).map(Some);
        let mut lists = collections(db)?;
        for list in self.collections {
            let list = list.map(local)?;
            match lists.iter_mut().find(|mine| mine.id == list.id) {
                Some(mine) if replace => *mine = list,
                Some(_) => {}
                None => lists.push(list),
            }
        }
        if !lists.is_empty() {
            save_collections(db, &lists)?;
        }
        for (link, theirs) in self.orders {
            let origin = link.local(db)?;
            if replace || order(db, &origin)?.is_none() {
                save_order(db, &origin, &theirs.map(local)?)?;
            }
        }
        Ok(())
    }
}
fn origins(db: &Connection) -> Result<Vec<String>> {
    rows(
        db,
        "SELECT substr(name,7) FROM shelves WHERE name LIKE 'order:%' ORDER BY name",
        [],
        |r| r.get(0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{memory, snapshot, upsert};
    use serde_json::json;
    use std::path::Path;

    fn add(db: &Connection, path: &str) -> (i64, i64) {
        let id = upsert(db, Path::new(path), None).unwrap();
        let found = snapshot(db).unwrap();
        let m = found.items.iter().find(|m| m.id == id).unwrap();
        (m.series_id.unwrap(), m.episode_id.unwrap())
    }
    fn list(id: &str, name: &str, selected: &[String]) -> Collection<String> {
        serde_json::from_value(
            json!({"id": id, "name": name, "smart": false, "selected": selected,
            "status": "", "genre": "", "limit": null}),
        )
        .unwrap()
    }

    #[test]
    fn collections_and_orders_follow_the_title_to_another_library() {
        let a = memory();
        let (one, _) = add(&a, "D:/Uno - 01.mkv");
        let (two, special) = add(&a, "D:/Dos OVA 1.mkv");
        let keys = [format!("id:{one}"), format!("id:{two}"), "id:999".into()];
        save_collections(&a, &[list("x", "Cortas", &keys)]).unwrap();
        let order: Order<String> = serde_json::from_value(json!({
            "added": [format!("id:{two}/e{special}")], "omitted": ["anime:7"],
            "order": [format!("id:{one}/1"), "anime:21", format!("id:{two}/e{special}")],
            "chronology": [], "mode": "custom",
            "remote": [{"key": "anime:21", "title": "Película", "format": "MOVIE", "date": 20200101,
                "anime": 21, "items": []}],
        }))
        .unwrap();
        save_order(&a, &keys[0], &order).unwrap();
        let text = serde_json::to_string(&Shelves::gather(&a).unwrap()).unwrap();
        assert!(!text.contains("id:"), "{text}");

        // The ids are different here, and "Dos" has no files yet.
        let b = memory();
        add(&b, "E:/Relleno - 01.mkv");
        add(&b, "E:/Otra - 01.mkv");
        let (here, _) = add(&b, "E:/Uno - 01.mkv");
        assert_ne!(here, one);
        let copy = || serde_json::from_str::<Shelves>(&text).unwrap();
        assert_eq!(copy().fresh(&b).unwrap(), (1, 1));
        copy().restore(&b, false).unwrap();
        assert_eq!(copy().fresh(&b).unwrap(), (0, 0));

        let (later, ova) = add(&b, "E:/Dos OVA 1.mkv");
        let lists = collections(&b).unwrap();
        assert_eq!(
            lists[0].selected,
            [format!("id:{here}"), format!("id:{later}")]
        );
        let saved = super::order(&b, &format!("id:{here}")).unwrap().unwrap();
        assert_eq!(
            saved.order,
            [
                format!("id:{here}/1"),
                "anime:21".into(),
                format!("id:{later}/e{ova}")
            ]
        );
        assert_eq!(saved.omitted, ["anime:7"]);
        assert_eq!(saved.remote[0].title, "Película");
    }

    #[test]
    fn the_choice_decides_between_two_versions_of_a_collection() {
        let a = memory();
        save_collections(&a, &[list("x", "Copia", &[]), list("y", "Nueva", &[])]).unwrap();
        for (replace, name) in [(false, "Mía"), (true, "Copia")] {
            let b = memory();
            save_collections(&b, &[list("x", "Mía", &[]), list("z", "Solo aquí", &[])]).unwrap();
            Shelves::gather(&a).unwrap().restore(&b, replace).unwrap();
            let names: Vec<_> = collections(&b)
                .unwrap()
                .into_iter()
                .map(|c| c.name)
                .collect();
            assert_eq!(names, [name, "Solo aquí", "Nueva"]);
        }
    }
}

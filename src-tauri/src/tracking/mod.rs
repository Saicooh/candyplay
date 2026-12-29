pub(crate) mod activity;
mod anilist;
mod auth;
pub(crate) use auth::browse;
mod mal;
mod undo;

use crate::{
    artwork,
    catalog::{err, rows, Result},
    texts::{t, t_with},
    vault, with_db, Library,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::State;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Mal,
    AniList,
}
use Provider::{AniList, Mal};
pub const PROVIDERS: [Provider; 2] = [Mal, AniList];

pub fn threshold(percent: Option<u8>) -> u8 {
    percent.filter(|p| (10..=100).contains(p)).unwrap_or(80)
}

#[derive(Serialize, Deserialize)]
struct Account {
    id: u64,
    name: String,
    client_id: String,
    // MAL persists the refresh token and AniList persists the access token.
    #[serde(alias = "refresh")]
    token: String,
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Unchanged,
    Missing,
    OutOfRange,
    Set(undo::Update),
}

#[derive(Serialize)]
struct Pending {
    title: String,
    season: u32,
    episode: u32,
}

#[derive(Serialize)]
pub struct Status {
    #[serde(rename = "accountId")]
    account_id: Option<u64>,
    user: Option<String>,
    configured: bool,
    pending: Vec<Pending>,
    recent: Vec<undo::Receipt>,
    issue: Option<String>,
}

static MAL_SESSION: Mutex<Option<mal::Tokens>> = Mutex::new(None);
static ANILIST_SESSION: Mutex<()> = Mutex::new(());
static MAL_CANCEL: AtomicBool = AtomicBool::new(false);
static ANILIST_CANCEL: AtomicBool = AtomicBool::new(false);

impl Provider {
    fn name(self) -> &'static str {
        match self {
            Mal => "MyAnimeList",
            AniList => "AniList",
        }
    }

    fn table(self) -> &'static str {
        match self {
            Mal => "mal_pending",
            AniList => "anilist_pending",
        }
    }

    fn cancelled(self) -> &'static AtomicBool {
        match self {
            Mal => &MAL_CANCEL,
            AniList => &ANILIST_CANCEL,
        }
    }

    fn check_cancelled(self) -> Result<()> {
        if self.cancelled().load(Ordering::Acquire) {
            return Err(t("tracking.cancelled"));
        }
        Ok(())
    }

    #[cfg(not(test))]
    fn target(self) -> String {
        vault::target(self.name())
    }

    fn load(self) -> Result<Option<Account>> {
        vault::read(&self.target())?
            .map(|s| serde_json::from_str(&s).map_err(|_| t("token.unreadable")))
            .transpose()
    }

    fn save(self, account: &Account) -> Result<()> {
        let value = serde_json::to_string(account).map_err(|_| t("token.saveFailed"))?;
        vault::write(self.name(), &self.target(), Some(&value))
    }

    fn forget(self) -> Result<()> {
        vault::write(self.name(), &self.target(), None)
    }

    fn pending(self, db: &Connection, account: u64) -> Result<Vec<Pending>> {
        rows(
            db,
            &format!(
                "SELECT title,season,MAX(episode) FROM {} WHERE account=? GROUP BY title,season",
                self.table()
            ),
            [account],
            |r| {
                Ok(Pending {
                    title: r.get(0)?,
                    season: r.get(1)?,
                    episode: r.get(2)?,
                })
            },
        )
    }

    fn status(self, db: &Connection, issue: Option<String>) -> Result<Status> {
        let account = self.load()?;
        let pending = match &account {
            Some(a) => self.pending(db, a.id)?,
            None => Vec::new(),
        };
        Ok(Status {
            recent: account
                .as_ref()
                .map(|a| undo::recent(self, a.id))
                .unwrap_or_default(),
            account_id: account.as_ref().map(|a| a.id),
            user: account.map(|a| a.name),
            configured: self.client_id().is_some(),
            pending,
            issue,
        })
    }

    // Keep the original threshold on each queued episode, including during offline retries.
    fn enqueue(self, db: &Connection, account: u64, id: i64, percent: u8) -> Result<bool> {
        db.execute(
            &format!(
                "INSERT OR IGNORE INTO {}(account,title,season,episode,threshold)
             SELECT ?1,m.title,m.season,m.episode,?3 FROM media m
             WHERE m.id=?2 AND (m.watched OR (m.duration>0 AND m.position*100>=m.duration*?3))
               AND NOT m.unsure AND m.season>0 AND m.episode>0
               AND NOT EXISTS (SELECT 1 FROM artwork a WHERE a.title=m.title AND a.season=m.season
                 AND a.pinned AND a.data='null')",
                self.table()
            ),
            params![account, id, percent],
        )
        .map(|n| n > 0)
        .map_err(err)
    }

    pub fn record(self, db: &Connection, id: i64, percent: u8) -> Result<bool> {
        match self.load()? {
            Some(account) => self.enqueue(db, account.id, id, percent),
            None => Ok(false),
        }
    }

    fn drain(
        self,
        db: &Connection,
        account: u64,
        mut advance: impl FnMut(u64, u32) -> Result<Outcome>,
    ) -> Result<Option<String>> {
        // Recheck queued items because progress or artwork preferences may have changed.
        let table = self.table();
        db.execute(
            &format!(
                "DELETE FROM {table} AS p WHERE account=? AND (
                NOT EXISTS (SELECT 1 FROM media m WHERE p.title=m.title AND p.season=m.season AND
                            p.episode=m.episode AND NOT m.unsure AND
                            (m.watched OR (m.duration>0 AND m.position*100>=m.duration*p.threshold)))
                OR EXISTS (SELECT 1 FROM artwork a WHERE a.title=p.title AND a.season=p.season
                            AND a.pinned AND a.data='null'))"
            ),
            [account],
        )
        .map_err(err)?;
        let mut issue = None;
        for Pending {
            title,
            season,
            episode,
        } in self.pending(db, account)?
        {
            let matched = match self {
                Mal => artwork::mal_id(db, &title, season),
                AniList => artwork::anilist_id(db, &title, season),
            };
            let outcome = match matched {
                Ok(Some(id)) => advance(id, episode)?,
                Ok(None) => Outcome::Missing,
                Err(error) => {
                    issue = Some(error);
                    continue;
                }
            };
            match outcome {
                Outcome::Missing => {
                    issue.get_or_insert_with(|| {
                        t_with("tracking.unmatched", "service", self.name())
                    });
                    continue;
                }
                Outcome::OutOfRange => {
                    issue = Some(t_with("tracking.number", "service", self.name()));
                    continue;
                }
                Outcome::Set(update) => {
                    undo::remember(self, account, title.clone(), season, update)
                }
                Outcome::Unchanged => (),
            }
            // A later episode may have been queued while the request was in flight.
            db.execute(
                &format!(
                    "DELETE FROM {table} WHERE account=? AND title=? AND season=? AND episode<=?"
                ),
                params![account, title, season, episode],
            )
            .map_err(err)?;
        }
        Ok(issue)
    }

    fn connect(self, db: &Connection, account: Account) -> Result<Status> {
        self.check_cancelled()?;
        if let Ok(Some(old)) = self.load() {
            if old.id != account.id {
                undo::forget(self, old.id, None);
            }
        }
        self.save(&account)?;
        db.execute(
            &format!("DELETE FROM {} WHERE account<>?", self.table()),
            [account.id],
        )
        .map_err(err)?;
        self.status(db, None)
    }

    fn disconnect(self, db: &Connection) -> Result<Status> {
        if let Ok(Some(old)) = self.load() {
            undo::forget(self, old.id, None);
        }
        self.forget()?;
        db.execute(&format!("DELETE FROM {}", self.table()), [])
            .map_err(err)?;
        self.status(db, None)
    }

    fn sync(self, db: &Connection) -> Result<Status> {
        let result = match self {
            Mal => {
                let mut cache = MAL_SESSION.lock().map_err(err)?;
                let Some(mut account) = self.load()? else {
                    return self.status(db, None);
                };
                let api = mal::Api::new()?;
                self.drain(db, account.id, |id, n| {
                    api.advance(&mut account, &mut cache, id, n)
                })
            }
            AniList => {
                let _guard = ANILIST_SESSION.lock().map_err(err)?;
                let Some(account) = self.load()? else {
                    return self.status(db, None);
                };
                self.drain(db, account.id, |id, n| anilist::advance(&account, id, n))
            }
        };
        self.status(db, result.unwrap_or_else(Some))
    }
}

#[tauri::command]
pub async fn tracking_status(state: State<'_, Library>, provider: Provider) -> Result<Status> {
    with_db(&state, move |db| provider.status(db, None)).await
}

#[tauri::command]
pub fn tracking_cancel(provider: Provider) {
    provider.cancelled().store(true, Ordering::Release);
}

#[tauri::command]
pub async fn tracking_connect(state: State<'_, Library>, provider: Provider) -> Result<Status> {
    with_db(&state, move |db| {
        let grant = auth::authorize(provider)?;
        match provider {
            Mal => {
                let (account, tokens) = mal::Api::new()?.login(grant)?;
                let mut cache = MAL_SESSION.lock().map_err(err)?;
                let status = provider.connect(db, account)?;
                *cache = Some(tokens);
                Ok(status)
            }
            AniList => {
                let account = anilist::login(grant)?;
                let _guard = ANILIST_SESSION.lock().map_err(err)?;
                provider.connect(db, account)
            }
        }
    })
    .await
}

#[tauri::command]
pub async fn tracking_disconnect(state: State<'_, Library>, provider: Provider) -> Result<Status> {
    tracking_cancel(provider);
    with_db(&state, move |db| match provider {
        Mal => {
            let mut cache = MAL_SESSION.lock().map_err(err)?;
            *cache = None;
            provider.disconnect(db)
        }
        AniList => {
            let _guard = ANILIST_SESSION.lock().map_err(err)?;
            provider.disconnect(db)
        }
    })
    .await
}

#[tauri::command]
pub async fn tracking_sync(state: State<'_, Library>, provider: Provider) -> Result<Status> {
    with_db(&state, move |db| provider.sync(db)).await
}

impl Provider {
    #[cfg(test)]
    fn target(self) -> String {
        format!("Candyplay/Tests/{}/{}", self.name(), std::process::id())
    }
}

#[cfg(test)]
mod tests;

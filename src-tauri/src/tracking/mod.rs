pub(crate) mod activity;
mod anilist;
mod auth;
pub(crate) mod collection;
pub(crate) use auth::browse;
mod mal;
mod undo;

use crate::{
    artwork,
    catalog::{self, err, rows, Result, Snapshot},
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
    Set(Box<undo::Update>),
}

/// Services with an account, for the report.
pub fn connected() -> Vec<&'static str> {
    PROVIDERS
        .into_iter()
        .filter(|p| matches!(p.load(), Ok(Some(_))))
        .map(Provider::name)
        .collect()
}

#[derive(Deserialize)]
pub struct Approval {
    account: u64,
    title: String,
    season: u32,
    episode: u32,
    discard: bool,
}

#[derive(Serialize)]
struct Pending {
    title: String,
    season: u32,
    #[serde(flatten)]
    playback: Playback,
}

#[derive(Serialize)]
struct Playback {
    episode: u32,
    // Local dates of episode 1 (if queued) and the highest queued episode.
    // Entries queued before date tracking have neither.
    #[serde(skip)]
    first_on: Option<String>,
    #[serde(skip)]
    watched_on: Option<String>,
}

#[derive(Serialize)]
struct Completion {
    title: String,
    season: u32,
    id: u64,
}

#[derive(Serialize, Default)]
struct Changes {
    updated: bool,
    completed: Vec<Completion>,
}

#[derive(Serialize)]
pub struct Status {
    changes: Changes,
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
        let table = self.table();
        // One update per season, but episode 1 and the highest episode can be days apart.
        rows(
            db,
            &format!(
                "WITH latest AS (
                    SELECT account,title,season,MAX(episode) AS episode,
                           MAX(watched_on) FILTER (WHERE episode=1) AS first_on
                    FROM {table} WHERE account=? GROUP BY account,title,season
                )
                SELECT title,season,episode,first_on,watched_on
                FROM latest JOIN {table} USING(account,title,season,episode)"
            ),
            [account],
            |r| {
                Ok(Pending {
                    title: r.get(0)?,
                    season: r.get(1)?,
                    playback: Playback {
                        episode: r.get(2)?,
                        first_on: r.get(3)?,
                        watched_on: r.get(4)?,
                    },
                })
            },
        )
    }

    fn status(self, db: &Connection, issue: Option<String>) -> Result<Status> {
        // Updates run in the background, and the message on screen disappears when they succeed.
        if let Some(issue) = &issue {
            crate::report::note(issue);
        }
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
            changes: Changes::default(),
            account_id: account.as_ref().map(|a| a.id),
            user: account.map(|a| a.name),
            configured: self.client_id().is_some(),
            pending,
            issue,
        })
    }

    // Keep the original threshold and local viewing date across offline retries.
    fn enqueue(self, db: &Connection, account: u64, id: i64, percent: u8) -> Result<bool> {
        self.queue(db, account, id, percent, true)
    }

    /// Without a date, the list keeps its own start and finish dates.
    fn queue(
        self,
        db: &Connection,
        account: u64,
        id: i64,
        percent: u8,
        dated: bool,
    ) -> Result<bool> {
        db.execute(
            &format!(
                "INSERT OR IGNORE INTO {}(account,title,season,episode,threshold,watched_on)
             SELECT ?1,m.title,m.season,m.episode,?3,
                    CASE WHEN ?4 THEN date(NULLIF(m.played,0)/1000,'unixepoch','localtime') END
             FROM media m
             WHERE m.id=?2 AND (m.watched OR (m.duration>0 AND m.position*100>=m.duration*?3))
               AND NOT m.unsure AND m.season>0 AND m.episode>0
               AND NOT EXISTS (SELECT 1 FROM artwork a WHERE a.title=m.title AND a.season=m.season
                 AND a.pinned AND a.data='null')",
                self.table()
            ),
            params![account, id, percent, dated],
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

    fn send_pending(
        self,
        db: &Connection,
        account: u64,
        changes: &mut Changes,
        approval: Option<&Approval>,
        mut advance: impl FnMut(u64, &Playback) -> Result<Outcome>,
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
            playback,
        } in self.pending(db, account)?
        {
            // A newer episode or a different account needs its own confirmation.
            if let Some(a) = approval {
                if (a.account, &a.title, a.season, a.episode)
                    != (account, &title, season, playback.episode)
                {
                    continue;
                }
                if a.discard {
                    db.execute(
                        &format!("DELETE FROM {table} WHERE account=? AND title=? AND season=? AND episode<=?"),
                        params![account, title, season, playback.episode],
                    ).map_err(err)?;
                    continue;
                }
            }
            let matched = match self {
                Mal => artwork::mal_id(db, &title, season),
                AniList => artwork::anilist_id(db, &title, season),
            };
            let id = match matched {
                Ok(Some(id)) => id,
                Ok(None) => {
                    issue.get_or_insert_with(|| {
                        t_with("tracking.unmatched", "service", self.name())
                    });
                    continue;
                }
                Err(error) => {
                    issue = Some(error);
                    continue;
                }
            };
            match advance(id, &playback)? {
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
                    changes.updated = true;
                    if update.after.status == Some(activity::WatchState::Finished)
                        && update.after.details.score == 0.
                    {
                        changes.completed.push(Completion {
                            title: title.clone(),
                            season,
                            id,
                        });
                    }
                    undo::remember(self, account, title.clone(), season, *update);
                }
                Outcome::Unchanged => (),
            }
            // A later episode may have been queued while the request was in flight.
            db.execute(
                &format!(
                    "DELETE FROM {table} WHERE account=? AND title=? AND season=? AND episode<=?"
                ),
                params![account, title, season, playback.episode],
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

    fn sync(self, db: &Connection, approval: Option<Approval>) -> Result<Status> {
        let mut changes = Changes::default();
        let account_id;
        let result = match self {
            Mal => {
                let mut cache = MAL_SESSION.lock().map_err(err)?;
                let Some(mut account) = self.load()? else {
                    return self.status(db, None);
                };
                let api = mal::Api::new()?;
                account_id = account.id;
                self.send_pending(
                    db,
                    account_id,
                    &mut changes,
                    approval.as_ref(),
                    |id, playback| api.advance(&mut account, &mut cache, id, playback),
                )
            }
            AniList => {
                let _guard = ANILIST_SESSION.lock().map_err(err)?;
                let Some(account) = self.load()? else {
                    return self.status(db, None);
                };
                account_id = account.id;
                self.send_pending(
                    db,
                    account_id,
                    &mut changes,
                    approval.as_ref(),
                    |id, playback| anilist::advance(&account, id, playback),
                )
            }
        };
        let mut status = self.status(db, result.unwrap_or_else(Some))?;
        if status.account_id == Some(account_id) {
            status.changes = changes;
        }
        Ok(status)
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

/// Marks a season as watched up to an episode and queues it for the chosen accounts.
#[tauri::command]
pub async fn watched_through(
    since: Option<i64>,
    state: State<'_, Library>,
    id: i64,
    providers: Vec<Provider>,
) -> Result<Snapshot> {
    with_db(&state, move |db| {
        catalog::watched_through(db, id)?;
        let mut warnings = Vec::new();
        for provider in providers {
            // The library is already saved, so a list that fails is only a warning.
            let queued = provider.load().and_then(|account| match account {
                Some(a) => provider.queue(db, a.id, id, 100, false),
                None => Ok(false),
            });
            warnings.extend(queued.err());
        }
        let mut res = catalog::snapshot_since(db, since)?;
        res.warnings.extend(warnings);
        Ok(res)
    })
    .await
}

#[tauri::command]
pub async fn tracking_sync(
    state: State<'_, Library>,
    provider: Provider,
    approval: Option<Approval>,
) -> Result<Status> {
    with_db(&state, move |db| provider.sync(db, approval)).await
}

impl Provider {
    #[cfg(test)]
    fn drain(
        self,
        db: &Connection,
        account: u64,
        advance: impl FnMut(u64, &Playback) -> Result<Outcome>,
    ) -> Result<Option<String>> {
        self.send_pending(db, account, &mut Changes::default(), None, advance)
    }

    #[cfg(test)]
    fn target(self) -> String {
        format!("Candyplay/Tests/{}/{}", self.name(), std::process::id())
    }
}

#[cfg(test)]
mod tests;

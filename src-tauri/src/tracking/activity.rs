use super::{anilist, mal, undo, Account, Provider, ANILIST_SESSION, MAL_SESSION};
use crate::{
    catalog::{err, Result},
    texts::t,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum WatchState {
    Pending,
    Watching,
    Paused,
    Dropped,
    Finished,
    Rewatching,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Default)]
pub(super) enum Scale {
    #[default]
    #[serde(rename = "POINT_10")]
    Ten,
    #[serde(rename = "POINT_10_DECIMAL")]
    Decimal,
    #[serde(rename = "POINT_100")]
    Hundred,
    #[serde(rename = "POINT_5")]
    Five,
    #[serde(rename = "POINT_3")]
    Three,
}

impl Scale {
    pub fn accepts(self, score: f64) -> bool {
        let max = match self {
            Self::Three => 3.,
            Self::Five => 5.,
            Self::Hundred => 100.,
            _ => 10.,
        };
        let steps = if self == Self::Decimal { 10. } else { 1. };
        (0.0..=max).contains(&score) && (score * steps).fract() == 0.
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub(super) media_id: u64,
    pub(super) status: Option<WatchState>,
    pub(super) progress: u32,
    pub(super) total: Option<u32>,
    pub(super) score: f64,
    pub(super) scale: Scale,
    pub(super) revision: Option<String>,
}

#[derive(Deserialize)]
pub struct Change {
    pub(super) before: Activity,
    pub(super) status: WatchState,
    pub(super) progress: Option<u32>,
    pub(super) score: Option<f64>,
}

// Only the native history can request removal of an entry created during this session.
pub(super) enum Request {
    Read,
    Edit(Change),
    Undo(undo::Update),
}

impl Activity {
    pub(super) fn new(media_id: u64, total: u32, scale: Scale) -> Self {
        Self {
            media_id,
            status: None,
            progress: 0,
            total: (total > 0).then_some(total),
            score: 0.,
            scale,
            revision: None,
        }
    }

    pub(super) fn requested(&self, request: Request) -> Result<Option<Activity>> {
        let change = match request {
            Request::Read => return Ok(None),
            Request::Undo(update) => {
                if update.after != *self
                    || (update.before.status.is_none() && self.revision.is_none())
                {
                    return Err(t("tracking.changed"));
                }
                return Ok(Some(update.before));
            }
            Request::Edit(change) => change,
        };
        if change.before != *self {
            return Err(t("tracking.changed"));
        }
        let mut target = self.clone();
        target.status = Some(change.status);
        if let Some(progress) = change.progress {
            if progress > self.total.unwrap_or(i32::MAX as u32) {
                return Err(t("tracking.invalidEdit"));
            }
            target.progress = progress;
        }
        if let Some(score) = change.score {
            if !self.scale.accepts(score) {
                return Err(t("tracking.invalidEdit"));
            }
            target.score = score;
        }
        if change.status == WatchState::Finished
            && (self.status != target.status || change.progress.is_some())
        {
            target.progress = self.total.unwrap_or(target.progress);
        }
        Ok((target != *self).then_some(target))
    }

    // A seek, replay or an older offline job must never roll a list back.
    pub(super) fn advance(&self, episode: u32) -> super::Outcome {
        use super::Outcome;
        if episode == 0 || self.total.is_some_and(|n| episode > n) {
            return Outcome::OutOfRange;
        }
        if self.progress >= episode
            || matches!(
                self.status,
                Some(WatchState::Finished | WatchState::Rewatching)
            )
        {
            return Outcome::Unchanged;
        }
        let mut after = self.clone();
        after.progress = episode;
        after.status = Some(if self.total == Some(episode) {
            WatchState::Finished
        } else {
            WatchState::Watching
        });
        Outcome::Set(undo::Update {
            before: self.clone(),
            after,
        })
    }
}

impl Provider {
    pub(super) fn activity_account(self, id: u64) -> Result<Account> {
        self.load()?
            .filter(|a| a.id == id && id > 0)
            .ok_or_else(|| t("tracking.accountChanged"))
    }
}

async fn execute(
    provider: Provider,
    account_id: u64,
    media_id: u64,
    request: Request,
) -> Result<Activity> {
    if media_id == 0 || media_id > i32::MAX as u64 {
        return Err(t("tracking.missing"));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let finish = |activity: Activity| {
            undo::reconcile(provider, account_id, &activity);
            Ok(activity)
        };
        // Use the same session locks as automatic progress updates and account changes.
        match provider {
            Provider::Mal => {
                let mut cache = MAL_SESSION.lock().map_err(err)?;
                let mut account = provider.activity_account(account_id)?;
                finish(mal::Api::new()?.activity(&mut account, &mut cache, media_id, request)?)
            }
            Provider::AniList => {
                let _guard = ANILIST_SESSION.lock().map_err(err)?;
                let account = provider.activity_account(account_id)?;
                finish(anilist::activity(&account, media_id, request)?)
            }
        }
    })
    .await
    .map_err(err)?
}

#[tauri::command]
pub async fn tracking_activity(
    provider: Provider,
    account_id: u64,
    media_id: u32,
    change: Option<Change>,
) -> Result<Activity> {
    execute(
        provider,
        account_id,
        u64::from(media_id),
        change.map_or(Request::Read, Request::Edit),
    )
    .await
}

#[tauri::command]
pub async fn tracking_undo(provider: Provider, account_id: u64, key: u64) -> Result<Activity> {
    let update = undo::lookup(provider, account_id, key)?;
    execute(
        provider,
        account_id,
        update.after.media_id,
        Request::Undo(update),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_changes_against_the_selected_anime_before_writing() {
        let current = Activity {
            status: Some(WatchState::Paused),
            progress: 3,
            ..Activity::new(42, 12, Scale::Ten)
        };
        let before = serde_json::to_value(&current).unwrap();
        let edit = |before: &serde_json::Value, progress: u32, score: f64| {
            Request::Edit(
                serde_json::from_value(
                    json!({"before":before,"status":"paused","progress":progress,"score":score}),
                )
                .unwrap(),
            )
        };
        assert!(current.requested(Request::Read).unwrap().is_none());
        assert!(current.requested(edit(&before, 3, 0.)).unwrap().is_none());
        let changed = current.requested(edit(&before, 0, 8.)).unwrap().unwrap();
        assert_eq!((changed.progress, changed.score), (0, 8.));
        for (n, score) in [(13, 0.), (3, 8.5), (3, 11.), (2, -1.)] {
            assert!(current.requested(edit(&before, n, score)).is_err());
        }
        for (key, new) in [
            ("mediaId", 43),
            ("total", 24),
            ("progress", 4),
            ("score", 6),
        ] {
            let mut stale = before.clone();
            stale[key] = json!(new);
            assert!(current.requested(edit(&stale, 4, 8.)).is_err());
        }
        assert!(Scale::Decimal.accepts(8.7));
        assert!(!Scale::Decimal.accepts(8.75));
        assert!(!Scale::Three.accepts(4.));
        assert!(Scale::Hundred.accepts(98.));
        assert!(!Scale::Five.accepts(6.));
    }
}

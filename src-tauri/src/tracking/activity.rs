use super::{anilist, mal, Account, Provider, ANILIST_SESSION, MAL_SESSION};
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

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub(super) media_id: u64,
    pub(super) status: Option<WatchState>,
    pub(super) progress: u32,
    pub(super) total: Option<u32>,
}

#[derive(Deserialize)]
pub struct Change {
    pub(super) before: Activity,
    pub(super) status: WatchState,
}

impl Activity {
    // A player sync or an edit on the service can happen while the form is open.
    pub(super) fn requested(&self, change: Option<Change>) -> Result<Option<WatchState>> {
        let Some(change) = change else {
            return Ok(None);
        };
        if change.before != *self {
            return Err(t("tracking.changed"));
        }
        Ok((self.status != Some(change.status)).then_some(change.status))
    }
}

impl Provider {
    pub(super) fn activity_account(self, id: u64) -> Result<Account> {
        self.load()?
            .filter(|a| a.id == id && id > 0)
            .ok_or_else(|| t("tracking.accountChanged"))
    }
}

// Use the same session locks as automatic progress updates and account changes.
#[tauri::command]
pub async fn tracking_activity(
    provider: Provider,
    account_id: u64,
    media_id: u32,
    change: Option<Change>,
) -> Result<Activity> {
    if media_id == 0 || media_id > i32::MAX as u32 {
        return Err(t("tracking.missing"));
    }
    let id = u64::from(media_id);
    tauri::async_runtime::spawn_blocking(move || match provider {
        Provider::Mal => {
            let mut cache = MAL_SESSION.lock().map_err(err)?;
            let mut account = provider.activity_account(account_id)?;
            mal::Api::new()?.activity(&mut account, &mut cache, id, change)
        }
        Provider::AniList => {
            let _guard = ANILIST_SESSION.lock().map_err(err)?;
            let account = provider.activity_account(account_id)?;
            anilist::activity(&account, id, change)
        }
    })
    .await
    .map_err(err)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_changes_against_the_selected_anime_before_writing() {
        let before = json!({"mediaId":42, "status":"paused", "progress":3, "total":12});
        let current: Activity = serde_json::from_value(before.clone()).unwrap();
        assert_eq!(serde_json::to_value(&current).unwrap(), before);
        let edit = |value: &serde_json::Value, state: &str| {
            serde_json::from_value::<Change>(json!({"before":value, "status":state})).unwrap()
        };
        assert_eq!(current.requested(None).unwrap(), None);
        assert_eq!(
            current.requested(Some(edit(&before, "paused"))).unwrap(),
            None
        );
        assert_eq!(
            current.requested(Some(edit(&before, "dropped"))).unwrap(),
            Some(WatchState::Dropped)
        );
        for (key, new) in [("mediaId", 43), ("total", 24), ("progress", 4)] {
            let mut stale = before.clone();
            stale[key] = json!(new);
            assert!(current.requested(Some(edit(&stale, "finished"))).is_err());
        }
        assert!(
            serde_json::from_value::<Change>(json!({"before":before,"status":"invalid"})).is_err()
        );
    }
}

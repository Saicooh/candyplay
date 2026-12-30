use super::{activity::Activity, Provider};
use crate::{catalog::Result, texts::t};
use serde::Serialize;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(super) struct Update {
    pub before: Activity,
    pub after: Activity,
}

#[derive(Clone, Serialize)]
pub(super) struct Receipt {
    key: u64,
    at: u64,
    #[serde(skip)]
    provider: Provider,
    #[serde(skip)]
    account: u64,
    title: String,
    season: u32,
    #[serde(flatten)]
    update: Update,
}

// Keep a bounded, session-only history. Never persist account activity to disk.
static RECENT: Mutex<Vec<Receipt>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(1);

pub(super) fn remember(
    provider: Provider,
    account: u64,
    title: String,
    season: u32,
    update: Update,
) {
    let mut history = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    let same = |r: &Receipt| {
        r.provider == provider
            && r.account == account
            && r.update.after.media_id == update.after.media_id
    };
    // Only chain changes when the previous revision was still current at the time of this write.
    let stale = history
        .iter()
        .find(|r| same(r))
        .is_some_and(|r| r.update.after != update.before);
    let mut count = 0;
    history.retain(|r| {
        if r.provider != provider {
            return true;
        }
        if r.account != account || (stale && same(r)) {
            return false;
        }
        count += 1;
        count < 20
    });
    history.insert(
        0,
        Receipt {
            key: NEXT.fetch_add(1, Ordering::Relaxed),
            at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            provider,
            account,
            title,
            season,
            update,
        },
    );
}

pub(super) fn recent(provider: Provider, account: u64) -> Vec<Receipt> {
    RECENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|r| r.provider == provider && r.account == account)
        .cloned()
        .collect()
}

pub(super) fn lookup(provider: Provider, account: u64, key: u64) -> Result<Update> {
    let history = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    let mut seen = std::collections::HashSet::new();
    for r in history
        .iter()
        .filter(|r| r.provider == provider && r.account == account)
    {
        if seen.insert(r.update.after.media_id) && r.key == key {
            return Ok(r.update.clone());
        }
    }
    Err(t("tracking.changed"))
}

pub(super) fn forget(provider: Provider, account: u64, media: Option<u64>) {
    RECENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|r| {
            r.provider != provider
                || r.account != account
                || media.is_some_and(|id| id != r.update.after.media_id)
        });
}

// Each undo creates a new remote revision. Only allow the preceding change if every
// other field matches the restored state. External edits invalidate the whole chain.
pub(super) fn reconcile(provider: Provider, account: u64, current: &Activity, restoring: bool) {
    let mut history = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    reconcile_history(&mut history, provider, account, current, restoring);
}

fn reconcile_history(
    history: &mut Vec<Receipt>,
    provider: Provider,
    account: u64,
    current: &Activity,
    restoring: bool,
) {
    let same = |r: &Receipt| {
        r.provider == provider
            && r.account == account
            && r.update.after.media_id == current.media_id
    };
    if restoring {
        if let Some(i) = history.iter().position(same) {
            history.remove(i);
        }
    }
    if let Some(latest) = history.iter_mut().find(|r| same(r)) {
        if restoring {
            latest.update.after.revision.clone_from(&current.revision);
        }
        if latest.update.after != *current {
            history.retain(|r| !same(r));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracking::activity::WatchState;

    #[test]
    fn undo_only_reopens_an_unchanged_previous_revision_for_that_account() {
        let entry = |progress: u32| Activity {
            media_id: 41,
            revision: Some(progress.to_string()),
            status: Some(WatchState::Watching),
            progress,
            total: Some(12),
            details: Default::default(),
        };
        let item = |n: u32, account| Receipt {
            key: n.into(),
            at: 0,
            provider: Provider::Mal,
            account,
            title: "Serie".into(),
            season: 1,
            update: Update {
                before: entry(n - 1),
                after: entry(n),
            },
        };
        let mut history = vec![item(3, 1), item(2, 1), item(1, 2)];
        let mut restored = entry(2);
        restored.revision = Some("revision after undo".into());
        reconcile_history(&mut history, Provider::Mal, 1, &restored, true);
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].update.after, restored);
        restored.details.notes = "changed elsewhere".into();
        reconcile_history(&mut history, Provider::Mal, 1, &restored, false);
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].account, 2);
    }
}

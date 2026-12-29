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
    #[serde(skip)]
    provider: Provider,
    #[serde(skip)]
    account: u64,
    title: String,
    season: u32,
    #[serde(flatten)]
    update: Update,
}

// Keep only the last automatic update per anime. Never persist account activity to disk.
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
    let mut count = 0;
    history.retain(|r| {
        if r.provider != provider {
            return true;
        }
        if r.account != account || r.update.after.media_id == update.after.media_id {
            return false;
        }
        count += 1;
        count < 20
    });
    history.insert(
        0,
        Receipt {
            key: NEXT.fetch_add(1, Ordering::Relaxed),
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
    RECENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|r| r.provider == provider && r.account == account && r.key == key)
        .map(|r| r.update.clone())
        .ok_or_else(|| t("tracking.changed"))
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

// A manual edit or a change elsewhere supersedes the old automatic update.
pub(super) fn reconcile(provider: Provider, account: u64, current: &Activity) {
    RECENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|r| {
            r.provider != provider
                || r.account != account
                || r.update.after.media_id != current.media_id
                || r.update.after == *current
        });
}

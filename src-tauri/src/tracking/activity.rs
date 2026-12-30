use super::{anilist, mal, undo, Account, Playback, Provider, ANILIST_SESSION, MAL_SESSION};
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

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub(super) struct Details {
    pub score: f64,
    pub format: String,
    pub start: String,
    pub finish: String,
    pub notes: String,
    pub repeat: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) revision: Option<String>,
    pub(super) media_id: u64,
    pub(super) status: Option<WatchState>,
    pub(super) progress: u32,
    pub(super) total: Option<u32>,
    #[serde(default)]
    pub(super) details: Details,
}

#[derive(Deserialize)]
pub struct Change {
    pub(super) before: Activity,
    pub(super) status: WatchState,
    #[serde(default)]
    pub(super) fields: Fields,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
pub struct Progress {
    status: WatchState,
    progress: u32,
}

#[derive(Default, Deserialize)]
pub(super) struct Fields {
    pub progress: Option<u32>,
    pub score: Option<f64>,
    pub start: Option<String>,
    pub finish: Option<String>,
    pub notes: Option<String>,
    pub repeat: Option<u32>,
}

impl Fields {
    // Only send dates changed by this playback, in either direction for undo.
    pub fn playback(before: &Activity, after: &Activity) -> Self {
        let old = &before.details;
        let new = &after.details;
        Self {
            progress: Some(after.progress),
            start: (old.start != new.start).then(|| new.start.clone()),
            finish: (old.finish != new.finish).then(|| new.finish.clone()),
            ..Default::default()
        }
    }

    pub fn matches(&self, saved: &Activity) -> bool {
        let details = &saved.details;
        self.progress.is_none_or(|p| p == saved.progress)
            && self.score.is_none_or(|s| s == details.score)
            && self.repeat.is_none_or(|n| n == details.repeat)
            && self.start.as_ref().is_none_or(|s| s == &details.start)
            && self.finish.as_ref().is_none_or(|s| s == &details.finish)
            && self.notes.as_ref().is_none_or(|s| s == &details.notes)
    }

    pub fn empty(&self) -> bool {
        self.progress.is_none()
            && self.score.is_none()
            && self.start.is_none()
            && self.finish.is_none()
            && self.notes.is_none()
            && self.repeat.is_none()
    }
}

pub(super) fn date(value: &str) -> Option<[u32; 3]> {
    if value.len() != 10 || !value.is_ascii() || &value[4..5] != "-" || &value[7..8] != "-" {
        return None;
    }
    let year: u32 = value[..4].parse().ok()?;
    let month: u32 = value[5..7].parse().ok()?;
    let day: u32 = value[8..].parse().ok()?;
    let limit = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    (year > 0 && (1..=limit).contains(&day)).then_some([year, month, day])
}

#[derive(Clone, Deserialize)]
pub struct Review {
    title: String,
    season: Option<u32>,
}

impl Review {
    pub(super) fn record(
        self,
        provider: Provider,
        account: u64,
        before: Activity,
        after: &Activity,
    ) {
        undo::remember(
            provider,
            account,
            self.title,
            self.season.unwrap_or(0),
            undo::Update {
                before,
                after: after.clone(),
            },
        );
    }
}

pub(super) enum Request {
    Read,
    Edit(Change),
    Merge {
        before: Option<Progress>,
        after: Progress,
        review: Option<Review>,
    },
    Undo(Box<undo::Update>),
}

impl Request {
    pub(super) fn review(&self) -> Option<Review> {
        match self {
            Self::Merge { review, .. } => review.clone(),
            _ => None,
        }
    }
}

pub(super) enum Action {
    Read,
    Save(Change),
    Remove(Activity),
}

impl Activity {
    pub(super) fn resolve(&self, request: Request) -> Result<Action> {
        let change = match request {
            Request::Read => return Ok(Action::Read),
            Request::Edit(change) => change,
            Request::Merge {
                before,
                after,
                review,
            } => {
                // The list preview contains no private details. Check it against the live
                // destination under its session lock, then change only status and progress.
                let current = self.status.map(|status| Progress {
                    status,
                    progress: self.progress,
                });
                if current != before
                    || current == Some(after)
                    || (review.is_none() && current.is_some() && after.progress <= self.progress)
                    || (self.status == Some(WatchState::Rewatching))
                        != (after.status == WatchState::Rewatching)
                    || self.total.is_some_and(|total| {
                        after.progress > total
                            || (after.status == WatchState::Finished && after.progress != total)
                    })
                {
                    return Ok(Action::Read);
                }
                Change {
                    before: self.clone(),
                    status: after.status,
                    fields: Fields {
                        progress: Some(after.progress),
                        ..Default::default()
                    },
                }
            }
            Request::Undo(update) => {
                if update.after != *self || self.revision.is_none() {
                    return Err(t("tracking.changed"));
                }
                let Some(status) = update.before.status else {
                    return Ok(Action::Remove(update.before));
                };
                // The verified receipt can restore an empty date. Manual edits require
                // a complete date and must still go through requested() below.
                return Ok(Action::Save(Change {
                    fields: Fields::playback(&update.after, &update.before),
                    before: update.after,
                    status,
                }));
            }
        };
        Ok(self
            .requested(Some(change))?
            .map_or(Action::Read, Action::Save))
    }

    // A player sync or an edit on the service can happen while the form is open.
    pub(super) fn requested(&self, change: Option<Change>) -> Result<Option<Change>> {
        let Some(mut change) = change else {
            return Ok(None);
        };
        if change.before != *self {
            return Err(t("tracking.changed"));
        }
        let fields = &mut change.fields;
        let status_changed = self.status != Some(change.status);
        if !status_changed && fields.empty() {
            return Ok(None);
        }
        if change.status == WatchState::Finished
            && (status_changed || fields.progress.is_some())
            && self.total.is_some()
        {
            fields.progress = self.total;
        }
        let (max, step) = match self.details.format.as_str() {
            "POINT_100" => (100., 1.),
            "POINT_10_DECIMAL" => (10., 10.),
            "POINT_5" => (5., 1.),
            "POINT_3" => (3., 1.),
            _ => (10., 1.),
        };
        let invalid = fields
            .progress
            .is_some_and(|p| p > self.total.unwrap_or(i32::MAX as u32))
            || fields
                .score
                .is_some_and(|v| !(0.0..=max).contains(&v) || (v * step).fract() != 0.)
            || fields.repeat.is_some_and(|n| n > 9999)
            || fields
                .notes
                .as_ref()
                .is_some_and(|s| s.chars().count() > 10000)
            || [&fields.start, &fields.finish]
                .into_iter()
                .flatten()
                .any(|s| date(s).is_none());
        let start = fields.start.as_ref().unwrap_or(&self.details.start);
        let end = fields.finish.as_ref().unwrap_or(&self.details.finish);
        if invalid
            || ((fields.start.is_some() || fields.finish.is_some())
                && date(start).is_some()
                && date(end).is_some()
                && start > end)
        {
            return Err(t("tracking.invalidEdit"));
        }
        Ok(Some(change))
    }

    // A seek, replay or an older offline job must never roll a list back.
    pub(super) fn advance(&self, playback: &Playback) -> super::Outcome {
        use super::Outcome;
        let episode = playback.episode;
        if episode == 0 || self.total.is_some_and(|n| episode > n) {
            return Outcome::OutOfRange;
        }
        if self.progress >= episode
            || self.details.repeat > 0
            || matches!(
                self.status,
                Some(WatchState::Finished | WatchState::Rewatching)
            )
        {
            return Outcome::Unchanged;
        }
        let mut after = self.clone();
        after.progress = episode;
        let finished = self.total == Some(episode);
        after.status = Some(if finished {
            WatchState::Finished
        } else {
            WatchState::Watching
        });
        // Never infer a start from a later episode or replace an existing (even partial) date.
        let details = &mut after.details;
        if self.progress == 0 && details.start.is_empty() && details.finish.is_empty() {
            if let Some(day) = playback.first_on.as_ref().filter(|s| date(s).is_some()) {
                details.start.clone_from(day);
            }
        }
        if finished && details.finish.is_empty() {
            if let Some(day) = playback.watched_on.as_ref().filter(|day| {
                date(day).is_some() && (date(&details.start).is_none() || *day >= &details.start)
            }) {
                details.finish.clone_from(day);
            }
        }
        Outcome::Set(Box::new(undo::Update {
            before: self.clone(),
            after,
        }))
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
    crate::run(move || {
        let restoring = matches!(request, Request::Undo(_));
        let finish = |activity: Activity| {
            undo::reconcile(provider, account_id, &activity, restoring);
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
pub async fn tracking_merge(
    provider: Provider,
    account_id: u64,
    media_id: u32,
    before: Option<Progress>,
    after: Progress,
    review: Option<Review>,
) -> Result<Activity> {
    execute(
        provider,
        account_id,
        u64::from(media_id),
        Request::Merge {
            before,
            after,
            review,
        },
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
        Request::Undo(Box::new(update)),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merging_never_rolls_back_or_overwrites_a_changed_entry() {
        let mut current = Activity {
            media_id: 72,
            revision: None,
            status: None,
            progress: 0,
            total: Some(12),
            details: Details::default(),
        };
        let progress = |status, progress| Progress { status, progress };
        let pending = progress(WatchState::Pending, 0);
        let watching = progress(WatchState::Watching, 4);
        let merge = |before, after| Request::Merge {
            before,
            after,
            review: None,
        };
        assert!(matches!(
            current.resolve(merge(None, pending)),
            Ok(Action::Save(_))
        ));
        assert!(matches!(
            current.resolve(merge(None, progress(WatchState::Rewatching, 2))),
            Ok(Action::Read)
        ));
        current.status = Some(watching.status);
        current.progress = watching.progress;
        current.details.notes = "private".into();
        let next = progress(WatchState::Paused, 8);
        for request in [
            merge(None, next),
            merge(Some(pending), next),
            merge(Some(progress(WatchState::Watching, 3)), next),
            merge(Some(progress(WatchState::Paused, 4)), next),
            merge(Some(watching), pending),
            merge(Some(watching), progress(WatchState::Paused, 4)),
            merge(Some(watching), progress(WatchState::Finished, 10)),
            merge(Some(watching), progress(WatchState::Watching, 13)),
        ] {
            assert!(matches!(current.resolve(request), Ok(Action::Read)));
        }
        let Action::Save(change) = current.resolve(merge(Some(watching), next)).unwrap() else {
            panic!("expected a progress update")
        };
        assert_eq!(change.before, current);
        assert_eq!(change.status, next.status);
        assert_eq!(change.fields.progress, Some(8));
        assert!(change.fields.notes.is_none() && change.fields.score.is_none());
        let reviewed = |after| Request::Merge {
            before: Some(watching),
            after,
            review: Some(Review {
                title: "Serie".into(),
                season: Some(1),
            }),
        };
        assert!(matches!(
            current.resolve(reviewed(pending)),
            Ok(Action::Save(_))
        ));
        for n in [2, 4, 7] {
            assert!(matches!(
                current.resolve(reviewed(progress(WatchState::Rewatching, n))),
                Ok(Action::Read)
            ));
        }
    }

    #[test]
    fn validates_changes_against_the_selected_anime_before_writing() {
        let before = json!({"mediaId":42, "status":"paused", "progress":3, "total":12, "details":Details::default()});
        let current: Activity = serde_json::from_value(before.clone()).unwrap();
        assert_eq!(serde_json::to_value(&current).unwrap(), before);
        let edit = |value: &serde_json::Value, state: &str| {
            serde_json::from_value::<Change>(json!({"before":value, "status":state})).unwrap()
        };
        assert!(current.requested(None).unwrap().is_none());
        assert!(current
            .requested(Some(edit(&before, "paused")))
            .unwrap()
            .is_none());
        assert_eq!(
            current
                .requested(Some(edit(&before, "dropped")))
                .unwrap()
                .unwrap()
                .status,
            WatchState::Dropped
        );
        for (fields, ok) in [
            (json!({"progress":4}), true),
            (json!({"progress":13}), false),
            (json!({"score":9.5}), false),
            (json!({"start":"2024-02-29"}), true),
            (json!({"start":"2025-02-29"}), false),
            (json!({"start":"2026-10-12","finish":"2026-09-01"}), false),
        ] {
            let change =
                serde_json::from_value(json!({"before":before,"status":"paused","fields":fields}))
                    .unwrap();
            assert_eq!(current.requested(Some(change)).is_ok(), ok);
        }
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

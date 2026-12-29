use super::{activity::WatchState, anilist, mal, Provider, ANILIST_SESSION, MAL_SESSION};
use crate::{
    catalog::{err, Result},
    texts::t,
};
use serde::Serialize;

// Private summaries stay out of the public discovery cache. Notes are fetched only on edit.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Item {
    pub id: u64,
    pub mal_id: Option<u64>,
    pub title: String,
    pub english: Option<String>,
    pub native: Option<String>,
    pub cover: Option<String>,
    pub thumbnail: Option<String>,
    pub genres: Vec<String>,
    pub year: Option<u32>,
    pub format: Option<String>,
    pub total: Option<u32>,
    pub status: WatchState,
    pub progress: u32,
    pub score: f64,
    pub updated: String,
    pub minutes: Option<u32>,
}

#[derive(Serialize)]
pub struct Page {
    pub(super) items: Vec<Item>,
    pub(super) more: bool,
    pub(super) format: String,
}

// One page per call, releasing the account lock between pages for player syncs.
#[tauri::command]
pub async fn tracking_page(provider: Provider, account_id: u64, page: u32) -> Result<Page> {
    if !(1..=10000).contains(&page) {
        return Err(t(match provider {
            Provider::Mal => "mal.response",
            Provider::AniList => "anilist.failed",
        }));
    }
    tauri::async_runtime::spawn_blocking(move || match provider {
        Provider::Mal => {
            let mut cache = MAL_SESSION.lock().map_err(err)?;
            let mut account = provider.activity_account(account_id)?;
            mal::Api::new()?.page(&mut account, &mut cache, page)
        }
        Provider::AniList => {
            let _guard = ANILIST_SESSION.lock().map_err(err)?;
            anilist::page(&provider.activity_account(account_id)?, page)
        }
    })
    .await
    .map_err(err)?
}

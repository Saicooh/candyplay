use crate::{
    catalog::{err, Result},
    texts::t,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Feed {
    Home,
    Day,
    Browse,
    Detail,
    Mal,
}

// Only fixed public queries can go through the shared client.
#[tauri::command]
pub async fn discover(feed: Feed, variables: Value) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        let operation = match feed {
            Feed::Home => include_str!("../../../src/discovery/home.graphql"),
            Feed::Day => include_str!("../../../src/discovery/day.graphql"),
            Feed::Browse => include_str!("../../../src/discovery/browse.graphql"),
            Feed::Detail => include_str!("../../../src/discovery/detail.graphql"),
            Feed::Mal => return super::http::mal_ranking(&variables),
        };
        if let Some(search) = variables.get("search") {
            super::safe_query(search.as_str().unwrap_or_default())?;
        }
        let query = format!(
            "{}\n{}",
            operation,
            include_str!("../../../src/discovery/card.graphql")
        );
        let mut response =
            super::http::discovery_graphql(json!({ "query": query, "variables": variables }))?;
        if response["errors"].as_array().is_some_and(|e| !e.is_empty()) {
            return Err(t("anilist.failed"));
        }
        Ok(response["data"].take())
    })
    .await
    .map_err(err)?
}

#[tauri::command]
pub fn trailer(id: String) -> Result<()> {
    if id.len() != 11
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return Err(t("anilist.failed"));
    }
    crate::tracking::browse(&format!("https://www.youtube.com/watch?v={id}"))
}

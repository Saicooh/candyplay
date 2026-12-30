use crate::{catalog::Result, texts::t};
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
    crate::run(move || {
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

#[test]
#[ignore = "contacts AniList to check the shared catalog and episode alert query"]
fn live_browse_with_optional_sequels() {
    // Ordinary searches omit the variable. AniList rejects a non-null Boolean with a default.
    let mut variables = json!({ "page": 1, "ids": [16498] });
    for with_sequels in [false, true] {
        if with_sequels {
            variables["withSequels"] = json!(true);
        }
        let data =
            tauri::async_runtime::block_on(discover(Feed::Browse, variables.clone())).unwrap();
        let card = &data["Page"]["media"][0];
        assert_eq!(card["id"], 16498);
        assert_eq!(card["relations"]["edges"].is_array(), with_sequels);
    }
}

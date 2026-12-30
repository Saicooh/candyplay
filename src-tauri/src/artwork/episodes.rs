use crate::{catalog::Result, texts::t};
use regex::Regex;
use std::{collections::BTreeMap, sync::LazyLock};

type Tags = BTreeMap<u32, &'static str>;

// Only trust a type badge in the same row as a link to this exact anime and episode.
// Titles, episode order and search results are not classification signals.
fn parse(html: &str, id: u32, offset: u32) -> Option<Tags> {
    static LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"href="https://myanimelist\.net/anime/(\d+)/[^"/]+/episode/(\d+)""#).unwrap()
    });
    static BADGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"<span class="[^"]*\bicon-episode-type-bg\b[^"]*">\s*(Filler|Recap)\s*</span>"#,
        )
        .unwrap()
    });
    let mut tags = Tags::new();
    let mut found = false;
    for row in html
        .split("</tr>")
        .filter(|r| r.contains("episode-list-data"))
    {
        let Some(link) = LINK.captures(row) else {
            continue;
        };
        let number = link[2].parse::<u32>().ok()?;
        if link[1].parse::<u32>().ok()? != id || number <= offset || number > offset + 100 {
            return None;
        }
        found = true;
        if let Some(badge) = BADGE.captures(row) {
            tags.insert(
                number,
                if &badge[1] == "Filler" {
                    "filler"
                } else {
                    "recap"
                },
            );
        }
    }
    // Don't cache an error page as an anime with no tagged episodes.
    found.then_some(tags)
}

#[tauri::command]
pub async fn episode_tags(id: u32, offset: u32) -> Result<Tags> {
    if id == 0 || offset > 99_900 || offset % 100 != 0 {
        return Err(t("mal.response"));
    }
    crate::run(move || {
        let html = super::http::episode_page(id, offset)?;
        parse(&html, id, offset).ok_or_else(|| t("mal.response"))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(number: u32, badge: &str) -> String {
        format!(
            r#"<tr class="episode-list-data"><td class="episode-title fs12">{badge}
            <a href="https://myanimelist.net/anime/20/Naruto/episode/{number}">Recap</a></td></tr>"#
        )
    }

    #[test]
    fn uses_badges_and_absolute_numbers_across_pages() {
        let page = row(
            101,
            r#"<span class="fl-r icon-episode-type-bg">Filler</span>"#,
        ) + &row(102, "")
            + &row(111, r#"<span class="icon-episode-type-bg">Recap</span>"#);
        assert_eq!(
            parse(&page, 20, 100),
            Some(Tags::from([(101, "filler"), (111, "recap")]))
        );
        assert_eq!(parse(&page, 20, 0), None);
        assert_eq!(parse(&page, 21, 100), None);
    }

    #[test]
    fn distinguishes_unmarked_episodes_from_invalid_pages() {
        assert_eq!(parse(&row(1, ""), 20, 0), Some(Tags::new()));
        assert_eq!(parse("Please try again later", 20, 0), None);
    }

    #[test]
    #[ignore = "contacts MyAnimeList to check the current episode page markup"]
    fn live_episode_pages() {
        let first = super::super::http::episode_page(20, 0).unwrap();
        let tags = parse(&first, 20, 0).unwrap();
        assert_eq!(tags[&26], "recap");
        assert_eq!(tags[&97], "filler");
        let second = super::super::http::episode_page(20, 100).unwrap();
        assert_eq!(parse(&second, 20, 100).unwrap()[&101], "filler");
    }
}

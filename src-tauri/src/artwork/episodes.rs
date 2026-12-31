use super::filler::{self, Episode, Kind};
use crate::{catalog::Result, texts::t};
use regex::Regex;
use serde::Serialize;
use std::{collections::BTreeMap, sync::LazyLock};

type Tags = BTreeMap<u32, &'static str>;

#[derive(Debug, Default, PartialEq)]
struct Page {
    titles: Vec<String>,
    episodes: BTreeMap<u32, Episode>,
    tags: Tags,
}

#[derive(Serialize)]
pub struct Guide {
    tags: Tags,
    /// AnimeFillerList didn't answer, so these are only MyAnimeList's labels.
    partial: bool,
}

// Only trust a type badge in the same row as a link to this exact anime and episode.
// Titles, episode order and search results are not classification signals.
fn parse(html: &str, id: u32, offset: u32) -> Option<Page> {
    static LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"href="https://myanimelist\.net/anime/(\d+)/[^"/]+/episode/(\d+)""#).unwrap()
    });
    static BADGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"<span class="[^"]*\bicon-episode-type-bg\b[^"]*">\s*(Filler|Recap)\s*</span>"#,
        )
        .unwrap()
    });
    static TITLE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"class="title-(?:name|english)\b[^"]*">(?:<strong>)?([^<]+)<"#).unwrap()
    });
    static SYNONYMS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<span class="dark_text">Synonyms:</span>\s*([^<]+)"#).unwrap()
    });
    static AIRED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"class="episode-aired[^"]*">\s*([A-Z][a-z]{2}) (\d+), (\d{4})"#).unwrap()
    });
    static NAME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<a href="[^"]*/episode/\d+" class="[^"]*\bfw-b\b[^"]*">([^<]*)<"#).unwrap()
    });
    let mut page = Page {
        titles: TITLE
            .captures_iter(html)
            .map(|title| filler::plain(&title[1]))
            .collect(),
        ..Default::default()
    };
    // Some guides use a synonym (Detective Conan) instead of either main title.
    if let Some(names) = SYNONYMS.captures(html) {
        page.titles
            .extend(names[1].split(',').map(|s| filler::plain(s.trim())));
    }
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
        let day = AIRED.captures(row).and_then(|date| {
            let month = "JanFebMarAprMayJunJulAugSepOctNovDec".find(&date[1])? / 3 + 1;
            Some(filler::day(
                date[3].parse().ok()?,
                month as i64,
                date[2].parse().ok()?,
            ))
        });
        let title = NAME
            .captures(row)
            .map_or("", |name| name.get(1).unwrap().as_str());
        page.episodes.insert(number, Episode::new(title, day));
        if let Some(badge) = BADGE.captures(row) {
            page.tags.insert(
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
    found.then_some(page)
}

/// AnimeFillerList decides what is filler. MyAnimeList adds the recaps, which the other site
/// doesn't tell apart, and covers the episodes missing there.
fn combine(mut tags: Tags, kinds: &BTreeMap<u32, Kind>, offset: u32) -> Tags {
    for (&number, kind) in kinds.range(offset + 1..=offset + 100) {
        if tags.get(&number) == Some(&"recap") {
            continue;
        }
        match kind {
            Kind::Canon => tags.insert(number, "main"),
            Kind::Mixed => tags.insert(number, "mixed"),
            Kind::Filler => tags.insert(number, "filler"),
        };
    }
    tags
}

#[tauri::command]
pub async fn episode_tags(id: u32, offset: u32) -> Result<Guide> {
    if id == 0 || offset > 99_900 || offset % 100 != 0 {
        return Err(t("mal.response"));
    }
    crate::run(move || {
        let html = super::http::episode_page(id, offset)?;
        let page = parse(&html, id, offset).ok_or_else(|| t("mal.response"))?;
        let kinds = filler::kinds(&page.titles, &page.episodes);
        Ok(Guide {
            partial: kinds.is_err(),
            tags: match kinds {
                Ok(Some(kinds)) => combine(page.tags, &kinds, offset),
                _ => page.tags,
            },
        })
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
            parse(&page, 20, 100).unwrap().tags,
            Tags::from([(101, "filler"), (111, "recap")])
        );
        assert_eq!(parse(&page, 20, 0), None);
        assert_eq!(parse(&page, 21, 100), None);
    }

    #[test]
    fn distinguishes_unmarked_episodes_from_invalid_pages() {
        assert_eq!(
            parse(&row(1, ""), 20, 0),
            Some(Page {
                episodes: BTreeMap::from([(1, Episode::new("", None))]),
                ..Default::default()
            })
        );
        assert_eq!(parse("Please try again later", 20, 0), None);
    }

    #[test]
    fn reads_titles_and_air_dates() {
        let page = format!(
            r#"<h1 class="title-name h1_bold_none"><strong>Kimetsu no Yaiba</strong></h1>
            <p class="title-english title-inherit">Demon&#039;s Slayer</p>
            <span class="dark_text">Synonyms:</span> KnY, Demon Slayer
            {}<td class="episode-aired nowrap">Oct 3, 2002</td></tr>{}"#,
            row(1, "")
                .replace("</tr>", "")
                .replace(r#"/1">Recap"#, r#"/1" class="fl-l fw-b ">Enter!"#),
            row(2, "")
        );
        let page = parse(&page, 20, 0).unwrap();
        assert_eq!(
            page.titles,
            ["Kimetsu no Yaiba", "Demon's Slayer", "KnY", "Demon Slayer"]
        );
        assert_eq!(page.episodes[&1], Episode::new("Enter!", Some(11_963)));
        assert_eq!(page.episodes[&2], Episode::new("", None));
    }

    #[test]
    fn anime_filler_list_decides_filler_and_keeps_recaps() {
        let mal = Tags::from([
            (101, "filler"),
            (102, "recap"),
            (103, "filler"),
            (105, "filler"),
        ]);
        let kinds = BTreeMap::from([
            (100, Kind::Filler),
            (101, Kind::Canon),
            (102, Kind::Filler),
            (103, Kind::Mixed),
            (104, Kind::Filler),
            (201, Kind::Filler),
        ]);
        assert_eq!(
            combine(mal, &kinds, 100),
            Tags::from([
                (101, "main"),
                (102, "recap"),
                (103, "mixed"),
                (104, "filler"),
                (105, "filler")
            ])
        );
    }

    #[test]
    #[ignore = "contacts MyAnimeList to check the current episode page markup"]
    fn live_episode_pages() {
        let first = super::super::http::episode_page(20, 0).unwrap();
        let tags = parse(&first, 20, 0).unwrap().tags;
        assert_eq!(tags[&26], "recap");
        assert_eq!(tags[&97], "filler");
        let second = super::super::http::episode_page(20, 100).unwrap();
        assert_eq!(parse(&second, 20, 100).unwrap().tags[&101], "filler");
    }

    #[test]
    #[ignore = "contacts MyAnimeList and AnimeFillerList to check how their episodes line up"]
    fn live_guides() {
        // Attack on Titan's third season, part two, is numbered from 50 in the other list.
        // Many Dragon Ball Z dates are a week late there, but the titles agree.
        for (id, offset, mixed, filler) in [
            (235, 900, 0, Some(996)),
            (20, 0, 7, Some(97)),
            (813, 0, 0, Some(9)),
            (813, 100, 0, Some(125)),
            (38524, 0, 0, None),
            (41467, 0, 0, None),
        ] {
            let html = super::super::http::episode_page(id, offset).unwrap();
            let page = parse(&html, id, offset).unwrap();
            let kinds = filler::kinds(&page.titles, &page.episodes)
                .unwrap()
                .unwrap();
            assert!(page
                .episodes
                .keys()
                .all(|number| kinds.contains_key(number)));
            let tags = combine(page.tags, &kinds, offset);
            if id == 235 {
                for number in [972, 973, 974, 983, 984, 993, 994, 995] {
                    assert_eq!(tags[&number], "main");
                }
            }
            assert_eq!(tags.get(&mixed).copied(), (mixed > 0).then_some("mixed"));
            assert!(filler.is_none_or(|number| tags[&number] == "filler"));
        }
    }
}

//! Episode types from animefillerlist.com. The site has no anime IDs and usually numbers every
//! season of a show in one list, so the name only suggests a show. Episode titles and air dates
//! confirm it and place the season.
use crate::{
    catalog::{err, Result},
    texts::t,
};
use regex::Regex;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Canon,
    Mixed,
    Filler,
}
/// An episode as MyAnimeList describes it.
#[derive(Debug, PartialEq)]
pub(super) struct Episode {
    title: String,
    day: Option<i64>,
}
impl Episode {
    pub fn new(title: &str, day: Option<i64>) -> Self {
        // "Episode 1" starts every season, so it can't tell them apart.
        let title = words(&plain(title));
        let number = title.strip_prefix("episode").unwrap_or(&title).trim();
        let generic = number.chars().all(|c| c.is_ascii_digit());
        Self {
            title: if generic { String::new() } else { title },
            day,
        }
    }
}
struct Row {
    number: u32,
    episode: Episode,
    kind: Kind,
}
struct Name {
    words: String,
    /// The Japanese title in parentheses, or a title without its year.
    alternative: bool,
    slug: String,
}
type Cache<T> = LazyLock<Mutex<T>>;

/// Days since 1970, so dates in neighboring months can be compared.
pub(super) fn day(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

pub(super) fn plain(html: &str) -> String {
    html.replace("&#039;", "'")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

fn words(title: &str) -> String {
    let title: String = title
        .replace('×', " x ")
        .replace(['\'', '’'], "")
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    title.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn index(html: &str) -> Vec<Name> {
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"<li><a href="/shows/([^"/?#]+)">([^<]+)</a>"#).unwrap());
    static PARTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.+?)\s*\((.+)\)\s*$").unwrap());
    let mut names = Vec::new();
    for link in LINK.captures_iter(html) {
        let title = plain(&link[2]);
        let mut add = |text: &str, alternative| {
            let words = words(text);
            if !words.is_empty() {
                names.push(Name {
                    words,
                    alternative,
                    slug: link[1].to_string(),
                });
            }
        };
        match PARTS.captures(&title) {
            Some(parts) if parts[2].parse::<u32>().is_ok() => {
                add(&title, false);
                add(&parts[1], true);
            }
            Some(parts) => {
                add(&parts[1], false);
                add(&parts[2], true);
            }
            None => add(&title, false),
        }
    }
    names
}

/// Shows whose whole name starts one of the titles, with the most specific first.
fn candidates(names: &[Name], titles: &[String]) -> Vec<String> {
    let titles: Vec<_> = titles.iter().map(|title| words(title)).collect();
    let mut found: Vec<_> = names
        .iter()
        .filter(|name| {
            titles.iter().any(|title| {
                title
                    .strip_prefix(&name.words)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
            })
        })
        .collect();
    found.sort_by_key(|name| (std::cmp::Reverse(name.words.len()), name.alternative));
    let mut slugs: Vec<String> = Vec::new();
    for name in found {
        if !slugs.contains(&name.slug) {
            slugs.push(name.slug.clone());
        }
    }
    slugs.truncate(3);
    slugs
}

fn show(html: &str) -> Vec<Row> {
    static ROW: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"<tr class="(\S+) [^"]*" id="eps-\d+"><td class="Number">(\d+)</td><td class="Title">(?:<a[^>]*>)?([^<]*).*?<td class="Date">(?:(\d{4})-(\d\d)-(\d\d))?"#,
        )
        .unwrap()
    });
    ROW.captures_iter(html)
        .filter_map(|row| {
            let kind = match &row[1] {
                "manga_canon" | "anime_canon" => Kind::Canon,
                "mixed_canon/filler" => Kind::Mixed,
                "filler" => Kind::Filler,
                _ => return None,
            };
            let part = |n| row.get(n)?.as_str().parse::<i64>().ok();
            Some(Row {
                number: row[2].parse().ok()?,
                episode: Episode::new(&row[3], (|| Some(day(part(4)?, part(5)?, part(6)?)))()),
                kind,
            })
        })
        .collect()
}

/// Number the show's rows like the anime by finding the shift that makes most episodes agree.
fn align(rows: &[Row], episodes: &BTreeMap<u32, Episode>) -> Option<BTreeMap<u32, Kind>> {
    let last = rows.iter().filter_map(|row| row.episode.day).max()?;
    // Matching episodes and their weight for each shift.
    let mut shifts = HashMap::<i64, (usize, usize)>::new();
    let mut expected = 0;
    // The site can be a few weeks behind a show that is still airing.
    for (number, episode) in episodes
        .iter()
        .filter(|(_, e)| e.day.is_none_or(|day| day <= last + 1))
    {
        expected += 1;
        for row in rows {
            let title = !episode.title.is_empty() && episode.title == row.episode.title;
            // Late-night episodes can be listed under the previous or the next day.
            let date = episode
                .day
                .zip(row.episode.day)
                .is_some_and(|(a, b)| (a - b).abs() <= 1);
            if title || date {
                let shift = shifts
                    .entry(i64::from(row.number) - i64::from(*number))
                    .or_default();
                shift.0 += 1;
                // One wrong week moves every later date, so titles count for more.
                shift.1 += 2 * usize::from(title) + usize::from(date);
            }
        }
    }
    let (&shift, &(matches, weight)) = shifts.iter().max_by_key(|(_, found)| found.1)?;
    let tied = shifts.values().filter(|found| found.1 == weight).count() > 1;
    if matches < 3 || matches * 5 < expected * 3 || tied {
        return None;
    }
    Some(
        rows.iter()
            .filter_map(|row| {
                let number = u32::try_from(i64::from(row.number) - shift).ok()?;
                // The same show page can include later seasons. Only use rows on
                // the requested MAL page, even when the local numbering overflows.
                episodes.contains_key(&number).then_some((number, row.kind))
            })
            .collect(),
    )
}

const DAY: Duration = Duration::from_secs(86400);

fn names() -> Result<Arc<Vec<Name>>> {
    static NAMES: Cache<Option<(Instant, Arc<Vec<Name>>)>> = LazyLock::new(Default::default);
    let mut saved = NAMES.lock().map_err(err)?;
    if let Some((at, names)) = &*saved {
        if at.elapsed() < DAY {
            return Ok(names.clone());
        }
    }
    let names = Arc::new(index(&super::http::filler_page("")?));
    if names.is_empty() {
        return Err(t("mal.response"));
    }
    *saved = Some((Instant::now(), names.clone()));
    Ok(names)
}

fn rows(slug: &str) -> Result<Arc<Vec<Row>>> {
    // Long shows need one page of MyAnimeList per 100 episodes, but only one page from this site.
    static SHOWS: Cache<HashMap<String, (Instant, Arc<Vec<Row>>)>> =
        LazyLock::new(Default::default);
    let mut shows = SHOWS.lock().map_err(err)?;
    if let Some((at, rows)) = shows.get(slug) {
        if at.elapsed() < DAY {
            return Ok(rows.clone());
        }
    }
    let html = super::http::filler_page(&format!("/{slug}"))?;
    if !html.contains("animefillerlist") {
        return Err(t("mal.response"));
    }
    let rows = Arc::new(show(&html));
    if rows.is_empty() {
        return Err(t("mal.response"));
    }
    shows.insert(slug.to_string(), (Instant::now(), rows.clone()));
    Ok(rows)
}

/// `None` means that the site doesn't list these episodes.
pub(super) fn kinds(
    titles: &[String],
    episodes: &BTreeMap<u32, Episode>,
) -> Result<Option<BTreeMap<u32, Kind>>> {
    if episodes.len() < 3 {
        return Ok(None);
    }
    for slug in candidates(&names()?, titles) {
        if let Some(kinds) = align(&rows(&slug)?, episodes) {
            return Ok(Some(kinds));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weekly(first: u32, count: u32, start: i64) -> Vec<Row> {
        (0..count)
            .map(|n| Row {
                number: first + n,
                episode: Episode::new("", Some(start + 7 * i64::from(n))),
                kind: if n % 2 == 0 {
                    Kind::Canon
                } else {
                    Kind::Filler
                },
            })
            .collect()
    }
    fn aired(count: u32, start: i64) -> BTreeMap<u32, Episode> {
        (0..count)
            .map(|n| (n + 1, Episode::new("", Some(start + 7 * i64::from(n)))))
            .collect()
    }

    #[test]
    fn counts_days_across_months_and_leap_years() {
        assert_eq!(day(1970, 1, 1), 0);
        assert_eq!(day(2000, 3, 1) - day(2000, 2, 28), 2);
        assert_eq!(day(2023, 1, 1) - day(2022, 12, 31), 1);
        assert_eq!(day(2002, 10, 3), 11_963);
    }

    #[test]
    fn suggests_the_most_specific_show_first() {
        let names = index(
            r#"<li><a href="/shows/naruto">Naruto</a></li>
            <li><a href="/shows/naruto-shippuden">Naruto Shippuden</a></li>
            <li><a href="/shows/one-pace">One Pace (One Piece)</a></li>
            <li><a href="/shows/one-piece">One Piece</a></li>
            <li><a href="/shows/hxh">Hunter × Hunter </a></li>
            <li><a href="/shows/hxh-2011">Hunter × Hunter (2011)</a></li>
            <li><a href="/shows/jojo">JoJo&#039;s Bizarre Adventure</a></li>
            <li><a href="/shows/k">K (K Project)</a></li>"#,
        );
        let find = |titles: &[&str]| {
            candidates(
                &names,
                &titles.iter().map(|t| t.to_string()).collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            find(&["Naruto: Shippuuden", "Naruto Shippuden"]),
            ["naruto-shippuden", "naruto"]
        );
        assert_eq!(find(&["One Piece"]), ["one-piece", "one-pace"]);
        assert_eq!(find(&["Hunter x Hunter (2011)"]), ["hxh-2011", "hxh"]);
        assert_eq!(find(&["JoJo’s Bizarre Adventure (2012)"]), ["jojo"]);
        assert!(find(&["Kimi no Na wa.", "Boruto"]).is_empty());
    }

    #[test]
    fn reads_types_and_missing_dates() {
        let rows = show(
            r#"<tr class="manga_canon odd" id="eps-1"><td class="Number">1</td><td class="Title">A</td><td class="Date">2002-10-03</td> </tr>
<tr class="mixed_canon/filler even" id="eps-2"><td class="Number">2</td><td class="Title">B</td><td class="Date"></td> </tr>
<tr class="filler odd" id="eps-3"><td class="Number">3</td><td class="Title">C</td><td class="Date">2002-10-17</td> </tr>"#,
        );
        let kinds: Vec<_> = rows
            .iter()
            .map(|r| (r.number, r.episode.day, r.kind))
            .collect();
        assert_eq!(
            kinds,
            [
                (1, Some(11_963), Kind::Canon),
                (2, None, Kind::Mixed),
                (3, Some(11_977), Kind::Filler)
            ]
        );
    }

    #[test]
    fn air_dates_place_a_season_inside_the_full_list() {
        let mut rows = weekly(1, 12, 1000);
        rows.extend(weekly(13, 12, 5000));
        let mut first = aired(12, 1000);
        first.remove(&8);
        let tags = align(&rows, &first).unwrap();
        assert!(tags.keys().eq(first.keys()));
        assert!(!tags.contains_key(&13));
        // The second season starts at 13, and the anime page is a day ahead.
        let second = align(&rows, &aired(12, 5001)).unwrap();
        assert_eq!(second[&1], Kind::Canon);
        assert_eq!(second[&2], Kind::Filler);
        assert_eq!(second.len(), 12);
        // Episodes that the site hasn't listed yet don't rule out the rest.
        assert!(align(&rows, &aired(20, 5000)).is_some());
    }

    #[test]
    fn titles_win_when_a_wrong_week_moves_the_dates() {
        let mut rows = weekly(1, 12, 1000);
        let mut anime = aired(12, 1007);
        // On dates alone, each episode looks like the following one.
        assert_eq!(align(&rows, &anime).unwrap()[&1], Kind::Filler);
        for row in &mut rows {
            row.episode.title = format!("title {}", row.number);
            anime.get_mut(&row.number).unwrap().title = row.episode.title.clone();
        }
        assert_eq!(align(&rows, &anime).unwrap()[&1], Kind::Canon);
        assert_eq!(Episode::new("Episode 12", None).title, "");
        assert_eq!(
            Episode::new("Dende&#039;s Demise!", None).title,
            "dendes demise"
        );
    }

    #[test]
    fn unrelated_or_ambiguous_dates_are_rejected() {
        let rows = weekly(1, 12, 1000);
        assert!(align(&rows, &aired(12, 3000)).is_none());
        assert!(align(&rows, &aired(2, 1000)).is_none());
        // Only the last third overlaps.
        assert!(align(&rows, &aired(12, 1000 - 56)).is_none());
        // A season released in one day still has a single best position.
        let same_day = |count| {
            (1..=count)
                .map(|n| (n, Episode::new("", Some(1000))))
                .collect()
        };
        let mut batch = weekly(1, 12, 1000);
        batch
            .iter_mut()
            .for_each(|row| row.episode.day = Some(1000));
        assert_eq!(align(&batch, &same_day(12)).unwrap().len(), 12);
        assert!(align(&batch, &same_day(6)).is_none());
    }
}

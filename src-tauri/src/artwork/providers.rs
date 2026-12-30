use super::{http, Anime, Selection};
use crate::{catalog::Result, texts::t};
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
fn plain(s: &str) -> String {
    TAG.replace_all(s, " ")
        .replace("&amp;", "&")
        .replace("&#039;", "'")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(4000)
        .collect()
}
fn string(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn key(s: &str) -> String {
    s.replace('×', "x")
        .nfkd()
        .filter(|c| !is_combining_mark(*c) && c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

static SEASON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:\b(?:season|temporada|s)\s*(\d{1,2})|\b(\d{1,2})(?:st|nd|rd|th)\s+season|第\s*(\d{1,2})\s*期)\s*$").unwrap()
});
static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\((?:19|20)\d\d\)\s*$").unwrap());
/// AniList adds the year when two entries share a name: "False Memory (2026)".
fn dated(q: &str, alias: &str) -> bool {
    YEAR.find(alias)
        .is_some_and(|m| key(&alias[..m.start()]) == q)
}
fn score(s: &str, season: u32, a: &Anime) -> u8 {
    let q = key(s);
    if q.is_empty() {
        return 0;
    }
    let mut best = 0;
    let short_ok = q.chars().count() >= 5
        && !matches!(
            a.format.as_str(),
            "SPECIAL" | "MUSIC" | "TV_SHORT" | "OVA" | "ONA"
        );
    for (i, alias) in a.aliases.iter().enumerate() {
        let name = key(alias);
        let primary = i < 3;
        if name == q {
            best = best.max(if primary { 96 } else { 92 });
            continue;
        }
        if dated(&q, alias) {
            best = best.max(90);
            continue;
        }
        let suffix = SEASON.captures(alias);
        let number = suffix.as_ref().and_then(|c| {
            c.iter()
                .skip(1)
                .flatten()
                .next()?
                .as_str()
                .parse::<u32>()
                .ok()
        });
        let base = suffix
            .as_ref()
            .map(|c| &alias[..c.get(0).unwrap().start()])
            .unwrap_or(alias);
        let short = primary
            && short_ok
            && base
                .split_once([':', '：', '–'])
                .is_some_and(|(p, _)| key(p) == q);
        if number == Some(season) && (key(base) == q || short) {
            best = best.max(if primary { 100 } else { 99 });
        } else if season > 1 && name.strip_prefix(&q) == Some(&season.to_string()) {
            best = best.max(98);
        } else if number.is_none() && short && !name.contains("minianime") {
            best = best.max(79);
        }
    }
    best
}
pub(super) fn matches_season(season: u32, rank: u8) -> bool {
    season > 0 && rank >= if season == 1 { 75 } else { 98 }
}
pub(super) fn matches_cached(title: &str, season: u32, data: &Value) -> bool {
    let anime = Anime {
        aliases: list(&data["aliases"]).iter().map(string).collect(),
        format: string(&data["format"]),
        ..Default::default()
    };
    matches_season(season, score(title, season, &anime))
}
pub fn choose(query: &str, season: u32, rows: Vec<Anime>) -> Option<Anime> {
    let mut sorted: Vec<_> = rows
        .into_iter()
        .map(|a| (score(query, season, &a), a))
        .filter(|(v, _)| *v > 0)
        .collect();
    // A one-episode pilot can own the plain title while the series carries the year.
    let q = key(query);
    let series = |a: &Anime| a.format != "MOVIE" && a.episodes != Some(1);
    if sorted
        .iter()
        .any(|(_, a)| series(a) && a.aliases.iter().any(|n| dated(&q, n)))
    {
        sorted.retain(|(_, a)| a.format == "MOVIE" || a.episodes != Some(1));
    }
    sorted.sort_by_key(|(v, _)| std::cmp::Reverse(*v));
    let (rank, mut first) = sorted.first()?.clone();
    if sorted.get(1).is_some_and(|(v, _)| *v == rank) {
        return None;
    }
    if !matches_season(season, rank) {
        // A poster can be reused across seasons, but episode counts and MAL IDs are season-specific.
        first.episodes = None;
        first.mal_id = None;
    }
    Some(first)
}
const FIELDS:&str="id idMal title{romaji english native} synonyms format episodes startDate{year} genres description(asHtml:false) coverImage{extraLarge large color} bannerImage averageScore";
fn anilist(v: &Value) -> Option<Anime> {
    let id = v["id"].as_u64()?;
    let t = &v["title"];
    let mut aliases = vec![
        string(&t["romaji"]),
        string(&t["english"]),
        string(&t["native"]),
    ];
    aliases.extend(list(&v["synonyms"]).iter().map(string));
    let title = aliases.iter().find(|s| !s.is_empty())?.clone();
    let cover = &v["coverImage"];
    Some(Anime {
        selection: Selection {
            source: "anilist".into(),
            id,
        },
        mal_id: v["idMal"].as_u64().filter(|n| *n > 0),
        title,
        aliases,
        native: string(&t["native"]),
        format: string(&v["format"]),
        year: v["startDate"]["year"].as_u64(),
        episodes: v["episodes"].as_u64(),
        score: v["averageScore"].as_u64(),
        synopsis: plain(&string(&v["description"])),
        genres: list(&v["genres"]).iter().map(string).collect(),
        color: string(&cover["color"]),
        poster: string(if cover["extraLarge"].is_string() {
            &cover["extraLarge"]
        } else {
            &cover["large"]
        }),
        banner: string(&v["bannerImage"]),
        ..Default::default()
    })
}
pub fn search(query: &str) -> Result<Vec<Anime>> {
    let gql=format!("query($q:String){{Page(perPage:10){{media(type:ANIME,isAdult:false,search:$q){{{FIELDS}}}}}}}");
    let res = http::graphql(json!({"query":gql,"variables":{"q":query}}))?;
    Ok(list(&res["data"]["Page"]["media"])
        .iter()
        .filter_map(anilist)
        .collect())
}
pub fn selected(which: &Selection) -> Result<Anime> {
    if which.source == "anilist" {
        let gql = format!("query($id:Int){{Media(id:$id,type:ANIME,isAdult:false){{{FIELDS}}}}}");
        let res = http::graphql(json!({"query":gql,"variables":{"id":which.id}}))?;
        anilist(&res["data"]["Media"]).ok_or_else(|| t("artwork.noAnime"))
    } else if matches!(which.source.as_str(), "tv" | "movie") {
        let data = http::tmdb(&format!("{}/{}", which.source, which.id), &[])?;
        tmdb_entry(&data, &which.source).ok_or_else(|| t("artwork.noInfo"))
    } else {
        Err(t("artwork.unknownSource"))
    }
}
fn art(v: &Value, size: &str) -> String {
    v.as_str()
        .filter(|s| s.starts_with('/'))
        .map(|s| format!("https://image.tmdb.org/t/p/{size}{s}"))
        .unwrap_or_default()
}
fn tmdb_entry(v: &Value, kind: &str) -> Option<Anime> {
    let movie = kind == "movie";
    if (!movie && kind != "tv") || v["adult"] == true {
        return None;
    }
    let name = string(&v[if movie { "title" } else { "name" }]);
    let native = string(
        &v[if movie {
            "original_title"
        } else {
            "original_name"
        }],
    );
    let date = &v[if movie {
        "release_date"
    } else {
        "first_air_date"
    }];
    Some(Anime {
        selection: Selection {
            source: kind.into(),
            id: v["id"].as_u64()?,
        },
        aliases: vec![name.clone(), native.clone()],
        title: name,
        native,
        format: kind.to_uppercase(),
        year: date.as_str().and_then(|s| s.get(..4)?.parse().ok()),
        synopsis: plain(&string(&v["overview"])),
        genres: list(&v["genres"])
            .iter()
            .map(|g| string(&g["name"]))
            .collect(),
        poster: art(&v["poster_path"], "w500"),
        banner: art(&v["backdrop_path"], "w1280"),
        score: v["vote_average"]
            .as_f64()
            .map(|n| (n * 10.).round() as u64)
            .filter(|n| *n > 0),
        ..Default::default()
    })
}
pub fn tmdb_search(query: &str) -> Result<Vec<Anime>> {
    let res = http::tmdb(
        "search/multi",
        &[("query", query), ("include_adult", "false")],
    )?;
    Ok(list(&res["results"])
        .iter()
        .filter(|v| list(&v["genre_ids"]).iter().any(|n| n == 16))
        .filter_map(|v| tmdb_entry(v, v["media_type"].as_str()?))
        .take(8)
        .collect())
}
fn linked(a: &Anime, other: &Anime) -> bool {
    let movie = a.format == "MOVIE";
    if movie != (other.selection.source == "movie")
        || (movie
            && a.year
                .zip(other.year)
                .is_some_and(|(x, y)| x.abs_diff(y) > 1))
    {
        return false;
    }
    other
        .aliases
        .iter()
        .any(|n| !n.is_empty() && a.aliases.iter().any(|k| key(k) == key(n)))
}
pub fn enrich(a: &mut Anime, query: &str, season: u32) -> Result<()> {
    let which = if a.selection.source == "anilist" {
        let rows = tmdb_search(query)?;
        let mut exact = rows.iter().filter(|r| linked(a, r));
        let Some(other) = exact.next() else {
            return Ok(());
        };
        if exact.next().is_some() {
            return Ok(());
        }
        if !other.synopsis.is_empty() {
            a.synopsis.clone_from(&other.synopsis)
        }
        if a.banner.is_empty() {
            a.banner.clone_from(&other.banner)
        }
        if a.poster.is_empty() {
            a.poster.clone_from(&other.poster)
        }
        other.selection.clone()
    } else {
        a.selection.clone()
    };
    let path = format!("{}/{}", which.source, which.id);
    let language = http::language();
    let own = language.split('-').next().unwrap_or_default();
    if let Ok(images) = http::tmdb(
        &format!("{path}/images"),
        &[("include_image_language", &format!("{own},en,ja,null"))],
    ) {
        let logos = list(&images["logos"]);
        if let Some(img) = [own, "en", "ja", ""].into_iter().find_map(|lang| {
            logos.iter().find(|v| {
                string(&v["iso_639_1"]) == lang && string(&v["file_path"]).ends_with(".png")
            })
        }) {
            a.logo = art(&img["file_path"], "w500")
        }
        if let Some(img) = list(&images["backdrops"])
            .iter()
            .find(|img| img["iso_639_1"].is_null())
        {
            a.banner = art(&img["file_path"], "w1280")
        }
    }
    if which.source == "tv" && season > 0 {
        if let Ok(s) = http::tmdb(&format!("{path}/season/{season}"), &[]) {
            let eps = list(&s["episodes"]);
            if !eps.is_empty() && a.episodes.is_none_or(|n| n == eps.len() as u64) {
                if a.episodes.is_none()
                    && eps
                        .iter()
                        .enumerate()
                        .all(|(i, e)| e["episode_number"].as_u64() == Some(i as u64 + 1))
                {
                    a.episodes = Some(eps.len() as u64);
                }
                for e in eps {
                    if let Some(n) = e["episode_number"].as_u64() {
                        a.details.insert(
                            n.to_string(),
                            json!({"title":e["name"],"text":plain(&string(&e["overview"]))}),
                        );
                    }
                }
                if s["poster_path"].is_string() && (season > 1 || a.poster.is_empty()) {
                    a.poster = art(&s["poster_path"], "w500")
                }
            }
        }
    }
    a.tmdb = true;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(title: &str) -> Anime {
        Anime {
            title: title.into(),
            aliases: vec![title.into()],
            episodes: Some(12),
            ..Default::default()
        }
    }
    #[test]
    fn separate_mal_ids_for_each_season() {
        let row = || anilist(&json!({"id":12,"idMal":79,"title":{"romaji":"Serie"}})).unwrap();
        assert_eq!(choose("Serie", 1, vec![row()]).unwrap().mal_id, Some(79));
        assert_eq!(choose("Serie", 2, vec![row()]).unwrap().mal_id, None);
        let second =
            anilist(&json!({"id":13,"idMal":80,"title":{"romaji":"Serie 2nd Season"}})).unwrap();
        assert_eq!(
            choose("Serie", 2, vec![row(), second]).unwrap().mal_id,
            Some(80)
        );
        assert!(choose("Serie", 1, vec![row(), row()]).is_none());
    }
    #[test]
    fn a_pilot_does_not_replace_the_dated_series() {
        let row = |id: u64, title: &str, format: &str, episodes: u64| {
            anilist(&json!({"id":id,"idMal":id + 100,"title":{"romaji":title},"format":format,"episodes":episodes})).unwrap()
        };
        let pick = |rows| choose("False Memory", 1, rows).map(|a| a.selection.id);
        let pilot = || row(1, "False Memory", "ONA", 1);
        let series = || row(2, "False Memory (2026)", "ONA", 7);
        let found = choose("False Memory", 1, vec![pilot(), series()]).unwrap();
        assert_eq!((found.selection.id, found.mal_id), (2, Some(102)));
        assert!(matches_cached("False Memory", 1, &json!(found)));
        assert!(!matches_cached("False Memory", 2, &json!(found)));
        assert_eq!(pick(vec![pilot()]), Some(1));
        // Full series and films keep the exact title.
        assert_eq!(
            pick(vec![row(3, "False Memory", "TV", 26), series()]),
            Some(3)
        );
        assert_eq!(
            pick(vec![row(4, "False Memory", "MOVIE", 1), series()]),
            Some(4)
        );
        // Two dated series are ambiguous.
        assert_eq!(
            pick(vec![
                pilot(),
                series(),
                row(5, "False Memory (2030)", "TV", 12)
            ]),
            None
        );
    }
    #[test]
    fn unicode_and_seasons() {
        assert!(choose("Ｓｐｙ × Family", 1, vec![entry("SPY x FAMILY")]).is_some());
        assert!(choose("進撃の巨人", 1, vec![entry("進撃の巨人")]).is_some());
        assert!(choose("86", 1, vec![entry("186")]).is_none());
        assert!(choose("Monster", 1, vec![entry("Monster"), entry("Monster")]).is_none());
        assert_eq!(
            choose("Serie", 2, vec![entry("Serie"), entry("Serie 2nd Season")])
                .unwrap()
                .title,
            "Serie 2nd Season"
        );
        assert_eq!(
            choose("Serie", 3, vec![entry("Serie")]).unwrap().episodes,
            None
        );
        assert_eq!(plain("A<br><i>B</i> &amp; C"), "A B & C");
    }
    #[test]
    fn localized_season_titles() {
        let candidates = || {
            vec![
                entry("Boreal: Journey"),
                entry("Boreal: Journey Season 2"),
                entry("Boreal: Journey Season 3"),
            ]
        };
        assert_eq!(
            choose("Boreal", 1, candidates()).unwrap().title,
            "Boreal: Journey"
        );
        assert_eq!(
            choose("Boreal", 2, candidates()).unwrap().title,
            "Boreal: Journey Season 2"
        );
        assert_eq!(choose("Boreal", 4, candidates()).unwrap().episodes, None);
        assert!(choose("Boreal", 1, vec![entry("Borealis")]).is_none());
    }
    #[test]
    fn tmdb_movies_and_series() {
        let t=tmdb_entry(&json!({"name":"Ejemplo","original_name":"例","id":7,"poster_path":"/abc.jpg","first_air_date":"2025-04-08"}),"tv").unwrap();
        assert_eq!(t.year, Some(2025));
        assert_eq!(t.poster, "https://image.tmdb.org/t/p/w500/abc.jpg");
        assert!(linked(&entry("例"), &t));
        assert!(!linked(&entry("Otra"), &t));
        assert!(tmdb_entry(&json!({"id":99,"name":"Actor"}), "person").is_none())
    }
}

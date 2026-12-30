use regex::Regex;
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub const FORMATS: &[&str] = &[
    "mkv", "mp4", "webm", "avi", "mov", "m4v", "mpg", "mpeg", "m2ts", "ts", "flv", "ogv", "wmv",
];
pub fn video(p: &Path) -> bool {
    p.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| FORMATS.iter().any(|ext| ext.eq_ignore_ascii_case(s)))
}

static GROUPS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[[^\]]*\]|\((?:19|20)\d\d\)|(?i:\((?:[0-9]{3,4}p|bluray|web-dl|hevc).*?\))")
        .unwrap()
});
static SEASON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:s|season|temporada|temp|t)\s*0*(\d{1,2})$").unwrap());
static PAIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[\s_-])(?:(?:s|t|season|temporada)\s*(\d{1,2})[\s_-]*(?:e|ep|episodio|episode)\s*|(\d{1,2})x)(\d{1,4})(?:\D|$)").unwrap()
});
static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|\s+-\s*|\s+(?:ep(?:isodio|isode)?|e|cap(?:itulo|ítulo)?)\s*|\s+)0*(\d{1,4})(?:v\d+)?(?:$|\s+-|\s+(?i:1080p|720p|2160p))").unwrap()
});
static SEASON_EPISODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|\s+)(?:(?:s|t|season|temporada)\s*(\d{1,2})|(\d{1,2})(?:st|nd|rd|th)\s+season)\s*-\s*(\d{1,4})(?:v\d+)?\b").unwrap()
});
static DASH_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\s+-\s*(\d{1,4})(?:v\d+)?\b").unwrap());
static BRACKET_EPISODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\[(\d{1,3})(?:v\d+)?\]").unwrap());
static JAPANESE_EPISODE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:第\s*(\d{1,2})\s*期\s*)?第\s*(\d{1,4})\s*[話话回]").unwrap());
static SPECIAL: LazyLock<Regex> = LazyLock::new(|| {
    const KIND: &str = "(?:ovas?|oads?|sp|specials?|especial(?:es)?|ncop|nced|pv|tr[aá]ilers?|teasers?|opening|ending)";
    Regex::new(&format!(
        r"(?i)(?:^|[\s-]){KIND}\s*-?\s*0*(\d{{1,3}})(?:v\d+)?(?:$|\s)|(?:^|[\s-]){KIND}(?:\s+(?:720|1080|2160)p)?$"
    ))
    .unwrap()
});
static SPECIAL_DIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:ovas?|oads?|sp|specials?|especial(?:es)?|extras?|ncop|nced|pv|tr[aá]ilers?|teasers?|openings?|endings?)$").unwrap()
});
static GENERIC_DIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:animes?|series|v[ií]deos?|movies?|pel[ií]culas?|descargas|downloads|escritorio|desktop|documentos|documents|sin clasificar|nuevos?|te?mp|torrents?|media)?$").unwrap()
});
fn cleaned(s: &str) -> String {
    GROUPS
        .replace_all(s, " ")
        .replace(['.', '_'], " ")
        .trim_matches(|c: char| c.is_whitespace() || c == '-')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn filename(p: &Path) -> &str {
    p.file_name().and_then(|s| s.to_str()).unwrap_or_default()
}
/// The release group in the filename scopes shared subtitle offsets within a series.
pub fn edition(p: &Path) -> String {
    let name = filename(p);
    name.strip_prefix('[')
        .and_then(|s| s.split_once(']'))
        .map(|(group, _)| group.trim().to_string())
        .unwrap_or_default()
}

pub fn season_dir(p: &Path) -> bool {
    let name = cleaned(filename(p));
    SEASON.is_match(&name) || SPECIAL_DIR.is_match(&name)
}
fn same_dir(a: &Path, b: &Path) -> bool {
    let name = |p: &Path| {
        p.components()
            .collect::<PathBuf>()
            .to_string_lossy()
            .to_lowercase()
    };
    name(a) == name(b)
}
#[derive(Debug, PartialEq)]
pub struct Guess {
    pub title: String,
    pub season: i64,
    pub episode: i64,
    pub unsure: bool,
}
static PART: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:part[e]?|cour)\s*\d+$").unwrap());
// Inspect punctuation before cleaned() turns 12.5 into two integers. Require
// an episode position so audio layouts like "5.1" don't split normal releases.
static COMPOUND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)
        (?: ^ | [\s_]+-\s* | (?:^|[\s._-])
            (?: (?:s|t|season|temporada)\s*[0-9]{1,2}[\s._-]* )?
            (?: ep?|episodio|episode|cap(?:ítulo|itulo)?|[0-9]{1,2}x )\s* )
        ([0-9]{1,4})
        (?: \.[0-9]{1,2} | (?: [-–~+](?:(?:s[0-9]{1,2})?e)? | e )([0-9]{1,4}) )
        (?:v\d+)?(?:$|[\s._\[\]-])",
    )
    .unwrap()
});
// With no episode marker, accept half episodes and short ranges at the end
// of the release name, but not years or channel layouts like 5.1 and 7.1.
static BARE_COMPOUND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[\s_]([0-9]{1,3})(?:\.5|[-–~+]([0-9]{1,3}))(?:v\d+)?(?:\s*\[[^]]*\])*\s*$")
        .unwrap()
});
static SHORT_EXTRA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|\s+)(op|ed)\s*-?\s*(\d{1,3})?(?:v\d+)?(?:\s+(?:720|1080|2160)p)?$")
        .unwrap()
});
static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((?:19|20)\d\d\)").unwrap());
static EXTRA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[\s-])(ncop|nced|ovas?|oads?|pv|tr[aá]ilers?|teasers?|openings?|endings?)\s*-?\s*(?:\d+(?:v\d+)?)?(?:$|\s+(?:720|1080|2160)p$)").unwrap()
});

pub fn kind(p: &Path, season: i64) -> &'static str {
    if season != 0 {
        return "";
    }
    for name in [
        p.file_stem().and_then(|s| s.to_str()).unwrap_or(""),
        p.parent().map(filename).unwrap_or(""),
    ] {
        let clean = cleaned(name);
        if let Some(m) = SHORT_EXTRA.captures(&clean) {
            return if m[1].eq_ignore_ascii_case("op") {
                "OP"
            } else {
                "ED"
            };
        }
        if let Some(m) = EXTRA.captures(&clean) {
            return match m[1].to_ascii_lowercase().trim_end_matches('s') {
                "ncop" => "NCOP",
                "nced" => "NCED",
                "ova" => "OVA",
                "oad" => "OAD",
                "pv" => "PV",
                "trailer" | "tráiler" => "Trailer",
                "teaser" => "Teaser",
                "opening" => "OP",
                "ending" => "ED",
                _ => "",
            };
        }
    }
    ""
}
pub fn upgrade_title(p: &Path, title: String, season: i64, episode: i64) -> String {
    if !PART.is_match(&title) && !p.to_string_lossy().contains('(') {
        return title;
    }
    let old = parse(p, false);
    if !old.unsure && old.title == title && old.season == season && old.episode == episode {
        let new = infer(p);
        if !new.unsure && new.season == season && new.episode == episode {
            return new.title;
        }
    }
    title
}
pub fn infer(p: &Path) -> Guess {
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if compound(stem) {
        return Guess {
            title: stem.to_owned(),
            season: 1,
            episode: 1,
            unsure: true,
        };
    }
    parse_with_extras(p, true, true)
}
fn compound(stem: &str) -> bool {
    COMPOUND
        .captures_iter(stem)
        .chain(BARE_COMPOUND.captures(stem))
        .any(|m| {
            let from = m[1].parse::<u32>().unwrap();
            m.get(2)
                .is_none_or(|to| to.as_str().parse::<u32>().unwrap() > from)
        })
}
// Only adjust rows that still have the exact old automatic identification.
pub(super) fn revised(p: &Path, title: &str, season: i64, episode: i64) -> Option<Guess> {
    let stem = p.file_stem()?.to_str()?;
    if !compound(stem) && !SHORT_EXTRA.is_match(&cleaned(stem)) {
        return None;
    }
    let old = parse(p, true);
    if old.unsure || (old.title.as_str(), old.season, old.episode) != (title, season, episode) {
        return None;
    }
    let next = infer(p);
    (next != old).then_some(next)
}
fn parse(p: &Path, distinguish: bool) -> Guess {
    parse_with_extras(p, distinguish, false)
}
fn parse_with_extras(p: &Path, distinguish: bool, short_extras: bool) -> Guess {
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Vídeo");
    let s = cleaned(&BRACKET_EPISODE.replace_all(stem, " - $1 "));
    let mut parent = p.parent().unwrap_or(Path::new(""));
    let mut season = 1;
    let folder = cleaned(filename(parent));
    if let Some(m) = SEASON.captures(&folder) {
        season = m[1].parse().unwrap_or(1);
        parent = parent.parent().unwrap_or(parent);
    } else if SPECIAL_DIR.is_match(&folder) {
        season = 0;
        parent = parent.parent().unwrap_or(parent);
    }
    let mut title = s.clone();
    let mut episode = 1;
    if let Some(m) = JAPANESE_EPISODE.captures(&s) {
        if let Some(n) = m.get(1) {
            season = n.as_str().parse().unwrap_or(season);
        }
        episode = m[2].parse().unwrap_or(1);
        title = cleaned(&s[..m.get(0).unwrap().start()]);
    } else if let Some(m) = PAIR.captures(&s).or_else(|| SEASON_EPISODE.captures(&s)) {
        season = m
            .get(1)
            .or_else(|| m.get(2))
            .unwrap()
            .as_str()
            .parse()
            .unwrap_or(1);
        episode = m[3].parse().unwrap_or(1);
        title = cleaned(&s[..m.get(0).unwrap().start()]);
    } else if let Some(m) = short_extras.then(|| SHORT_EXTRA.captures(&s)).flatten() {
        season = 0;
        episode = m.get(2).and_then(|n| n.as_str().parse().ok()).unwrap_or(1);
        title = cleaned(&s[..m.get(0).unwrap().start()]);
    } else if let Some(m) = SPECIAL.captures(&s) {
        season = 0;
        episode = m.get(1).and_then(|n| n.as_str().parse().ok()).unwrap_or(1);
        title = cleaned(&s[..m.get(0).unwrap().start()]);
    } else if let Some(m) = DASH_NUMBER.captures(&s).or_else(|| NUMBER.captures(&s)) {
        let n = m[1].parse().unwrap_or(1);
        if !(1900..=2099).contains(&n) {
            episode = n;
            title = cleaned(&s[..m.get(0).unwrap().start()]);
            if ["ep", "e", "episodio", "episode", "cap", "capítulo"]
                .contains(&title.to_lowercase().as_str())
            {
                title.clear();
            }
        }
    }
    let mut unsure = false;
    if title.is_empty() {
        title = cleaned(filename(parent));
        if distinguish && PART.is_match(&title) {
            if let Some(root) = parent.parent() {
                let series = cleaned(filename(root));
                let profile =
                    std::env::var_os("USERPROFILE").is_some_and(|p| same_dir(root, p.as_ref()));
                if !GENERIC_DIR.is_match(&series) && !profile {
                    title = format!("{series} {title}");
                }
            }
        }
        // The profile folder is usually the user's own name.
        let profile = std::env::var_os("USERPROFILE").is_some_and(|p| same_dir(parent, p.as_ref()));
        unsure = profile || GENERIC_DIR.is_match(&title);
    }
    if distinguish && !unsure {
        // A standalone movie keeps its short name. Episodic releases retain the
        // year in their series name so remakes do not inherit each other's history.
        let source = if title == s {
            ""
        } else if s.starts_with(&title) {
            stem
        } else {
            filename(parent)
        };
        if let Some(year) = YEAR.find(source) {
            if cleaned(&source[..year.start()]) == title {
                title.push(' ');
                title.push_str(year.as_str());
            }
        }
    }
    if unsure || title.is_empty() {
        title = stem.to_string();
    }
    Guess {
        title,
        season,
        episode,
        unsure,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compound_numbers_are_not_editions() {
        for file in [
            "Serie - 12.5 [Recap].mkv",
            "Serie 12.5 [Recap].mkv",
            "Serie 01-02.mkv",
            "Serie S01E12-E13.mkv",
            "Serie T1E12.5.mkv",
            "Serie.1x12-13.mkv",
            "Serie S01E12-S01E13.mkv",
            "Serie - 12–13.mkv",
            "Serie - 01-02.mkv",
            "Serie/12.5.mkv",
            "Serie S01E01E02.mkv",
        ] {
            assert!(infer(Path::new(file)).unsure, "{file}");
        }
        for file in [
            "Serie - 12v2 [5.1].mkv",
            "Serie S01E12 AAC 5.1.mkv",
            "Serie 2023-2024.mkv",
            "Serie - 12 - 2024.mkv",
            "86 - 100.mkv",
            "Serie.S01E12.1080p.mkv",
        ] {
            assert!(!infer(Path::new(file)).unsure, "{file}");
        }
    }
    #[test]
    fn names() {
        for (s, t, a, b) in [
            ("[Subs] Frieren S02E07 [1080p].mkv", "Frieren", 2, 7),
            ("Frieren - 03v2 [1080p].mkv", "Frieren", 1, 3),
            ("Jujutsu Kaisen/Temporada 2/04.mp4", "Jujutsu Kaisen", 2, 4),
            ("Anime.1x05.720p.mkv", "Anime", 1, 5),
            ("Frieren T2 E7.mkv", "Frieren", 2, 7),
            (
                "[SubsPlease] Sousou no Frieren 2nd Season - 07 (1080p) [AF763BB9].mkv",
                "Sousou no Frieren",
                2,
                7,
            ),
            ("Frieren S2 - 03.mkv", "Frieren", 2, 3),
            (
                "Bocchi the Rock! [04] [1080p].mkv",
                "Bocchi the Rock!",
                1,
                4,
            ),
            ("86 - 03.mkv", "86", 1, 3),
            ("Frieren/Especiales/02.mkv", "Frieren", 0, 2),
            ("Frieren - OVA.mkv", "Frieren", 0, 1),
            ("Frieren OVA - 02 [1080p].mkv", "Frieren", 0, 2),
            ("Frieren/Extras/NCOP.mkv", "Frieren", 0, 1),
            ("Frieren - PV02.mkv", "Frieren", 0, 2),
            ("Frieren/Trailers/03.mkv", "Frieren", 0, 3),
            ("Frieren - Opening 2.mkv", "Frieren", 0, 2),
            ("Frieren - SP3.mkv", "Frieren", 0, 3),
            ("SPY×FAMILY - 04.mkv", "SPY×FAMILY", 1, 4),
            ("Special A - 05.mkv", "Special A", 1, 5),
            ("Serie (2008) - 01.mkv", "Serie (2008)", 1, 1),
            ("Otra/Part 2/01.mkv", "Otra Part 2", 1, 1),
            ("Serie (2024)/S01/01.mkv", "Serie (2024)", 1, 1),
            ("Suzume (2022).mkv", "Suzume", 1, 1),
            ("夜空の旅 第2期 第03話 「星」.mkv", "夜空の旅", 2, 3),
            ("夜空の旅/Season 2/第07話.mp4", "夜空の旅", 2, 7),
        ] {
            let g = infer(Path::new(s));
            assert_eq!((g.title.as_str(), g.season, g.episode), (t, a, b), "{s}");
            assert!(!g.unsure, "{s}");
        }
        let g = infer(Path::new("D:/Vídeos/Anime/Sin clasificar/T02E09.mkv"));
        assert_eq!(
            (g.title.as_str(), g.season, g.episode, g.unsure),
            ("T02E09", 2, 9, true)
        );
        assert!(infer(Path::new("C:/Descargas/07.mkv")).unsure);
        assert!(same_dir(
            Path::new("C:/Users/Ana/"),
            Path::new(r"c:\users\ana")
        ));
        if let Some(home) = std::env::var_os("USERPROFILE") {
            let g = infer(&Path::new(&home).join("07.mkv"));
            assert_eq!((g.title.as_str(), g.unsure), ("07", true));
        }
        assert_eq!(edition(Path::new("D:/[Grupo] Serie - 01.mkv")), "Grupo");
        assert_eq!(edition(Path::new("D:/Serie [1080p].mkv")), "");
    }
}

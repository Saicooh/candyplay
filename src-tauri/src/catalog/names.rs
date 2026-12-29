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
    const KIND: &str = "(?:ovas?|oads?|sp|specials?|especial(?:es)?|ncop|nced)";
    Regex::new(&format!(
        r"(?i)(?:^|[\s-]){KIND}\s*-?\s*0*(\d{{1,3}})(?:v\d+)?(?:$|\s)|[\s-]{KIND}$"
    ))
    .unwrap()
});
static SPECIAL_DIR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:ovas?|oads?|sp|specials?|especial(?:es)?|extras?)$").unwrap()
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
pub fn infer(p: &Path) -> Guess {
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
        // The profile folder is usually the user's own name.
        let profile = std::env::var_os("USERPROFILE").is_some_and(|p| same_dir(parent, p.as_ref()));
        unsure = profile || GENERIC_DIR.is_match(&title);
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
            ("Frieren - SP3.mkv", "Frieren", 0, 3),
            ("SPY×FAMILY - 04.mkv", "SPY×FAMILY", 1, 4),
            ("Special A - 05.mkv", "Special A", 1, 5),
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

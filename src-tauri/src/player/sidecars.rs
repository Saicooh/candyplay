//! Match a complete episode stem plus an optional language or track qualifier.
//! Never guess from a bare number, a common prefix or a nearby episode.
use super::system::SUBTITLES;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
        .split(|c: char| c.is_whitespace() || "._-[]()".contains(c))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
fn matches(video: &str, sub: &str) -> bool {
    if video.is_empty() {
        return false;
    }
    if video == sub {
        return true;
    }
    let Some(suffix) = sub.strip_prefix(video).and_then(|s| s.strip_prefix(' ')) else {
        return false;
    };
    // Numeric qualifiers are never episodes here unless explicitly part of es-419.
    if suffix.starts_with("419") {
        return false;
    }
    suffix.split_whitespace().all(|word| {
        matches!(
            word,
            "es" | "spa"
                | "lat"
                | "latam"
                | "la"
                | "mx"
                | "419"
                | "español"
                | "castellano"
                | "spanish"
                | "latin"
                | "latino"
                | "en"
                | "eng"
                | "english"
                | "us"
                | "uk"
                | "ja"
                | "jp"
                | "jpn"
                | "japanese"
                | "pt"
                | "por"
                | "br"
                | "fre"
                | "fr"
                | "fra"
                | "de"
                | "deu"
                | "ger"
                | "it"
                | "ita"
                | "ru"
                | "rus"
                | "ko"
                | "kor"
                | "zh"
                | "chi"
                | "zho"
                | "ar"
                | "ara"
                | "forced"
                | "forzados"
                | "full"
                | "signs"
                | "songs"
                | "carteles"
                | "sdh"
                | "cc"
                | "default"
                | "dialogue"
        )
    })
}
fn find(video: &Path) -> Vec<PathBuf> {
    let Some(dir) = video.parent() else {
        return vec![];
    };
    let name = stem(video);
    let mut paths = vec![];
    for folder in ["", "Sub", "Subs", "Subtitles", "Subtítulos", "Subtitulos"] {
        let path = dir.join(folder);
        if !folder.is_empty()
            && !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir() && !m.is_symlink())
        {
            continue;
        }
        for entry in fs::read_dir(path).into_iter().flatten().flatten() {
            let p = entry.path();
            let ext = p
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            if SUBTITLES.contains(&ext.as_str())
                && matches(&name, &stem(&p))
                && entry.file_type().is_ok_and(|f| f.is_file())
            {
                paths.push(p)
            }
        }
    }
    paths.sort();
    paths
}
pub fn add(cmd: &mut Command, video: &Path, manual: Option<&str>) {
    cmd.arg("--sub-auto=no");
    let mut remaining = 14000usize;
    let manual = manual.map(Path::new).filter(|p| p.is_file());
    for path in manual.into_iter().chain(
        find(video)
            .iter()
            .map(PathBuf::as_path)
            .filter(|p| Some(*p) != manual),
    ) {
        let arg = format!("--sub-files-append={}", path.display());
        let len = arg.encode_utf16().count() + 3;
        if len <= remaining {
            cmd.arg(arg);
            remaining -= len;
        }
    }
}
#[test]
fn episode_boundary() {
    assert!(matches("anime 01", "anime 01 es 419 full"));
    for wrong in [
        "anime 010",
        "anime 01 5",
        "anime 01 02",
        "anime 02",
        "anime 01 ova",
    ] {
        assert!(!matches("anime 01", wrong))
    }
    assert_eq!(stem(Path::new("Anime - 02.mkv")), "anime 02");
}

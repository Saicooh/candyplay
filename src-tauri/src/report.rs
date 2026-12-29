//! Recent errors and the facts for an issue report, without names from the library.
use crate::{
    catalog::{self, err, names::FORMATS, rows, Result},
    copies, player,
    texts::{self, t},
    tracking, Library,
};
use regex::{Captures, Regex};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, OnceLock, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{State, WebviewWindow};

const ERRORS: usize = 60;
const LENGTH: usize = 1500;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    at: i64,
    /// Repetitions share one entry, so a frequent error does not push out the rest.
    times: u32,
    version: String,
    text: String,
}

static DIR: OnceLock<PathBuf> = OnceLock::new();
static WRITING: Mutex<()> = Mutex::new(());
thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// Starts recording errors, including the ones that end a task.
pub fn start(dir: &Path) {
    if DIR.set(dir.into()).is_err() {
        return;
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info.location().map_or(String::new(), |at| {
            let parts: Vec<_> = at.file().split(['/', '\\']).collect();
            let end = parts[parts.len().saturating_sub(3)..].join("/");
            format!("{end}:{}", at.line())
        });
        let payload = info.payload();
        let text = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or_default();
        // The library could be the reason for the panic, so do not read its names here.
        write(
            dir_errors(),
            &format!("panic {place}: {}", clean(text, &[])),
        );
        before(info);
    }));
}
fn dir_errors() -> Option<PathBuf> {
    DIR.get().map(|dir| dir.join("errors.json"))
}

/// Records an error without the names and paths it mentions.
pub fn note(text: &str) {
    let Some(dir) = DIR.get() else { return };
    // Many videos have no usable frame, and a full page of them would hide the real errors.
    if text == t("images.noThumbnail") {
        return;
    }
    let text = texts::template(text).unwrap_or_else(|| {
        // Opening a missing library would create it.
        let file = dir.join("library.sqlite");
        let db = file
            .is_file()
            .then(|| catalog::connect(&file).ok())
            .flatten();
        let names = db.and_then(|db| names(&db).ok());
        clean(text, &names.unwrap_or_default())
    });
    write(dir_errors(), &text);
}
fn read(file: &Path) -> Vec<Entry> {
    let bytes = fs::read(file).unwrap_or_default();
    serde_json::from_slice(&bytes).unwrap_or_default()
}
fn write(file: Option<PathBuf>, text: &str) {
    let Some(file) = file else { return };
    // A panic while this same thread saves another error would wait for itself.
    if BUSY.replace(true) {
        return;
    }
    let guard = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    save(&file, text);
    drop(guard);
    BUSY.set(false);
}
fn save(file: &Path, text: &str) {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    let version = env!("CARGO_PKG_VERSION");
    let mut list = read(file);
    let known = list
        .iter()
        .position(|e| e.text == text && e.version == version);
    let times = known.map_or(0, |i| list.remove(i).times);
    list.push(Entry {
        at,
        times: times.saturating_add(1),
        version: version.into(),
        text: text.into(),
    });
    let extra = list.len().saturating_sub(ERRORS);
    let part = file.with_extension("part");
    let saved = serde_json::to_vec(&list[extra..])
        .map_err(err)
        .and_then(|bytes| fs::write(&part, bytes).map_err(err));
    if saved.is_ok() {
        let _ = fs::rename(part, file);
    }
}

/// Titles, folders and file names that must never appear in a report.
fn names(db: &Connection) -> Result<Vec<String>> {
    let mut names = rows(
        db,
        "SELECT title FROM media UNION SELECT title FROM series
         UNION SELECT name FROM aliases UNION SELECT title FROM aliases",
        [],
        |r| r.get::<_, String>(0),
    )?;
    let paths = "SELECT path FROM media UNION SELECT path FROM folders";
    for path in rows(db, paths, [], |r| r.get::<_, String>(0))? {
        let path = Path::new(&path);
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned());
        let parts = path.iter().map(|s| s.to_string_lossy().into_owned());
        names.extend(parts.chain(stem));
    }
    // Drive letters and words this short do not identify anything.
    names.retain(|n| n.chars().count() > 2);
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    names.dedup();
    Ok(names)
}

/// Sites Candyplay contacts for everyone. Any other address could belong to the user.
const SITES: &[&str] = &[
    "anilist.co",
    "myanimelist.net",
    "themoviedb.org",
    "github.com",
    "githubusercontent.com",
];
static ADDRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\b([a-z][a-z0-9+.-]*)://([^\s"'<>)\]]*)"#).unwrap());
static PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:\b[a-z]:[\\/]|\\\\|//)[^\n"]*?(\(os error \d+\)|["\n]|$)"#).unwrap()
});
static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""[^"\n]*"|“[^”\n]*”|«[^»\n]*»"#).unwrap());
static FILE: LazyLock<Regex> = LazyLock::new(|| {
    let kinds = FORMATS.join("|") + "|srt|ass|ssa|vtt|sub|sup|jpe?g|png|webp";
    Regex::new(&format!(r"(?i)[^\n\\/:]*\.(?:{kinds})\b")).unwrap()
});
static MAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+").unwrap());
static SECRET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\w.+=-]{24,}").unwrap());

fn address(found: &Captures) -> String {
    let rest = &found[2];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = rest[..end].rsplit('@').next().unwrap_or_default();
    // The position in Candyplay's own code is what makes an error useful.
    if host == "tauri.localhost" {
        let path = rest[end..].split(['?', '#']).next().unwrap_or_default();
        return format!("{host}{path}");
    }
    let known = |site: &str| host == site || host.ends_with(&format!(".{site}"));
    if SITES.iter().any(|site| known(site)) {
        format!("{host}/…")
    } else {
        "‹dirección›".into()
    }
}
fn hide(text: &str, name: &str, with: &str) -> String {
    let edge = |c: Option<char>| {
        if c.is_some_and(char::is_alphanumeric) {
            r"\b"
        } else {
            ""
        }
    };
    let (start, end) = (edge(name.chars().next()), edge(name.chars().last()));
    match Regex::new(&format!("(?i){start}{}{end}", regex::escape(name))) {
        Ok(name) => name.replace_all(text, with).into(),
        Err(_) => text.into(),
    }
}
/// Removes paths, file names, addresses, sign-in data and the given names from a system error.
fn clean(text: &str, names: &[String]) -> String {
    let text: String = text.chars().take(LENGTH).collect();
    let text = ADDRESS.replace_all(&text, address);
    let text = PATH.replace_all(&text, |found: &Captures| {
        let end = &found[1];
        format!("‹ruta›{}{end}", if end.starts_with('(') { " " } else { "" })
    });
    let text = QUOTED.replace_all(&text, "\"…\"");
    let text = FILE.replace_all(&text, " ‹archivo›");
    let text = MAIL.replace_all(&text, "‹correo›");
    let mut text = SECRET
        .replace_all(&text, |found: &Captures| {
            let secret = found[0].bytes().any(|b| b.is_ascii_digit());
            if secret { "‹código›" } else { &found[0] }.to_string()
        })
        .into_owned();
    for variable in ["USERNAME", "COMPUTERNAME"] {
        if let Some(name) = std::env::var(variable).ok().filter(|n| n.len() > 2) {
            text = hide(&text, &name, "‹equipo›");
        }
    }
    let lower = text.to_lowercase();
    for name in names {
        if lower.contains(&name.to_lowercase()) {
            text = hide(&text, name, "‹título›");
        }
    }
    text.trim().into()
}

#[derive(Serialize, Default)]
struct Counts {
    episodes: i64,
    series: i64,
    unsure: i64,
    missing: i64,
    folders: i64,
    /// Folders on another computer.
    remote: usize,
    offline: i64,
}
fn counts(db: &Connection) -> Result<Counts> {
    let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).map_err(err);
    let paths = rows(db, "SELECT path FROM folders", [], |r| {
        r.get::<_, String>(0)
    })?;
    Ok(Counts {
        episodes: count("SELECT COUNT(*) FROM media")?,
        series: count("SELECT COUNT(DISTINCT title COLLATE NOCASE) FROM media WHERE NOT unsure")?,
        unsure: count("SELECT COUNT(*) FROM media WHERE unsure")?,
        missing: count("SELECT COUNT(*) FROM media WHERE missing")?,
        folders: paths.len() as i64,
        remote: paths
            .iter()
            .filter(|p| player::remote(Path::new(p)))
            .count(),
        offline: count("SELECT COUNT(*) FROM folders WHERE NOT online")?,
    })
}

#[derive(Serialize)]
pub struct Report {
    system: String,
    webview: String,
    cards: String,
    mpv: bool,
    size: u64,
    /// Missing when the library cannot be read.
    library: Option<Counts>,
    copies: Vec<i64>,
    lists: Vec<&'static str>,
    errors: Vec<Entry>,
}

#[tauri::command]
pub async fn report(state: State<'_, Library>) -> Result<Report> {
    let (file, copies) = (state.file.clone(), state.copies());
    tauri::async_runtime::spawn_blocking(move || {
        // The report matters most when the library does not open.
        let db = Some(&file)
            .filter(|f| f.is_file())
            .and_then(|f| catalog::connect(f).ok());
        let names = db
            .as_ref()
            .and_then(|db| names(db).ok())
            .unwrap_or_default();
        let mut errors = dir_errors().map_or(vec![], |file| read(&file));
        errors.reverse();
        for entry in &mut errors {
            // The library may have gained titles since the error was recorded.
            entry.text = clean(&entry.text, &names);
        }
        Report {
            system: windows(),
            webview: tauri::webview_version().unwrap_or_default(),
            cards: player::cards(),
            mpv: player::executable().is_ok(),
            size: fs::metadata(&file).map_or(0, |m| m.len()),
            library: db.as_ref().and_then(|db| counts(db).ok()),
            copies: copies::list(&copies).iter().map(|c| c.created).collect(),
            lists: tracking::connected(),
            errors,
        }
    })
    .await
    .map_err(err)
}
#[tauri::command]
pub async fn save_report(window: WebviewWindow, text: String) -> Result<bool> {
    let path = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_parent(&window)
            .set_title(t("picker.saveReport"))
            .set_file_name(t("files.reportName"))
            .add_filter(t("files.text"), &["txt"])
            .save_file()
    });
    let Some(path) = path.await.map_err(err)? else {
        return Ok(false);
    };
    fs::write(path, text.replace('\n', "\r\n")).map_err(|_| t("report.saveFailed"))?;
    Ok(true)
}
#[tauri::command]
pub async fn note_error(text: String) {
    let _ = tauri::async_runtime::spawn_blocking(move || note(&text)).await;
}

/// Windows 11 still calls itself Windows 10 in the registry.
fn windows() -> String {
    let read = |value| player::machine(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", value);
    let build = read("CurrentBuild").unwrap_or_default();
    let name = if build.parse().unwrap_or(0) >= 22000 {
        "11"
    } else {
        "10"
    };
    let release = read("DisplayVersion").unwrap_or_default();
    format!("Windows {name} {release} ({build})").replace("  ", " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{memory, upsert};

    fn library() -> Vec<String> {
        let db = memory();
        for path in [
            "D:/Anime de José/Sousou no Frieren/[Grupo] Sousou no Frieren - 03.mkv",
            "//nas-casa/Series/Oshi no Ko/Temporada 2/04.mkv",
        ] {
            upsert(&db, Path::new(path), None).unwrap();
        }
        names(&db).unwrap()
    }

    #[test]
    fn errors_lose_names_paths_and_sign_in_data() {
        let names = library();
        for (text, expected) in [
            (
                r"unable to open database file: C:\Users\Ana\AppData\Local\library.sqlite",
                "unable to open database file: ‹ruta›",
            ),
            (
                r"D:\Anime de José\ep 3.mkv: Acceso denegado. (os error 5)",
                "‹ruta› (os error 5)",
            ),
            (r"\\nas-casa\Series\04.mkv no existe", "‹ruta›"),
            (
                "error sending request for url (https://api.themoviedb.org/3/search/tv?query=Frieren&key=1)",
                "error sending request for url (api.themoviedb.org/…)",
            ),
            (
                "error for http://ana:clave@192.168.1.4:8080/video",
                "error for ‹dirección›",
            ),
            (
                r#"invalid type: string "Sousou no Frieren", expected i64 at line 1 column 7"#,
                r#"invalid type: string "…", expected i64 at line 1 column 7"#,
            ),
            (
                "TypeError: m is null\n    at x (http://tauri.localhost/assets/index-Bq1x.js:12:345)",
                "TypeError: m is null\n    at x (tauri.localhost/assets/index-Bq1x.js:12:345)",
            ),
            ("falló sousou no frieren", "falló ‹título›"),
            ("falló Oshi no Ko, temporada 2", "falló ‹título›, ‹título›"),
            ("no se leyó Otra serie 07.mkv", "‹archivo›"),
            (
                "Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOjF9.abc para ana@example.com",
                "Bearer ‹código› para ‹correo›",
            ),
            ("database is locked", "database is locked"),
        ] {
            assert_eq!(clean(text, &names), expected);
        }
        for text in [
            "‹ruta› (os error 5)",
            "api.themoviedb.org/…",
            "falló ‹título›",
        ] {
            assert_eq!(clean(text, &names), text);
        }
    }

    #[test]
    fn the_list_of_errors_stays_short() {
        let file = std::env::temp_dir().join(format!("{}.json", uuid::Uuid::new_v4()));
        for n in 0..ERRORS + 5 {
            write(Some(file.clone()), &format!("error {n}"));
            write(Some(file.clone()), &format!("error {n}"));
        }
        let list = read(&file);
        assert_eq!((list.len(), list[0].text.as_str()), (ERRORS, "error 5"));
        assert!(list.iter().all(|e| e.times == 2));
        write(Some(file.clone()), "error 5");
        let list = read(&file);
        assert_eq!((list.len(), list[ERRORS - 1].times), (ERRORS, 3));
        fs::write(&file, "[{").unwrap();
        write(Some(file.clone()), "después");
        assert_eq!(read(&file).len(), 1);
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn a_panic_is_recorded_without_its_paths() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        start(&dir);
        let task = std::thread::spawn(|| panic!("no se abrió D:\\Anime privado\\a.mkv"));
        assert!(task.join().is_err());
        let list = read(&dir.join("errors.json"));
        let found = list.iter().find(|e| e.text.starts_with("panic ")).unwrap();
        assert!(found.text.contains("report.rs:"), "{found:?}");
        assert!(found.text.ends_with("no se abrió ‹ruta›"), "{found:?}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn counts_do_not_need_names() {
        let db = memory();
        for path in ["D:/A/Serie - 01.mkv", "D:/A/Serie - 02.mkv"] {
            upsert(&db, Path::new(path), None).unwrap();
        }
        db.execute_batch(r"INSERT INTO folders(path) VALUES('\\nas\Series')")
            .unwrap();
        let found = counts(&db).unwrap();
        assert_eq!((found.episodes, found.series), (2, 1));
        assert_eq!((found.folders, found.remote), (1, 1));
    }
}

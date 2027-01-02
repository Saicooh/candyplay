use crate::{
    backup,
    catalog::{
        self, err, import, path_of, snapshot, Change, Info, Preview, Result, Snapshot, FORMATS,
    },
    copies, covers, player, report, run,
    shelves::{self, Collection, Order},
    sound,
    texts::{self, t},
    with_db, Library,
};
use rusqlite::{params, Connection};
use std::{path::PathBuf, sync::atomic::Ordering};
use tauri::{ipc::Invoke, Emitter, State, WebviewWindow, Wry};

pub fn handler() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        texts::speak,
        scenes,
        edit_scene,
        collections,
        save_collections,
        watch_order,
        save_watch_order,
        watch_days,
        save_year,
        trouble,
        recover,
        startup,
        open_resource,
        report::report,
        report::save_report,
        report::note_error,
        crate::tracking::tracking_status,
        crate::tracking::activity::tracking_activity,
        crate::tracking::activity::tracking_merge,
        crate::tracking::activity::tracking_undo,
        crate::tracking::collection::tracking_page,
        crate::tracking::tracking_connect,
        crate::tracking::tracking_disconnect,
        crate::tracking::tracking_sync,
        crate::tracking::tracking_cancel,
        crate::artwork::artwork_index,
        crate::artwork::token::set_tmdb_token,
        crate::artwork::token::reveal_tmdb_token,
        crate::artwork::resolve_art,
        crate::artwork::search_art,
        crate::artwork::discovery::discover,
        crate::artwork::episodes::episode_tags,
        crate::notifications::notify_episode,
        player::update_autoplay,
        crate::artwork::parts::apply_parts,
        crate::artwork::discovery::trailer,
        crate::frames::episode_frame,
        library,
        choose,
        browse,
        preview,
        add_folder,
        refresh,
        crate::catalog::watch::watch_folder,
        relocate,
        forget,
        change,
        identify_files,
        import_progress,
        undo_import,
        crate::tracking::watched_through,
        locate,
        inspect,
        subtitle,
        set_tracks,
        set_cover,
        reveal,
        defects,
        forget_defect,
        export,
        copies,
        read_backup,
        restore,
        sound::saved_marks,
        sound::find_marks,
        sound::stop_listening,
        sound::same_moment,
        screen,
        lossless,
        measure,
        check_discord,
        crate::room::room_defaults,
        crate::room::room_create,
        crate::room::room_join,
        crate::room::room_send,
        crate::room::room_leave,
        crate::room::room_view,
        crate::room::room_photos,
        crate::room::room_discord,
        crate::room::room_invite,
        play
    ]
}

#[tauri::command]
fn open_resource(app: tauri::AppHandle, target: &str) -> Result<()> {
    use tauri::Manager;
    match target {
        "steam" => crate::tracking::browse("https://store.steampowered.com/app/993090/"),
        "project" => crate::tracking::browse("https://github.com/Saicooh/candyplay"),
        "changelog" => {
            crate::tracking::browse("https://github.com/Saicooh/candyplay/blob/main/CHANGELOG.md")
        }
        "latest" => crate::tracking::browse("https://github.com/Saicooh/candyplay/releases/latest"),
        "issues" => crate::tracking::browse("https://github.com/Saicooh/candyplay/issues/new"),
        "release" => crate::tracking::browse(concat!(
            "https://github.com/Saicooh/candyplay/releases/tag/v",
            env!("CARGO_PKG_VERSION")
        )),
        "licenses" => {
            let path = app
                .path()
                .resource_dir()
                .map_err(err)?
                .join("licencias.txt");
            crate::tracking::browse(&path.to_string_lossy())
        }
        _ => Err(t("tracking.browser")),
    }
}

/// Checks a closed library again, so reloading the window works as a new attempt.
#[tauri::command]
fn trouble(state: State<'_, Library>) -> Option<copies::Trouble> {
    let mut trouble = state.trouble.lock().ok()?;
    if trouble.is_some() {
        *trouble = copies::open(&state.file, &state.copies()).err();
    }
    trouble.clone()
}
#[tauri::command]
fn recover(state: State<'_, Library>, name: Option<String>) -> Result<()> {
    let trouble = state.trouble.lock().map_err(err)?;
    let kind = trouble.as_ref().map(|t| t.kind);
    if !matches!(kind, Some(copies::Kind::Damaged | copies::Kind::Missing)) {
        return Err(t("library.closed"));
    }
    copies::recover(&state.file, &state.copies(), name.as_deref()).inspect_err(|e| report::note(e))
}
#[tauri::command]
async fn copies(state: State<'_, Library>) -> Result<Vec<copies::Copy>> {
    let dir = state.copies();
    run(move || Ok(copies::list(&dir))).await
}

#[tauri::command]
async fn startup(state: State<'_, Library>) -> Result<Snapshot> {
    with_db(&state, |db| {
        // The updater can relaunch with the original arguments. Skip files already opened.
        // An invitation opens nothing else, and anyone can write its address.
        let updated = std::env::args_os().any(|a| a == "--updated" || a == crate::room::FLAG);
        let paths = std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .filter(|p| !updated && p.is_absolute() && (p.is_dir() || catalog::video(p)))
            .collect();
        import(db, paths, false)
    })
    .await
}
#[tauri::command]
async fn library(since: Option<i64>, state: State<'_, Library>) -> Result<Snapshot> {
    with_db(&state, move |db| catalog::snapshot_since(db, since)).await
}

fn videos(window: &WebviewWindow, title: String) -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_parent(window)
        .set_title(title)
        .add_filter(t("files.videos"), FORMATS)
}
fn pick_folder(window: &WebviewWindow, title: String) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_parent(window)
        .set_title(title)
        .pick_folder()
}
#[tauri::command]
async fn choose(
    since: Option<i64>,
    window: WebviewWindow,
    state: State<'_, Library>,
) -> Result<Option<Snapshot>> {
    with_db(&state, move |db| {
        videos(&window, t("picker.openVideos"))
            .pick_files()
            .map(|p| catalog::import_since(db, p, false, since))
            .transpose()
    })
    .await
}

#[tauri::command]
async fn browse(window: WebviewWindow) -> Result<Option<PathBuf>> {
    tauri::async_runtime::spawn_blocking(move || pick_folder(&window, t("picker.addFolder")))
        .await
        .map_err(err)
}
#[tauri::command]
async fn preview(path: PathBuf, deep: bool) -> Result<Preview> {
    run(move || catalog::preview(&path, deep)).await
}
#[tauri::command]
async fn add_folder(
    since: Option<i64>,
    state: State<'_, Library>,
    path: PathBuf,
    deep: bool,
) -> Result<Snapshot> {
    with_db(&state, move |db| {
        if !path.is_absolute() {
            return Err(t("folder.fullPath"));
        }
        let mut warnings = vec![];
        catalog::scan(db, &path, Some(deep), &mut warnings)?;
        let mut res = catalog::snapshot_since(db, since)?;
        res.warnings = warnings;
        Ok(res)
    })
    .await
}
#[tauri::command]
async fn refresh(since: Option<i64>, state: State<'_, Library>, id: i64) -> Result<Snapshot> {
    with_db(&state, move |db| {
        let path: String = db
            .query_row("SELECT path FROM folders WHERE id=?", [id], |r| r.get(0))
            .map_err(err)?;
        catalog::import_since(db, vec![path.into()], true, since)
    })
    .await
}
#[tauri::command]
async fn relocate(
    window: WebviewWindow,
    state: State<'_, Library>,
    id: i64,
) -> Result<Option<Snapshot>> {
    with_db(&state, move |db| {
        pick_folder(&window, t("picker.moveFolder"))
            .map(|path| catalog::relocate(db, id, &path))
            .transpose()
    })
    .await
}
#[tauri::command]
async fn forget(since: Option<i64>, state: State<'_, Library>, id: i64) -> Result<Snapshot> {
    with_db(&state, move |db| {
        catalog::forget(db, id)?;
        catalog::snapshot_since(db, since)
    })
    .await
}

#[tauri::command]
async fn change(
    since: Option<i64>,
    state: State<'_, Library>,
    id: i64,
    change: Change,
) -> Result<Snapshot> {
    with_db(&state, move |db| {
        catalog::change(db, id, change)?;
        catalog::snapshot_since(db, since)
    })
    .await
}

static IMPORTS: std::sync::Mutex<Vec<(u64, catalog::Imported)>> = std::sync::Mutex::new(Vec::new());

#[tauri::command]
async fn undo_import(state: State<'_, Library>, key: u64) -> Result<()> {
    with_db(&state, move |db| {
        let mut history = IMPORTS.lock().map_err(err)?;
        let index = history
            .iter()
            .position(|(k, _)| *k == key)
            .ok_or_else(|| t("tracking.changed"))?;
        catalog::undo_import(db, &history[index].1)?;
        history.remove(index);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn import_progress(
    state: State<'_, Library>,
    title: String,
    season: u32,
    anilist: u64,
    episodes: Vec<(i64, u32)>,
) -> Result<u64> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    with_db(&state, move |db| {
        let mut history = IMPORTS.lock().map_err(err)?;
        let receipt = catalog::import_progress(db, &title, season, anilist, &episodes)?;
        let key = NEXT.fetch_add(1, Ordering::Relaxed);
        history.insert(0, (key, receipt));
        history.truncate(20);
        Ok(key)
    })
    .await
}

#[tauri::command]
async fn identify_files(
    since: Option<i64>,
    state: State<'_, Library>,
    title: String,
    files: Vec<catalog::Placed>,
) -> Result<Snapshot> {
    with_db(&state, move |db| {
        catalog::identify_all(db, &title, &files)?;
        catalog::snapshot_since(db, since)
    })
    .await
}
#[tauri::command]
async fn locate(
    since: Option<i64>,
    window: WebviewWindow,
    state: State<'_, Library>,
    id: i64,
) -> Result<Option<Snapshot>> {
    with_db(&state, move |db| {
        let Some(path) = videos(&window, t("picker.locate")).pick_file() else {
            return Ok(None);
        };
        catalog::locate(db, id, &path)?;
        catalog::snapshot_since(db, since).map(Some)
    })
    .await
}

#[tauri::command]
async fn inspect(state: State<'_, Library>, id: i64) -> Result<Info> {
    let base = state.dir();
    with_db(&state, move |db| {
        let known = catalog::info(db, id)?;
        if known.known() {
            return Ok(known);
        }
        player::inspect(db, &base, id)?;
        catalog::info(db, id)
    })
    .await
}
#[tauri::command]
async fn subtitle(
    since: Option<i64>,
    window: WebviewWindow,
    state: State<'_, Library>,
    id: i64,
) -> Result<Option<Snapshot>> {
    let base = state.dir();
    with_db(&state, move |db| {
        let Some(sub) = player::subtitle_dialog(&path_of(db, id)?)
            .set_parent(&window)
            .pick_file()
        else {
            return Ok(None);
        };
        let previous: Option<String> = db
            .query_row("SELECT sub FROM media WHERE id=?", [id], |r| r.get(0))
            .map_err(err)?;
        let store = |db: &Connection, sub: Option<&str>| {
            db.execute("UPDATE media SET sub=?1 WHERE id=?2", params![sub, id])
                .map_err(err)
        };
        store(db, sub.to_str())?;
        if let Err(e) = player::inspect(db, &base, id) {
            store(db, previous.as_deref())?;
            return Err(e);
        }
        catalog::snapshot_since(db, since).map(Some)
    })
    .await
}
#[tauri::command]
async fn set_tracks(
    since: Option<i64>,
    state: State<'_, Library>,
    id: i64,
    choice: serde_json::Value,
    series: bool,
) -> Result<Snapshot> {
    with_db(&state, move |db| {
        let title: String = db
            .query_row("SELECT title FROM media WHERE id=?", [id], |r| r.get(0))
            .map_err(err)?;
        player::remember(db, id, &title, &choice, series)?;
        catalog::snapshot_since(db, since)
    })
    .await
}

#[tauri::command]
async fn set_cover(
    since: Option<i64>,
    window: WebviewWindow,
    state: State<'_, Library>,
    id: i64,
    clear: bool,
) -> Result<Option<Snapshot>> {
    let folder = state.covers();
    with_db(&state, move |db| {
        let image = if clear {
            None
        } else {
            let picked = rfd::FileDialog::new()
                .set_parent(&window)
                .set_title(t("picker.cover"))
                .add_filter(t("files.images"), covers::IMAGES)
                .pick_file();
            if picked.is_none() {
                return Ok(None);
            }
            picked
        };
        covers::choose(db, &folder, id, image.as_deref())?;
        catalog::snapshot_since(db, since).map(Some)
    })
    .await
}

#[tauri::command]
async fn reveal(state: State<'_, Library>, id: i64, folder: bool) -> Result<()> {
    with_db(&state, move |db| {
        let query = if folder {
            "SELECT path,0 FROM folders WHERE id=?"
        } else {
            "SELECT path,missing FROM media WHERE id=?"
        };
        let (path, missing): (String, bool) = db
            .query_row(query, [id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(err)?;
        // Restored backups add missing files, and their paths can point to someone else's server.
        if missing || !PathBuf::from(&path).exists() {
            return Err(t("folder.gone"));
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let select = if folder { "" } else { "/select," };
            std::process::Command::new("explorer.exe")
                .raw_arg(format!("{select}\"{path}\""))
                .spawn()
                .map_err(err)?;
        }
        Ok(())
    })
    .await
}

#[tauri::command]
async fn defects(state: State<'_, Library>, id: i64) -> Result<Vec<player::Defect>> {
    with_db(&state, move |db| player::defects(db, id)).await
}
#[tauri::command]
async fn scenes(state: State<'_, Library>, before: Option<i64>) -> Result<Vec<serde_json::Value>> {
    use base64::{prelude::BASE64_STANDARD, Engine};
    with_db(&state, move |db| {
        catalog::rows(db,
        "SELECT id, media, at, note, thumbnail FROM scenes WHERE id<? ORDER BY id DESC LIMIT 40",
        [before.unwrap_or(i64::MAX)],|r|{
          let thumbnail:Vec<u8>=r.get(4)?;
          Ok(serde_json::json!({"id":r.get::<_,i64>(0)?,"media":r.get::<_,i64>(1)?,
            "at":r.get::<_,f64>(2)?,"note":r.get::<_,String>(3)?,
            "image":format!("data:image/jpeg;base64,{}",BASE64_STANDARD.encode(thumbnail))}))
        })
    })
    .await
}

#[tauri::command]
async fn edit_scene(state: State<'_, Library>, id: i64, note: Option<String>) -> Result<()> {
    with_db(&state, move |db| {
        if let Some(note) = note {
            db.execute(
                "UPDATE scenes SET note=substr(?,1,500) WHERE id=?",
                params![note, id],
            )
        } else {
            db.execute("DELETE FROM scenes WHERE id=?", [id])
        }
        .map_err(err)?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn collections(state: State<'_, Library>) -> Result<Vec<Collection<String>>> {
    with_db(&state, |db| shelves::collections(db)).await
}

#[tauri::command]
async fn save_collections(state: State<'_, Library>, list: Vec<Collection<String>>) -> Result<()> {
    with_db(&state, move |db| shelves::save_collections(db, &list)).await
}

#[tauri::command]
async fn watch_order(state: State<'_, Library>, origin: String) -> Result<Option<Order<String>>> {
    with_db(&state, move |db| shelves::order(db, &origin)).await
}

#[tauri::command]
async fn save_watch_order(
    state: State<'_, Library>,
    origin: String,
    order: Order<String>,
) -> Result<()> {
    with_db(&state, move |db| shelves::save_order(db, &origin, &order)).await
}

#[tauri::command]
async fn watch_days(state: State<'_, Library>) -> Result<Vec<(String, i64, f64)>> {
    with_db(&state, |db| {
        catalog::rows(
            db,
            "SELECT day,media,seconds FROM watch_days ORDER BY day",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
    })
    .await
}

#[tauri::command]
async fn save_year(window: WebviewWindow, year: u16, png: String) -> Result<bool> {
    use base64::{prelude::BASE64_STANDARD, Engine};
    run(move || {
        let bytes = BASE64_STANDARD.decode(png).map_err(err)?;
        if bytes.len() > 8_000_000 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("PNG".into());
        }
        let file = rfd::FileDialog::new()
            .set_parent(&window)
            .add_filter("PNG", &["png"])
            .set_file_name(format!("Candyplay {year}.png"))
            .save_file();
        if let Some(path) = file {
            if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("png"))
            {
                return Err("PNG".into());
            }
            std::fs::write(path, bytes).map_err(err)?;
            return Ok(true);
        }
        Ok(false)
    })
    .await
}

#[tauri::command]
async fn forget_defect(state: State<'_, Library>, id: i64) -> Result<()> {
    with_db(&state, move |db| {
        db.execute("DELETE FROM defects WHERE id=?", [id])
            .map(|_| ())
            .map_err(err)
    })
    .await
}

const COPY: &[&str] = &["json"];

#[tauri::command]
async fn export(window: WebviewWindow, state: State<'_, Library>) -> Result<Option<usize>> {
    with_db(&state, move |db| {
        let Some(path) = rfd::FileDialog::new()
            .set_parent(&window)
            .set_title(t("picker.saveBackup"))
            .set_file_name(t("files.backupName"))
            .add_filter(t("files.backup"), COPY)
            .save_file()
        else {
            return Ok(None);
        };
        backup::save(db, &path).map(Some)
    })
    .await
}

#[tauri::command]
async fn read_backup(
    window: WebviewWindow,
    state: State<'_, Library>,
    copy: Option<String>,
) -> Result<Option<backup::Comparison>> {
    let dir = state.copies();
    with_db(&state, move |db| {
        if let Some(name) = copy {
            return backup::compare(db, &copies::find(&dir, &name)?).map(Some);
        }
        rfd::FileDialog::new()
            .set_parent(&window)
            .set_title(t("picker.restore"))
            .add_filter(t("files.backup"), COPY)
            .pick_file()
            .map(|path| backup::compare(db, &path))
            .transpose()
    })
    .await
}
#[tauri::command]
async fn restore(state: State<'_, Library>, path: PathBuf, keep: backup::Keep) -> Result<Snapshot> {
    with_db(&state, move |db| {
        backup::restore(db, &path, keep)?;
        snapshot(db)
    })
    .await
}

#[tauri::command]
fn screen(window: WebviewWindow) -> Result<player::Screen> {
    player::Screen::of(&window)
}

#[tauri::command]
async fn lossless() -> Result<player::Lossless> {
    tauri::async_runtime::spawn_blocking(player::Lossless::look)
        .await
        .map_err(err)
}

#[tauri::command]
async fn measure(
    window: WebviewWindow,
    state: State<'_, Library>,
    lossless: bool,
) -> Result<Vec<player::Cost>> {
    let (base, stop) = (state.dir(), state.stop.clone());
    stop.store(false, Ordering::Relaxed);
    let height = player::Screen::of(&window)?.source();
    tauri::async_runtime::spawn_blocking(move || {
        let engine = player::Engine::pick(lossless)?;
        player::measure(&base, &engine, height, &stop, &|done, total| {
            let _ = window.emit("measuring", (done, total));
        })
    })
    .await
    .map_err(err)?
}

#[tauri::command]
async fn check_discord() -> Result<bool> {
    #[cfg(windows)]
    return player::check_discord().await;
    #[cfg(not(windows))]
    Err(t("player.needsWindows"))
}

#[tauri::command]
async fn play(
    state: State<'_, Library>,
    window: WebviewWindow,
    id: i64,
    options: player::Options,
) -> Result<player::Outcome> {
    if state.playing.swap(true, Ordering::AcqRel) {
        return Err(t("player.alreadyOpen"));
    }
    let result = with_db(&state, move |db| player::run(db, window, id, options)).await;
    state.playing.store(false, Ordering::Release);
    result
}

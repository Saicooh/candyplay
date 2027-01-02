#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod artwork;
mod backup;
mod catalog;
mod child;
mod commands;
mod copies;
mod covers;
mod frames;
mod notifications;
mod player;
mod report;
mod room;
mod shelves;
mod sound;
mod texts;
mod tracking;
mod vault;
use catalog::{connect, err, import, Result};
use rusqlite::Connection;
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{DragDropEvent, Emitter, Manager, WebviewWindow, WindowEvent};

pub struct Library {
    pub file: PathBuf,
    pub playing: Arc<AtomicBool>,
    pub stop: Arc<AtomicBool>,
    /// Why the library is closed. Nothing may touch the file until this is solved.
    pub trouble: Mutex<Option<copies::Trouble>>,
}
impl Library {
    pub fn dir(&self) -> PathBuf {
        self.file.parent().map(PathBuf::from).unwrap_or_default()
    }
    pub fn covers(&self) -> PathBuf {
        self.dir().join("covers")
    }
    pub fn copies(&self) -> PathBuf {
        self.dir().join("backups")
    }
    pub fn closed(&self) -> bool {
        self.trouble.lock().is_ok_and(|t| t.is_some())
    }
}

/// Runs slow work outside the main thread and records its error for the report.
pub async fn run<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || work().inspect_err(|e| report::note(e)))
        .await
        .map_err(err)?
}

pub async fn with_db<T: Send + 'static>(
    library: &Library,
    work: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
) -> Result<T> {
    if library.closed() {
        return Err(texts::t("library.closed"));
    }
    let file = library.file.clone();
    run(move || work(&mut connect(&file)?)).await
}

/// Candyplay can stay open for days, so startup alone would not be enough for daily copies.
fn keep_copies(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        // Let the first screen load before reading the whole library.
        std::thread::sleep(Duration::from_secs(20));
        loop {
            let library = app.state::<Library>();
            if !library.closed() {
                if let Err(error) = copies::daily(&library.file, &library.copies()) {
                    report::note(&error);
                }
            }
            std::thread::sleep(Duration::from_secs(3600));
        }
    });
}

fn fit(window: &WebviewWindow) {
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };
    let area = monitor
        .work_area()
        .size
        .to_logical::<f64>(monitor.scale_factor());
    if area.width < 1440. || area.height < 865. {
        let _ = window.set_size(tauri::LogicalSize::new(
            (area.width * 0.96).min(1440.),
            (area.height * 0.96).min(865.),
        ));
        let _ = window.center();
    }
}

fn dropped(window: &tauri::Window, paths: Vec<PathBuf>) {
    let w = window.clone();
    if w.state::<Library>().playing.load(Ordering::Acquire) {
        return;
    }
    let _ = w.emit("scanning", ());
    tauri::async_runtime::spawn(async move {
        let result = with_db(&w.state::<Library>(), move |db| import(db, paths, false)).await;
        match result {
            Ok(s) => w.emit("imported", &s),
            Err(s) => w.emit("failed", s),
        }
        .ok();
    });
}

/// The window only shows Candyplay's own pages.
fn own_page(url: &tauri::Url) -> bool {
    let host = url.host_str().unwrap_or_default();
    url.scheme() == "tauri"
        || (url.scheme() == "http"
            && (host == "tauri.localhost"
                || (tauri::is_dev() && host == "127.0.0.1" && url.port() == Some(1420))))
}

fn main() {
    // Explorer starts Candyplay in the folder of the opened video. Windows looks for programs and
    // libraries in the current folder, and that one can be a download.
    if let Some(dir) = std::env::current_exe()
        .ok()
        .as_deref()
        .and_then(|p| p.parent())
    {
        let _ = std::env::set_current_dir(dir);
    }
    if room::hand_over() {
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri::plugin::Builder::<tauri::Wry, ()>::new("navigation")
                .on_navigation(|_, url| own_page(url))
                .build(),
        )
        .register_asynchronous_uri_scheme_protocol("cover", covers::serve)
        .setup(|app| {
            // Without this, pasting an invitation asks for permission to see the clipboard.
            let config = &app.config().app.windows[0];
            let window = tauri::WebviewWindowBuilder::from_config(app, config)?
                .enable_clipboard_access()
                .build()?;
            fit(&window);
            let dir = match std::env::var_os("CANDYPLAY_DATA_DIR") {
                Some(d) => PathBuf::from(d),
                None => app.path().app_local_data_dir()?,
            };
            fs::create_dir_all(&dir)?;
            report::start(&dir);
            player::sweep(&dir);
            let library = Library {
                file: dir.join("library.sqlite"),
                playing: Arc::new(AtomicBool::new(false)),
                stop: Arc::new(AtomicBool::new(false)),
                trouble: Mutex::new(None),
            };
            // The window explains the problem, because its texts are not available here yet.
            let trouble = copies::open(&library.file, &library.copies()).err();
            if let Some(trouble) = &trouble {
                report::note(&trouble.to_string());
            }
            *library.trouble.lock().unwrap() = trouble;
            app.manage(library);
            app.manage(room::Rooms::default());
            room::listen(app.handle());
            keep_copies(app.handle().clone());
            catalog::watch::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                dropped(window, paths.clone());
            }
            WindowEvent::Destroyed => room::goodbye(window.app_handle()),
            _ => {}
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("No se ha podido iniciar Candyplay");
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod artwork;
mod backup;
mod catalog;
mod child;
mod commands;
mod covers;
mod frames;
mod player;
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
        Arc,
    },
};
use tauri::{DragDropEvent, Emitter, Manager, WebviewWindow, WindowEvent};

pub struct Library {
    pub file: PathBuf,
    pub playing: Arc<AtomicBool>,
    pub stop: Arc<AtomicBool>,
}
impl Library {
    pub fn dir(&self) -> PathBuf {
        self.file.parent().map(PathBuf::from).unwrap_or_default()
    }
    pub fn covers(&self) -> PathBuf {
        self.dir().join("covers")
    }
}

pub async fn with_db<T: Send + 'static>(
    library: &Library,
    work: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
) -> Result<T> {
    let file = library.file.clone();
    tauri::async_runtime::spawn_blocking(move || work(&mut connect(&file)?))
        .await
        .map_err(err)?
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
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri::plugin::Builder::<tauri::Wry, ()>::new("navigation")
                .on_navigation(|_, url| own_page(url))
                .build(),
        )
        .register_asynchronous_uri_scheme_protocol("cover", covers::serve)
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                fit(&window);
            }
            let dir = match std::env::var_os("CANDYPLAY_DATA_DIR") {
                Some(d) => PathBuf::from(d),
                None => app.path().app_local_data_dir()?,
            };
            fs::create_dir_all(&dir)?;
            player::sweep(&dir);
            let file = dir.join("library.sqlite");
            // A lock or a full disk also fails here, so leave the file as it is.
            if let Err(error) = connect(&file).and_then(|db| catalog::init(&db)) {
                rfd::MessageDialog::new()
                    .set_level(rfd::MessageLevel::Error)
                    .set_title("Candyplay")
                    .set_description(format!("{error}\n\n{}", file.display()))
                    .show();
                std::process::exit(1);
            }
            app.manage(Library {
                file,
                playing: Arc::new(AtomicBool::new(false)),
                stop: Arc::new(AtomicBool::new(false)),
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
                dropped(window, paths.clone());
            }
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("No se ha podido iniciar Candyplay");
}

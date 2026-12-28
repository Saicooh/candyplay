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

/// Dónde está la biblioteca y si hay un vídeo abierto.
pub struct Library {
    pub file: PathBuf,
    pub playing: Arc<AtomicBool>,
    /// Pide que se deje de escuchar episodios.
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
/// Trabaja con la base de datos sin bloquear la ventana.
pub async fn with_db<T: Send + 'static>(
    library: &Library,
    work: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
) -> Result<T> {
    let file = library.file.clone();
    tauri::async_runtime::spawn_blocking(move || work(&mut connect(&file)?))
        .await
        .map_err(err)?
}
/// Ajusta la ventana a pantallas pequeñas.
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
/// Los archivos que se sueltan en la biblioteca se añaden a ella.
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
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
            let file = dir.join("library.sqlite");
            catalog::init(&connect(&file)?)?;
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

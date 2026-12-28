//! mpv dibuja en el área cliente de Candyplay. Solo la vista web cede su sitio.
use super::session::Session;
use crate::{
    catalog::{err, Result},
    child::spawn,
    texts::t,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Deserialize;
use std::{
    path::Path,
    process::{Child, Command},
};
use tauri::{LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Minimize,
    Maximize,
    Drag,
}
#[derive(Deserialize)]
struct View {
    fullscreen: bool,
    floating: bool,
    aspect: f64,
    action: Option<Action>,
}

/// Posición normal de la biblioteca antes de reducirla al tamaño flotante.
struct Bounds {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    maximized: bool,
    on_top: bool,
}

pub struct Player<'a> {
    window: &'a WebviewWindow,
    parent: isize,
    pub child: Child,
    floating: Option<Bounds>,
}

fn embed(cmd: &mut Command, parent: isize) {
    // mpv recibe el HWND como entero sin signo de 32 bits. De él hereda el tamaño.
    cmd.arg(format!("--wid={}", parent as u32));
}

impl<'a> Player<'a> {
    pub fn start(
        window: &'a WebviewWindow,
        mut cmd: Command,
        video: &Path,
        fullscreen: bool,
    ) -> Result<Self> {
        let RawWindowHandle::Win32(handle) = window.window_handle().map_err(err)?.as_raw() else {
            return Err(t("player.needsWindows"));
        };
        let parent = handle.hwnd.get();
        embed(&mut cmd, parent);
        let child = spawn(cmd.arg("--").arg(video))?;
        let player = Self {
            window,
            parent,
            child,
            floating: None,
        };
        // Webview::hide solo retira WebView2. El HWND principal permanece visible y activo.
        window.as_ref().hide().map_err(err)?;
        window.set_fullscreen(fullscreen).map_err(err)?;
        Ok(player)
    }

    pub fn update(&mut self, session: &Session) -> Result<()> {
        #[cfg(windows)]
        enable_video_input(self.window, self.parent, self.child.id())?;
        if let Some(view) = session.take::<View>("window.json") {
            let window = self.window;
            if view.floating {
                if self.floating.is_none() {
                    self.shrink(view.aspect)?;
                }
            } else {
                self.restore();
                window.set_fullscreen(view.fullscreen).map_err(err)?;
            }
            match view.action {
                Some(Action::Minimize) => window.minimize().map_err(err)?,
                Some(Action::Maximize) => {
                    if window.is_maximized().map_err(err)? {
                        window.unmaximize().map_err(err)?;
                    } else {
                        window.maximize().map_err(err)?;
                    }
                }
                Some(Action::Drag) => {
                    let _ = window.start_dragging();
                }
                None => {}
            }
        }
        if let Some(title) = session.take::<String>("title.json") {
            let _ = self.window.set_title(&title);
        }
        Ok(())
    }

    fn shrink(&mut self, aspect: f64) -> Result<()> {
        let w = self.window;
        let monitor = w
            .current_monitor()
            .map_err(err)?
            .ok_or_else(|| t("player.noScreen"))?;
        let area = monitor.work_area();
        let scale = monitor.scale_factor();
        let margin = (24. * scale).round() as i32;
        let aspect = aspect.clamp(0.5, 3.);
        let width = (420. * scale)
            .min(area.size.width as f64 * 0.8)
            .min(area.size.height as f64 * 0.8 * aspect);
        let size = PhysicalSize::new(width.round() as u32, (width / aspect).round() as u32);
        let position = PhysicalPosition::new(
            area.position.x + area.size.width as i32 - size.width as i32 - margin,
            area.position.y + area.size.height as i32 - size.height as i32 - margin,
        );
        w.set_fullscreen(false).map_err(err)?;
        let maximized = w.is_maximized().map_err(err)?;
        if maximized {
            w.unmaximize().map_err(err)?;
        }
        self.floating = Some(Bounds {
            position: w.outer_position().map_err(err)?,
            size: w.inner_size().map_err(err)?,
            on_top: w.is_always_on_top().map_err(err)?,
            maximized,
        });
        w.set_min_size(None::<LogicalSize<f64>>).map_err(err)?;
        w.set_size(size).map_err(err)?;
        w.set_position(position).map_err(err)?;
        w.set_always_on_top(true).map_err(err)
    }

    fn restore(&mut self) {
        let Some(saved) = self.floating.take() else {
            return;
        };
        let w = self.window;
        let _ = w.set_always_on_top(saved.on_top);
        let _ = w.set_position(saved.position);
        let _ = w.set_size(saved.size);
        let minimum = w
            .config()
            .app
            .windows
            .iter()
            .find(|cfg| cfg.label == w.label())
            .and_then(|cfg| Some(LogicalSize::new(cfg.min_width?, cfg.min_height?)));
        let _ = w.set_min_size(minimum);
        if saved.maximized {
            let _ = w.maximize();
        }
    }
}

impl Drop for Player<'_> {
    fn drop(&mut self) {
        // También se llega aquí si falla la base de datos o el intercambio con Lua.
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        self.restore();
        let _ = self.window.set_title(
            self.window
                .config()
                .product_name
                .as_deref()
                .unwrap_or("Candyplay"),
        );
        let _ = self.window.as_ref().show();
        let _ = self.window.as_ref().set_focus();
    }
}

#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO,
};

#[cfg(windows)]
fn video_child(parent: isize, pid: u32) -> Option<isize> {
    use std::ptr::null_mut;
    let mut child = null_mut();
    // WebView2 y mpv son hermanos. Solo interesa la salida del proceso recién iniciado.
    loop {
        child = unsafe { FindWindowExW(parent as _, child, std::ptr::null(), std::ptr::null()) };
        if child.is_null() {
            return None;
        }
        let mut owner = 0;
        unsafe {
            GetWindowThreadProcessId(child, &mut owner);
        }
        if owner == pid {
            return Some(child as isize);
        }
    }
}

#[cfg(windows)]
fn enable_video_input(window: &WebviewWindow, parent: isize, pid: u32) -> Result<()> {
    use windows_sys::Win32::UI::{
        Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled, SetFocus},
        WindowsAndMessaging::GetForegroundWindow,
    };
    let Some(child) = video_child(parent, pid) else {
        return Ok(());
    };
    // Con --wid, mpv deshabilita su ventana al crearla. Los controles de Lua
    // necesitan que Windows le entregue el ratón y permita darle el foco.
    unsafe {
        if IsWindowEnabled(child as _) == 0 {
            EnableWindow(child as _, 1);
        }
    }
    let mut gui = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // Al volver con Alt+Tab, WebView2 intenta recuperar el foco. Nunca se lo quitamos
    // a otra aplicación ni al diálogo de subtítulos.
    if unsafe { GetGUIThreadInfo(0, &mut gui) } == 0 || gui.hwndActive as isize != parent {
        return Ok(());
    }
    if gui.hwndFocus as isize != child {
        window
            .run_on_main_thread(move || {
                if unsafe { GetForegroundWindow() } as isize == parent {
                    if let Some(child) = video_child(parent, pid) {
                        // El padre y su hijo comparten la cola de entrada de Windows.
                        unsafe {
                            SetFocus(child as _);
                        }
                    }
                }
            })
            .map_err(err)?;
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests;

//! Lo que solo puede responder Windows.
use crate::catalog::Result;
use std::{num::NonZeroIsize, path::Path};

pub const SUBTITLES: &[&str] = &["ass", "ssa", "srt", "vtt", "sub", "sup"];

/// Ventana de mpv como propietaria del selector, para que no quede oculto en pantalla completa.
pub struct Owner(pub NonZeroIsize);
impl raw_window_handle::HasWindowHandle for Owner {
    fn window_handle(
        &self,
    ) -> std::result::Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError>
    {
        let raw = raw_window_handle::Win32WindowHandle::new(self.0);
        // La ventana pertenece a mpv y sigue abierta mientras espera la respuesta.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(raw.into()) })
    }
}
impl raw_window_handle::HasDisplayHandle for Owner {
    fn display_handle(
        &self,
    ) -> std::result::Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError>
    {
        Ok(raw_window_handle::DisplayHandle::windows())
    }
}
pub fn subtitle_dialog(video: &str) -> rfd::FileDialog {
    let dialog = rfd::FileDialog::new()
        .set_title("Añadir subtítulos")
        .add_filter("Subtítulos", SUBTITLES);
    match Path::new(video).parent() {
        Some(dir) => dialog.set_directory(dir),
        None => dialog,
    }
}
#[cfg(windows)]
mod win {
    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetDriveTypeW(root: *const u16) -> u32;
    }
    #[link(name = "user32")]
    extern "system" {
        pub fn SystemParametersInfoW(
            action: u32,
            size: u32,
            data: *mut core::ffi::c_void,
            flags: u32,
        ) -> i32;
    }
}
/// El archivo está en otro equipo, así que leer por adelantado tiene un coste.
pub fn remote(path: &Path) -> bool {
    let text = path.to_string_lossy();
    if text.starts_with(r"\\") && !text.starts_with(r"\\?\") {
        return true;
    }
    #[cfg(windows)]
    if let Some(drive) = text.get(..2).filter(|d| d.ends_with(':')) {
        let root: Vec<u16> = format!("{drive}\\\0").encode_utf16().collect();
        const DRIVE_REMOTE: u32 = 4;
        // La cadena termina en cero y vive hasta el final de la llamada.
        return unsafe { win::GetDriveTypeW(root.as_ptr()) } == DRIVE_REMOTE;
    }
    false
}
/// Hay un lector de pantalla en marcha.
pub fn screen_reader() -> bool {
    #[cfg(windows)]
    {
        const SPI_GETSCREENREADER: u32 = 0x46;
        let mut on: i32 = 0;
        // Windows escribe un BOOL en la variable.
        let ok =
            unsafe { win::SystemParametersInfoW(SPI_GETSCREENREADER, 0, (&raw mut on).cast(), 0) };
        ok != 0 && on != 0
    }
    #[cfg(not(windows))]
    false
}
/// Selector de subtítulos sobre la ventana del reproductor.
pub fn pick_subtitle(video: &str, window: Option<i64>) -> Result<Option<std::path::PathBuf>> {
    let mut dialog = subtitle_dialog(video);
    if let Some(owner) = window.and_then(|w| NonZeroIsize::new(w as isize)) {
        dialog = dialog.set_parent(&Owner(owner));
    }
    Ok(dialog.pick_file())
}

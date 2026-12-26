//! Lo que solo puede responder Windows.
use crate::texts::t;
use std::path::Path;

pub const SUBTITLES: &[&str] = &["ass", "ssa", "srt", "vtt", "sub", "sup"];

pub fn subtitle_dialog(video: &str) -> rfd::FileDialog {
    let dialog = rfd::FileDialog::new()
        .set_title(t("picker.addSubtitles"))
        .add_filter(t("files.subtitles"), SUBTITLES);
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

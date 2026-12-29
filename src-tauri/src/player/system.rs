use crate::texts::t;
use std::path::{Component, Path};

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

#[cfg(windows)]
pub mod registry {
    use std::{ffi::c_void, ptr::null_mut};
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY, RRF_RT_REG_SZ};

    pub fn text(root: HKEY, key: &str, value: &str) -> Option<String> {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (key, value) = (wide(key), wide(value));
        let read = |data: *mut c_void, size: &mut u32| {
            // Both names are NUL-terminated. RegGetValueW takes the buffer size in bytes.
            let code = unsafe {
                RegGetValueW(
                    root,
                    key.as_ptr(),
                    value.as_ptr(),
                    RRF_RT_REG_SZ,
                    null_mut(),
                    data,
                    size,
                )
            };
            (code == 0).then_some(())
        };
        let mut size = 0;
        read(null_mut(), &mut size)?;
        let mut text = vec![0u16; size as usize / 2 + 1];
        size = text.len() as u32 * 2;
        read(text.as_mut_ptr().cast(), &mut size)?;
        let end = text.iter().position(|c| *c == 0)?;
        (end > 0).then(|| String::from_utf16_lossy(&text[..end]))
    }
}

/// Reads a value that Windows keeps for the whole computer.
pub fn machine(key: &str, value: &str) -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
        registry::text(HKEY_LOCAL_MACHINE, key, value)
    }
    #[cfg(not(windows))]
    {
        let _ = (key, value);
        None
    }
}

/// Any prefix other than a local drive counts as remote, including `\\?\UNC` and devices.
pub fn remote(path: &Path) -> bool {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    #[cfg(windows)]
    if let std::path::Prefix::Disk(drive) | std::path::Prefix::VerbatimDisk(drive) = prefix.kind() {
        let root = [drive.into(), b':'.into(), b'\\'.into(), 0u16];
        const DRIVE_REMOTE: u32 = 4;
        // The NUL-terminated root buffer lives through the call.
        return unsafe { win::GetDriveTypeW(root.as_ptr()) } == DRIVE_REMOTE;
    }
    #[cfg(not(windows))]
    let _ = prefix;
    true
}

pub fn screen_reader() -> bool {
    #[cfg(windows)]
    {
        const SPI_GETSCREENREADER: u32 = 0x46;
        let mut on: i32 = 0;
        // SPI_GETSCREENREADER writes a Win32 BOOL into the i32 buffer.
        let ok =
            unsafe { win::SystemParametersInfoW(SPI_GETSCREENREADER, 0, (&raw mut on).cast(), 0) };
        ok != 0 && on != 0
    }
    #[cfg(not(windows))]
    false
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn network_paths_are_remote_in_every_spelling() {
        for path in [
            r"\\servidor\anime\a.mkv",
            "//servidor/anime/a.mkv",
            r"\\?\UNC\servidor\anime\a.mkv",
            r"\\.\pipe\a.mkv",
        ] {
            assert!(remote(Path::new(path)), "{path}");
        }
        let local = std::env::temp_dir();
        let verbatim = format!(r"\\?\{}", local.display());
        assert!(!remote(&local) && !remote(Path::new(&verbatim)));
        assert!(!remote(Path::new("a.mkv")));
    }
}

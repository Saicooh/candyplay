use super::Session;
use crate::catalog::{err, Result};
use rusqlite::{params, Connection};
use serde::Deserialize;
use tauri::WebviewWindow;

#[derive(Deserialize)]
pub(super) struct Request {
    target: String,
    at: f64,
}

pub(super) fn save(
    db: &Connection,
    id: i64,
    window: &WebviewWindow,
    session: &Session,
    request: Request,
    private: bool,
) -> Result<&'static str> {
    let data = session.take_capture().ok_or("capture")?;
    let image = image::load_from_memory_with_format(&data, image::ImageFormat::Png).map_err(err)?;
    match request.target.as_str() {
        "scene" if !private && request.at.is_finite() && request.at >= 0. => {
            let small = image.thumbnail(320, 200).to_rgb8();
            let mut jpg = vec![];
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 85)
                .encode_image(&small)
                .map_err(err)?;
            db.execute(
                "INSERT INTO scenes(media,at,thumbnail) VALUES(?,?,?)",
                params![id, request.at, jpg],
            )
            .map_err(err)?;
            Ok("scene")
        }
        #[cfg(windows)]
        "copy" => {
            clipboard(window, image.into_rgba8())?;
            Ok("copy")
        }
        _ => Err("capture".into()),
    }
}

#[cfg(windows)]
fn dib(mut pixels: image::RgbaImage) -> Result<windows_sys::Win32::Foundation::HGLOBAL> {
    use windows_sys::Win32::{Foundation::GlobalFree, System::Memory::*};
    // CF_DIB with a negative height stores rows top-down in BGRA order.
    let mut header = [0i32; 10];
    header[0] = 40;
    header[1] = pixels.width() as i32;
    header[2] = -(pixels.height() as i32);
    header[3] = (32 << 16) | 1;
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
        pixel.0[3] = 255;
    }
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, 40 + pixels.len());
        if memory.is_null() {
            return Err("memory".into());
        }
        let p = GlobalLock(memory).cast::<u8>();
        if p.is_null() {
            GlobalFree(memory);
            return Err("lock".into());
        }
        std::ptr::copy_nonoverlapping(header.as_ptr().cast::<u8>(), p, 40);
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), p.add(40), pixels.len());
        GlobalUnlock(memory);
        Ok(memory)
    }
}

#[cfg(windows)]
fn clipboard(window: &WebviewWindow, pixels: image::RgbaImage) -> Result<()> {
    use windows_sys::Win32::{Foundation::GlobalFree, System::DataExchange::*};
    let hwnd = window.hwnd().map_err(err)?.0;
    let memory = dib(pixels)?;
    // Only a successful SetClipboardData transfers ownership to Windows.
    unsafe {
        for _ in 0..5 {
            if OpenClipboard(hwnd) != 0 {
                let ok = EmptyClipboard() != 0 && !SetClipboardData(8, memory).is_null();
                CloseClipboard();
                if ok {
                    return Ok(());
                }
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        GlobalFree(memory);
    }
    Err("clipboard".into())
}

#[cfg(all(test, windows))]
#[test]
fn clipboard_dib_preserves_colors_and_row_order() {
    use windows_sys::Win32::{Foundation::GlobalFree, System::Memory::*};
    let pixels = image::RgbaImage::from_vec(1, 2, vec![1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
    let memory = dib(pixels).unwrap();
    unsafe {
        let ptr = GlobalLock(memory).cast::<u8>();
        assert!(!ptr.is_null());
        let header = std::slice::from_raw_parts(ptr.cast::<i32>(), 10);
        assert_eq!(&header[..5], &[40, 1, -2, (32 << 16) | 1, 0]);
        assert_eq!(
            std::slice::from_raw_parts(ptr.add(40), 8),
            &[3, 2, 1, 255, 6, 5, 4, 255]
        );
        GlobalUnlock(memory);
        GlobalFree(memory);
    }
}

#[cfg(windows)]
pub(super) fn power(action: &str) -> bool {
    match action {
        "suspend" => unsafe {
            windows_sys::Win32::System::Power::SetSuspendState(false, false, false)
        },
        "shutdown" => {
            use std::os::windows::process::CommandExt;
            let Some(root) = std::env::var_os("SystemRoot") else {
                return false;
            };
            std::process::Command::new(std::path::Path::new(&root).join("System32/shutdown.exe"))
                .args(["/s", "/t", "0"])
                .creation_flags(0x08000000)
                .status()
                .is_ok_and(|s| s.success())
        }
        _ => false,
    }
}

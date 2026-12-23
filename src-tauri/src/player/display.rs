//! La pantalla y las tarjetas gráficas. Si cambian, lo que se midió deja de valer.
use crate::catalog::Result;
use serde::Serialize;
use tauri::WebviewWindow;

#[derive(Serialize)]
pub struct Screen {
    cards: String,
    width: u32,
    height: u32,
    hz: u32,
}
impl Screen {
    pub fn of(window: &WebviewWindow) -> Result<Self> {
        let monitor = window
            .current_monitor()
            .ok()
            .flatten()
            .ok_or("Windows no indica en qué pantalla está Candyplay.")?;
        let size = monitor.size();
        Ok(Self {
            cards: cards(),
            width: size.width,
            height: size.height,
            hz: monitor.name().map_or(0, |name| refresh(name)),
        })
    }
    /// Alto del vídeo más grande que todavía se amplía lo bastante para usar un modelo.
    pub fn source(&self) -> u32 {
        if f64::from(self.height) > 1.3 * 1080. {
            1080
        } else {
            720
        }
    }
}

#[cfg(windows)]
mod win {
    use std::{mem::size_of, ptr::null};
    use windows_sys::Win32::Graphics::Gdi::*;

    fn text(wide: &[u16]) -> String {
        let end = wide.iter().position(|c| *c == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..end])
    }
    /// Tarjetas con una pantalla conectada, sin repetir.
    pub fn cards() -> Vec<String> {
        let mut found = vec![];
        for i in 0.. {
            // Windows rellena una estructura de datos simples, de la que solo pide el tamaño.
            let mut card: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
            card.cb = size_of::<DISPLAY_DEVICEW>() as u32;
            if unsafe { EnumDisplayDevicesW(null(), i, &mut card, 0) } == 0 {
                break;
            }
            let name = text(&card.DeviceString);
            if card.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0 && !found.contains(&name) {
                found.push(name);
            }
        }
        found
    }
    pub fn refresh(monitor: &str) -> u32 {
        let name: Vec<u16> = monitor.encode_utf16().chain([0]).collect();
        // Igual que arriba. El nombre termina en cero y vive hasta el final de la llamada.
        let mut mode: DEVMODEW = unsafe { std::mem::zeroed() };
        mode.dmSize = size_of::<DEVMODEW>() as u16;
        let ok = unsafe { EnumDisplaySettingsW(name.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode) };
        // 0 y 1 significan «la que use la pantalla»
        if ok != 0 && mode.dmDisplayFrequency > 1 {
            mode.dmDisplayFrequency
        } else {
            0
        }
    }
}
/// Nombre de las tarjetas gráficas en uso.
pub fn cards() -> String {
    #[cfg(windows)]
    {
        win::cards().join(" + ")
    }
    #[cfg(not(windows))]
    String::new()
}
fn refresh(monitor: &str) -> u32 {
    #[cfg(windows)]
    {
        win::refresh(monitor)
    }
    #[cfg(not(windows))]
    {
        let _ = monitor;
        0
    }
}

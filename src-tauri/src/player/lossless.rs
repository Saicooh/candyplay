use super::session::{executable, generates};
use crate::catalog::Result;
use serde::Serialize;
use std::{
    env,
    ffi::OsString,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};

const APP: &str = "993090";
const DLL: &str = "Lossless.dll";

#[derive(Serialize)]
pub struct Lossless {
    installed: bool,
    /// Whether the bundled mpv supports frame generation, independent of DLL availability.
    supported: bool,
}
impl Lossless {
    pub fn look() -> Self {
        *KNOWN.lock().unwrap() = None;
        Self {
            installed: known().is_some(),
            supported: executable().is_ok_and(|mpv| generates(&mpv)),
        }
    }
}

/// Cache negative results to avoid waking idle Steam library drives on each lookup.
static KNOWN: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);

fn known() -> Option<PathBuf> {
    KNOWN.lock().unwrap().get_or_insert_with(find).clone()
}

pub struct Engine {
    pub mpv: PathBuf,
    dll: Option<PathBuf>,
}
impl Engine {
    pub fn pick(lossless: bool) -> Result<Self> {
        let mut engine = Self::plain()?;
        if lossless && generates(&engine.mpv) {
            engine.dll = known().filter(|p| usable(p));
        }
        Ok(engine)
    }
    /// Disable frame generation until the next explicit scan.
    pub fn distrust() {
        *KNOWN.lock().unwrap() = Some(None);
    }
    pub fn plain() -> Result<Self> {
        let mpv = executable()?;
        Ok(Self { mpv, dll: None })
    }
    pub fn generates(&self) -> bool {
        self.dll.is_some()
    }
    /// Lua enables frame generation after checking the video's frame rate.
    pub fn arguments(&self, cmd: &mut Command) {
        let Some(dll) = &self.dll else { return };
        let mut path = OsString::from("--lsfg-dll-path=");
        path.push(dll);
        cmd.arg(path).args([
            // Generate frames at the upscaled resolution.
            "--lsfg-processing-res=display",
        ]);
    }
}

fn find() -> Option<PathBuf> {
    // An empty override disables discovery.
    if let Some(path) = env::var_os("CANDYPLAY_LOSSLESS_DLL") {
        return Some(PathBuf::from(path)).filter(|p| usable(p));
    }

    let listed = uninstaller().map(|dir| dir.join(DLL));
    listed.filter(|p| usable(p)).or_else(|| {
        let mut seen = vec![];
        let mut libraries = steam().into_iter().flat_map(|root| libraries(&root));
        libraries.find_map(|library| {
            let name = library.to_string_lossy().to_lowercase().replace('/', "\\");
            if seen.contains(&name) {
                return None;
            }
            seen.push(name);
            installed_in(&library)
        })
    })
}

fn usable(path: &Path) -> bool {
    let mut start = [0; 2];
    path.is_absolute()
        && fs::File::open(path).is_ok_and(|mut f| f.read_exact(&mut start).is_ok())
        && start == *b"MZ"
}

fn libraries(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![root.to_path_buf()];
    for file in ["steamapps", "config"] {
        let text = fs::read(root.join(file).join("libraryfolders.vdf")).unwrap_or_default();
        let mut last = None;
        for (key, value) in pairs(&String::from_utf8_lossy(&text)) {
            let path = PathBuf::from(value);
            if key == "path" {
                last = Some(path);
            } else if key == APP {
                found.extend(last.take());
            } else if key.bytes().all(|b| b.is_ascii_digit()) && path.is_absolute() {
                // Older Steam files map numeric library IDs directly to paths.
                found.push(path);
            }
        }
    }
    found
}
fn installed_in(library: &Path) -> Option<PathBuf> {
    let apps = library.join("steamapps");
    let manifest = fs::read(apps.join(format!("appmanifest_{APP}.acf"))).unwrap_or_default();
    let folder = pairs(&String::from_utf8_lossy(&manifest))
        .find_map(|(key, value)| (key == "installdir").then_some(value))
        .unwrap_or_else(|| "Lossless Scaling".into());
    Some(apps.join("common").join(folder).join(DLL)).filter(|p| usable(p))
}

fn pairs(text: &str) -> impl Iterator<Item = (String, String)> + '_ {
    text.lines().filter_map(|line| {
        let mut words = vec![];
        let mut word: Option<String> = None;
        let mut chars = line.trim().chars();
        while let Some(c) = chars.next() {
            match (c, word.as_mut()) {
                ('"', None) => word = Some(String::new()),
                ('"', Some(_)) => words.extend(word.take()),
                ('\\', Some(w)) => w.extend(chars.next()),
                (c, Some(w)) => w.push(c),
                _ => {}
            }
        }
        let [key, value] = <[String; 2]>::try_from(words).ok()?;
        Some((key.to_lowercase(), value))
    })
}

#[cfg(windows)]
mod registry {
    use std::{ffi::c_void, path::PathBuf, ptr::null_mut};
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY, RRF_RT_REG_SZ};

    pub fn path(root: HKEY, key: &str, value: &str) -> Option<PathBuf> {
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
        (end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&text[..end])))
    }
}

#[cfg(windows)]
fn steam() -> Vec<PathBuf> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let mut roots = vec![];
    let places = [
        registry::path(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        registry::path(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
        registry::path(HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
        env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Steam")),
    ];
    for root in places.into_iter().flatten() {
        if root.is_absolute() && !roots.contains(&root) {
            roots.push(root);
        }
    }
    roots
}

#[cfg(windows)]
fn uninstaller() -> Option<PathBuf> {
    let key = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App {APP}");
    registry::path(
        windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
        &key,
        "InstallLocation",
    )
}
#[cfg(not(windows))]
fn steam() -> Vec<PathBuf> {
    vec![]
}
#[cfg(not(windows))]
fn uninstaller() -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn finds_the_dll_in_any_steam_library() {
        let base = env::temp_dir().join(format!("candyplay-{}", uuid::Uuid::new_v4()));
        let (steam, other) = (base.join("Steam"), base.join("Juegos de José"));
        let escaped = other.to_string_lossy().replace('\\', r"\\");
        let modern = format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{escaped}\"\n\t\t\"apps\"\n\t\t{{\n\t\t\t\"993090\"\t\t\"183144321\"\n\t\t}}\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"E:\\\\Otra\"\n\t\t\"apps\"\n\t\t{{\n\t\t\t\"70\"\t\t\"1\"\n\t\t}}\n\t}}\n}}"
        );
        write(
            &steam.join("steamapps/libraryfolders.vdf"),
            modern.as_bytes(),
        );
        assert_eq!(libraries(&steam), [steam.clone(), other.clone()]);
        assert_eq!(libraries(&steam).iter().find_map(|l| installed_in(l)), None);

        let manifest =
            "\"AppState\"\n{\n\t\"appid\"\t\t\"993090\"\n\t\"installdir\"\t\t\"LS beta\"\n}";
        write(
            &other.join("steamapps/appmanifest_993090.acf"),
            manifest.as_bytes(),
        );
        let dll = other.join("steamapps/common/LS beta/Lossless.dll");
        write(&dll, b"no es una DLL");
        assert_eq!(installed_in(&other), None);
        write(&dll, b"MZ\x90\0");
        assert_eq!(
            libraries(&steam).iter().find_map(|l| installed_in(l)),
            Some(dll)
        );

        let old = format!(
            "\"LibraryFolders\"\n{{\n\t\"ContentStatsID\"\t\"-12\"\n\t\"1\"\t\t\"{escaped}\"\n}}"
        );
        write(&steam.join("steamapps/libraryfolders.vdf"), old.as_bytes());
        assert_eq!(libraries(&steam), [steam.clone(), other]);
        fs::remove_dir_all(base).unwrap();
    }
}

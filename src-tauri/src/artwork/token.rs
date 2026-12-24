//! La credencial pertenece al usuario de Windows. Ni la biblioteca ni sus copias la contienen.
use crate::catalog::Result;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Source {
    Saved,
    Environment,
    None,
    Unavailable,
}
impl Source {
    pub(super) fn configured(&self) -> bool {
        matches!(self, Self::Saved | Self::Environment)
    }
}

fn target() -> String {
    // Una biblioteca de prueba no debe usar ni reemplazar la credencial de la principal.
    match std::env::var_os("CANDYPLAY_DATA_DIR") {
        Some(dir) => format!("Candyplay/TMDB/{}", super::id_for(dir)),
        None => "Candyplay/TMDB".into(),
    }
}

fn environment() -> Option<String> {
    ["CANDYPLAY_TMDB_TOKEN", "TMDB_READ_ACCESS_TOKEN"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .map(|v| v.trim().to_owned())
        .find(|s| !s.is_empty())
}

pub(super) fn current() -> Option<String> {
    vault::read(&target()).ok().flatten().or_else(environment)
}

pub(super) fn source() -> Source {
    match vault::read(&target()) {
        Ok(Some(_)) => Source::Saved,
        _ if environment().is_some() => Source::Environment,
        Ok(None) => Source::None,
        Err(_) => Source::Unavailable,
    }
}

fn normalize(input: &str) -> Result<&str> {
    let trimmed = input.trim();
    let value = trimmed.strip_prefix("Bearer ").unwrap_or(trimmed).trim();
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Pega el token de lectura de TMDB completo, sin espacios.".into());
    }
    Ok(value)
}

#[tauri::command]
pub(crate) async fn set_tmdb_token(token: Option<String>) -> Result<Source> {
    // Solo un borrado explícito (null) quita la credencial anterior.
    let value = token.as_deref().map(normalize).transpose()?;
    vault::write(&target(), value)?;
    Ok(source())
}

#[tauri::command]
pub(crate) async fn reveal_tmdb_token() -> Result<String> {
    // Se llama únicamente al pulsar Mostrar. Nunca se expone el valor del entorno.
    vault::read(&target())?.ok_or_else(|| "No hay un token guardado en Windows.".into())
}

#[cfg(windows)]
mod vault {
    use super::Result;
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_NOT_FOUND},
        Security::Credentials::{
            CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW,
            CRED_MAX_CREDENTIAL_BLOB_SIZE, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
        },
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub(super) fn read(name: &str) -> Result<Option<String>> {
        let target = wide(name);
        let mut raw = std::ptr::null_mut();
        // CredReadW entrega un solo bloque. Copiamos el contenido antes de liberarlo con CredFree.
        unsafe {
            if CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut raw) == 0 {
                return if GetLastError() == ERROR_NOT_FOUND {
                    Ok(None)
                } else {
                    Err("Windows no pudo leer el token de TMDB.".into())
                };
            }
            let blob = (*raw).CredentialBlob;
            let size = (*raw).CredentialBlobSize as usize;
            let value = if blob.is_null() || size == 0 {
                None
            } else {
                std::str::from_utf8(std::slice::from_raw_parts(blob, size))
                    .ok()
                    .map(str::to_owned)
            };
            CredFree(raw.cast());
            value
                .map(Some)
                .ok_or_else(|| "El token guardado no se puede leer.".into())
        }
    }

    pub(super) fn write(name: &str, value: Option<&str>) -> Result<()> {
        let mut target = wide(name);
        let Some(token) = value else {
            // Si ya se eliminó desde Windows, el resultado es el mismo.
            unsafe {
                if CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) == 0
                    && GetLastError() != ERROR_NOT_FOUND
                {
                    return Err("Windows no pudo eliminar el token de TMDB.".into());
                }
            }
            return Ok(());
        };
        if token.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
            return Err("El token es demasiado largo. Copia solo el API Read Access Token.".into());
        }
        let mut user = wide("TMDB");
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            UserName: user.as_mut_ptr(),
            CredentialBlobSize: token.len() as u32,
            CredentialBlob: token.as_ptr().cast_mut(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // CredWriteW solo lee los datos y todas las referencias viven hasta que regresa.
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            return Err("Windows no pudo guardar el token de TMDB.".into());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod vault {
    use super::Result;
    pub(super) fn read(_: &str) -> Result<Option<String>> {
        Ok(None)
    }
    pub(super) fn write(_: &str, _: Option<&str>) -> Result<()> {
        Err("El almacenamiento de credenciales requiere Windows.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_token() {
        assert_eq!(
            normalize(" \r\nBearer abc.123-xyz_test\t").unwrap(),
            "abc.123-xyz_test"
        );
        for input in ["  ", "abc xyz", "abc\r\nHeader: xyz", "abc\0xyz"] {
            assert!(normalize(input).is_err());
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_round_trip() {
        let name = format!("Candyplay/Tests/{}", uuid::Uuid::new_v4());
        assert!(vault::read(&name).unwrap().is_none());
        vault::write(&name, Some("test.one")).unwrap();
        assert_eq!(vault::read(&name).unwrap().as_deref(), Some("test.one"));
        vault::write(&name, Some("test.two")).unwrap();
        assert!(vault::write(&name, Some(&"x".repeat(3000))).is_err());
        assert_eq!(vault::read(&name).unwrap().as_deref(), Some("test.two"));
        vault::write(&name, None).unwrap();
        vault::write(&name, None).unwrap();
        assert!(vault::read(&name).unwrap().is_none());
    }
}

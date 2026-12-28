//! Credenciales del usuario de Windows, separadas por proveedor y biblioteca de prueba.
use crate::{catalog::Result, texts::t};
pub use platform::{read, write};

pub fn target(provider: &str) -> String {
    match std::env::var_os("CANDYPLAY_DATA_DIR") {
        Some(dir) => format!("Candyplay/{provider}/{}", crate::artwork::id_for(dir)),
        None => format!("Candyplay/{provider}"),
    }
}

#[cfg(windows)]
mod platform {
    use super::{t, Result};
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

    pub fn read(name: &str) -> Result<Option<String>> {
        let target = wide(name);
        let mut raw = std::ptr::null_mut();
        // CredReadW entrega un solo bloque. Copiamos el contenido antes de liberarlo con CredFree.
        unsafe {
            if CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut raw) == 0 {
                return if GetLastError() == ERROR_NOT_FOUND {
                    Ok(None)
                } else {
                    Err(t("token.readFailed"))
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
            value.map(Some).ok_or_else(|| t("token.unreadable"))
        }
    }

    pub fn write(service: &str, name: &str, value: Option<&str>) -> Result<()> {
        let mut target = wide(name);
        let Some(token) = value else {
            // Si ya se eliminó desde Windows, el resultado es el mismo.
            unsafe {
                if CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) == 0
                    && GetLastError() != ERROR_NOT_FOUND
                {
                    return Err(t("token.deleteFailed"));
                }
            }
            return Ok(());
        };
        if token.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
            return Err(t("token.tooLong"));
        }
        let mut user = wide(service);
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
            return Err(t("token.saveFailed"));
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    use super::{t, Result};
    pub fn read(_: &str) -> Result<Option<String>> {
        Ok(None)
    }
    pub fn write(_: &str, _: &str, _: Option<&str>) -> Result<()> {
        Err(t("token.needsWindows"))
    }
}

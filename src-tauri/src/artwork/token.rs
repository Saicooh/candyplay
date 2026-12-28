//! La credencial pertenece al usuario de Windows. Ni la biblioteca ni sus copias la contienen.
use crate::{catalog::Result, texts::t, vault};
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
    vault::target("TMDB")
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
        return Err(t("token.incomplete"));
    }
    Ok(value)
}

#[tauri::command]
pub(crate) async fn set_tmdb_token(token: Option<String>) -> Result<Source> {
    // Solo un borrado explícito (null) quita la credencial anterior.
    let value = token.as_deref().map(normalize).transpose()?;
    vault::write("TMDB", &target(), value)?;
    Ok(source())
}

#[tauri::command]
pub(crate) async fn reveal_tmdb_token() -> Result<String> {
    // Se llama únicamente al pulsar Mostrar. Nunca se expone el valor del entorno.
    vault::read(&target())?.ok_or_else(|| t("token.none"))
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
        vault::write("TMDB", &name, Some("test.one")).unwrap();
        assert_eq!(vault::read(&name).unwrap().as_deref(), Some("test.one"));
        vault::write("TMDB", &name, Some("test.two")).unwrap();
        assert!(vault::write("TMDB", &name, Some(&"x".repeat(3000))).is_err());
        assert_eq!(vault::read(&name).unwrap().as_deref(), Some("test.two"));
        vault::write("TMDB", &name, None).unwrap();
        vault::write("TMDB", &name, None).unwrap();
        assert!(vault::read(&name).unwrap().is_none());
    }
}

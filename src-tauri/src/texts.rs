//! The frontend loads the locale files and supplies native strings at startup.
use serde_json::Value;
use std::{fmt::Display, sync::RwLock};

static TEXTS: RwLock<Value> = RwLock::new(Value::Null);

#[tauri::command]
pub fn speak(texts: Value) {
    *TEXTS.write().unwrap() = texts;
}

pub fn section(name: &str) -> Value {
    TEXTS.read().unwrap()[name].clone()
}

pub fn t(key: &str) -> String {
    let place = format!("/native/{}", key.replace('.', "/"));
    let texts = TEXTS.read().unwrap();
    texts
        .pointer(&place)
        .and_then(Value::as_str)
        .unwrap_or(key)
        .into()
}

pub fn t_with(key: &str, name: &str, value: impl Display) -> String {
    t(key).replace(&format!("{{{name}}}"), &value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_texts_show_their_key() {
        let texts = serde_json::json!({"native": {"scan": {"empty": "Sin vídeos en {name}."}}});
        assert_eq!(t_with("scan.empty", "name", "D:/Anime"), "scan.empty");
        speak(texts);
        assert_eq!(
            t_with("scan.empty", "name", "D:/Anime"),
            "Sin vídeos en D:/Anime."
        );
        assert_eq!((t("scan"), t("nada")), ("scan".into(), "nada".into()));
        speak(Value::Null);
    }
}

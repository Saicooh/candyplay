//! Textos en el idioma de Candyplay. Los envía la interfaz al abrirse, que es la que lee `locales`.
use serde_json::Value;
use std::{fmt::Display, sync::RwLock};

static TEXTS: RwLock<Value> = RwLock::new(Value::Null);

#[tauri::command]
pub fn speak(texts: Value) {
    *TEXTS.write().unwrap() = texts;
}
/// Un grupo entero, para el guion del reproductor.
pub fn section(name: &str) -> Value {
    TEXTS.read().unwrap()[name].clone()
}
/// El texto de una clave de `native`.
pub fn t(key: &str) -> String {
    let place = format!("/native/{}", key.replace('.', "/"));
    let texts = TEXTS.read().unwrap();
    texts
        .pointer(&place)
        .and_then(Value::as_str)
        .unwrap_or(key)
        .into()
}
/// El texto de una clave con un valor en el sitio de `{name}`.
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

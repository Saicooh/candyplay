//! The frontend loads the locale files and supplies native strings at startup.
use regex::Regex;
use serde_json::Value;
use std::{
    fmt::Display,
    sync::{LazyLock, RwLock},
};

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

/// Finds the text that produced a message and leaves out whatever Candyplay had filled in.
///
/// A message such as "No se pudo acceder a {name}" keeps its wording without the folder.
pub fn template(message: &str) -> Option<String> {
    // Errors can also be recorded from the panic hook, which must never wait.
    template_in(&*TEXTS.try_read().ok()?, message)
}
fn template_in(texts: &Value, message: &str) -> Option<String> {
    fn walk<'a>(texts: &'a Value, at: &str, visit: &mut impl FnMut(&str, &'a str)) {
        for (key, value) in texts.as_object().into_iter().flatten() {
            match value {
                Value::String(text) => visit(&format!("{at}{key}"), text),
                _ => walk(value, &format!("{at}{key}."), visit),
            }
        }
    }
    static HOLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\w+\}").unwrap());
    let mut best: Option<(usize, String)> = None;
    walk(&texts["native"], "", &mut |key, text| {
        let parts: Vec<_> = HOLE.split(text).collect();
        let length = parts.iter().map(|p| p.trim().len()).sum();
        // Short labels with nothing but holes would match any message.
        if length < 12 || best.as_ref().is_some_and(|(n, _)| *n >= length) {
            return;
        }
        // Most texts are ruled out here, without building an expression for each one.
        if !parts.iter().all(|p| message.contains(p)) {
            return;
        }
        let parts: Vec<_> = parts.into_iter().map(regex::escape).collect();
        let whole = Regex::new(&format!("(?s)^{}$", parts.join("(.*?)"))).unwrap();
        let Some(found) = whole.captures(message) else {
            return;
        };
        let mut values = found.iter().skip(1).flatten();
        let shown = HOLE.replace_all(text, |hole: &regex::Captures| {
            let value = values.next().map_or("", |m| m.as_str());
            let number = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
            let service = ["MyAnimeList", "AniList", "TMDB", "Discord"].contains(&value);
            if number || service {
                value.to_string()
            } else {
                hole[0].to_string()
            }
        });
        best = Some((length, format!("{key}: {shown}")));
    });
    best.map(|(_, text)| text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn missing_texts_show_their_key() {
        let texts = json!({"native": {"scan": {"empty": "Sin vídeos en {name}."}}});
        assert_eq!(t_with("scan.empty", "name", "D:/Anime"), "scan.empty");
        speak(texts);
        assert_eq!(
            t_with("scan.empty", "name", "D:/Anime"),
            "Sin vídeos en D:/Anime."
        );
        assert_eq!((t("scan"), t("nada")), ("scan".into(), "nada".into()));
        speak(Value::Null);
    }

    #[test]
    fn templates_keep_the_wording_and_drop_the_names() {
        let locale = include_str!("../../locales/es.json");
        let native = serde_json::from_str::<Value>(locale).unwrap()["native"].take();
        let texts = json!({ "native": native });
        let of = |message: &str| template_in(&texts, message);
        assert_eq!(
            of("No se pudo acceder a D:/Anime privado. Tu progreso sigue guardado.").unwrap(),
            "scan.offline: No se pudo acceder a {name}. Tu progreso sigue guardado."
        );
        assert_eq!(
            of("MyAnimeList devolvió el error 503.").unwrap(),
            "mal.failed: MyAnimeList devolvió el error 503."
        );
        assert!(of("No se pudo abrir algo que no está en los textos (os error 5)").is_none());
        assert!(of("Especial 3").is_none());
    }
}

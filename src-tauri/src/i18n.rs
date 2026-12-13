//! Translations for text built on the Rust side (tray menu, native dialogs).
//!
//! French text is the key; English comes from the same `locales/en.json` file as the front.
//! Always pass the key as a string literal: `npm run i18n:check` reads it from the source.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Language {
    #[default]
    Fr,
    En,
}

static EN: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../locales/en.json"))
        .expect("locales/en.json must be a flat JSON object of strings")
});

/// Translates a French source string.
pub fn t(key: &'static str, lang: Language) -> &'static str {
    match lang {
        Language::Fr => key,
        Language::En => EN.get(key).map_or(key, String::as_str),
    }
}

/// Translates a French source string and replaces its `{name}` placeholders.
pub fn t_with(key: &'static str, lang: Language, vars: &[(&str, &str)]) -> String {
    interpolate(t(key, lang), vars)
}

fn interpolate(text: &str, vars: &[(&str, &str)]) -> String {
    vars.iter().fold(text.to_owned(), |acc, (name, value)| {
        acc.replace(&format!("{{{name}}}"), value)
    })
}

/// French if the locale is French, English for anything else.
pub fn detect_language(locale: Option<&str>) -> Language {
    match locale {
        Some(l) if l.trim().to_ascii_lowercase().starts_with("fr") => Language::Fr,
        _ => Language::En,
    }
}

/// Language of the Windows session, used for the first launch.
pub fn system_language() -> Language {
    detect_language(sys_locale::get_locale().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_locale_file_parses() {
        LazyLock::force(&EN);
    }

    #[test]
    fn french_returns_the_key() {
        assert_eq!(
            t("Texte sans traduction", Language::Fr),
            "Texte sans traduction"
        );
    }

    #[test]
    fn missing_english_falls_back_to_the_key() {
        assert_eq!(
            t("Texte sans traduction", Language::En),
            "Texte sans traduction"
        );
    }

    #[test]
    fn placeholders_are_replaced() {
        assert_eq!(
            t_with("Il reste {count} tâches", Language::Fr, &[("count", "3")]),
            "Il reste 3 tâches"
        );
    }

    #[test]
    fn detects_french_and_defaults_to_english() {
        assert_eq!(detect_language(Some("fr-FR")), Language::Fr);
        assert_eq!(detect_language(Some("FR")), Language::Fr);
        assert_eq!(detect_language(Some("en-US")), Language::En);
        assert_eq!(detect_language(Some("de-DE")), Language::En);
        assert_eq!(detect_language(None), Language::En);
    }

    #[test]
    fn language_serializes_lowercase() {
        assert_eq!(serde_json::to_string(&Language::Fr).unwrap(), "\"fr\"");
    }
}

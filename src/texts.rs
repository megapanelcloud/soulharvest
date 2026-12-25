//! What players read. The server translates it into each player's language.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use soulshale_plugin::{Component, Player, Text, TextColor, Uuid, translations};

use crate::config::Settings;
use crate::logic::text::fill;

const GERMAN: &str = include_str!("../lang/de_de.json");

/// The English texts, for a language the server does not know.
static ENGLISH: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../lang/en_us.json")).unwrap_or_default());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Good,
    Bad,
    Accent,
    Value,
}

pub fn color(settings: &Settings, tone: Tone) -> TextColor {
    let colors = &settings.colors;
    let name = match tone {
        Tone::Plain => &colors.text,
        Tone::Good => &colors.good,
        Tone::Bad => &colors.bad,
        Tone::Accent => &colors.accent,
        Tone::Value => &colors.value,
    };
    TextColor::parse(name).unwrap_or(TextColor::WHITE)
}

/// Says which colors and which language of the settings mean nothing.
pub fn check(settings: &Settings) {
    let colors = &settings.colors;
    for (key, name) in [
        ("accent", &colors.accent),
        ("text", &colors.text),
        ("value", &colors.value),
        ("good", &colors.good),
        ("bad", &colors.bad),
    ] {
        if TextColor::parse(name).is_none() {
            soulshale_plugin::warn!("colors.{key}: {name} is no color; white is used");
        }
    }
    // The server answers a language nobody ships with the English text. Owners can add files to
    // the plugin's lang folder, so the server is asked.
    let text = |locale: &str| translations::pattern("soulharvest.reload.done", locale).ok();
    let language = &settings.language;
    if !language.starts_with("en") && text(language) == text("en_us") {
        soulshale_plugin::warn!("language: there are no texts for {language}; English is used");
    }
}

/// A value inside a message.
pub fn value(settings: &Settings, text: impl Into<String>) -> Component {
    Component::text(text).color(color(settings, Tone::Value))
}

/// A translated sentence of the plugin.
pub fn sentence(
    settings: &Settings,
    tone: Tone,
    key: &str,
    args: impl IntoIterator<Item = Component>,
) -> Component {
    Component::translatable(format!("soulharvest.{key}"))
        .color(color(settings, tone))
        .args(args)
}

/// A line of chat under the plugin's mark.
pub fn line(settings: &Settings, body: Component) -> Component {
    let mark = Component::text("Harvest » ").color(color(settings, Tone::Accent));
    Component::text("").append(mark).append(body)
}

/// Sends a sentence to a player who is online.
pub fn tell(
    settings: &Settings,
    player: Uuid,
    tone: Tone,
    key: &str,
    args: impl IntoIterator<Item = Component>,
) {
    let text = Text::from(line(settings, sentence(settings, tone, key, args)));
    // A player who left has nothing to read.
    let _ = Player::new(player).send(text);
}

/// Says above the hotbar why nothing happened.
pub fn hint(settings: &Settings, player: Uuid, key: &str) {
    let text = Text::from(sentence(settings, Tone::Bad, key, []));
    let _ = Player::new(player).action_bar(text);
}

/// A sentence in the language of the settings, for the console, which the server does not
/// translate for.
pub fn local(settings: &Settings, key: &str, args: &[String]) -> String {
    let full = format!("soulharvest.{key}");
    let pattern = translations::pattern(&full, &settings.language)
        .ok()
        .or_else(|| ENGLISH.get(&full).cloned())
        .unwrap_or(full);
    fill(&pattern, args)
}

/// The language of players whose own is not shipped: the config's. German of other countries
/// reads the German texts.
pub fn use_language(settings: &Settings) {
    let used = translations::set_default_locale(&settings.language)
        .and_then(|()| translations::register("de", GERMAN));
    if let Err(e) = used {
        soulshale_plugin::warn!("the language of the config cannot be set: {e}");
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    fn texts(json: &str) -> BTreeMap<String, String> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn every_language_has_every_text() {
        let english = texts(include_str!("../lang/en_us.json"));
        let german = texts(super::GERMAN);
        let keys = |m: &BTreeMap<String, String>| m.keys().cloned().collect::<BTreeSet<_>>();
        assert_eq!(keys(&german), keys(&english));
        for (key, text) in &english {
            assert_eq!(
                text.matches("%s").count(),
                german[key].matches("%s").count(),
                "{key}"
            );
        }
    }

    /// Every key the code names exists.
    #[test]
    fn the_code_names_only_known_keys() {
        let english = texts(include_str!("../lang/en_us.json"));
        let areas: BTreeSet<&str> = english.keys().filter_map(|k| k.split('.').nth(1)).collect();
        let mut unknown = Vec::new();
        let mut folders = vec![std::path::PathBuf::from("src")];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let source = std::fs::read_to_string(&path).unwrap();
                for part in source.split('"') {
                    let named = part.split_once('.').is_some_and(|(area, rest)| {
                        areas.contains(area)
                            && !rest.is_empty()
                            && rest.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                    });
                    if named && !english.contains_key(&format!("soulharvest.{part}")) {
                        unknown.push(part.to_owned());
                    }
                }
            }
        }
        assert!(unknown.is_empty(), "{unknown:?}");
    }
}

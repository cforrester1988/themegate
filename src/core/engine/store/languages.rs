//! The language that a page is rendered in, and what the store says about its languages.

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use super::DataMistake;
use super::Entry;
use super::GLOBALS;
use super::Store;

impl Store {
    /// The languages in the theme's own data, with the shop's main one first. Empty when that has
    /// no `shop.published_locales`.
    pub fn listed_languages(&self) -> &[String] {
        &self.listed_languages
    }

    /// The language of the pages. Nothing when the data doesn't say it.
    pub fn language(&self) -> Option<&str> {
        self.globals.get("request")?["locale"]["iso_code"].as_str()
    }

    /// Makes this the language of the pages. Unless it's the shop's main language, the shop gets
    /// no other one: nothing says what each address is in a second language, and in a shop with
    /// a single language they're all known.
    pub fn set_language(&mut self, language: &str) {
        let shop = self.globals.get("shop");
        let published = shop.and_then(|shop| shop.get("published_locales"));
        let published = published.and_then(Value::as_array);
        let mut published = published.into_iter().flatten();
        let listed = published.find(|locale| locale["iso_code"] == language);
        let is_main = listed.is_some_and(|locale| locale["primary"] == true);
        let locale = match listed {
            Some(locale) if is_main => locale.clone(),
            _ => main_locale(language, listed),
        };
        self.set("request", "locale", &locale);
        self.set("localization", "language", &locale);
        if !is_main {
            let only = json!([locale]);
            self.set("localization", "available_languages", &only);
            self.set("shop", "published_locales", &only);
        }
    }

    /// Takes over what the theme's own files say about the shop's languages.
    pub(super) fn read_languages(&mut self, entries: &[Entry]) -> Vec<DataMistake> {
        let mut mistakes = Vec::new();
        let shops = entries.iter().filter(|entry| entry.kind == GLOBALS);
        for shop in shops.filter(|entry| entry.property.name == "shop") {
            let Some(locales) = shop.property.value.get("published_locales") else {
                continue;
            };
            for locale in locales.items() {
                let code = locale.get("iso_code").and_then(|code| code.as_text());
                let Some(code) = code else {
                    mistakes.push(DataMistake {
                        path: shop.path.clone(),
                        line: locale.line,
                        message: "a language needs its `iso_code`, such as \"fr\"".to_string(),
                    });
                    continue;
                };
                let is_main = locale
                    .get("primary")
                    .is_some_and(|primary| primary.is_true());
                let place = if is_main {
                    0
                } else {
                    self.listed_languages.len()
                };
                self.listed_languages.insert(place, code.to_string());
            }
        }
        if !self.listed_languages.is_empty() {
            let shop = self.globals.get("shop").cloned().unwrap_or_default();
            // Both are "the languages that are available on the store".
            self.set(
                "localization",
                "available_languages",
                &shop["published_locales"],
            );
        }
        mistakes
    }

    /// Changes a variable that every file can read, if the data has it.
    fn set(&mut self, variable: &str, property: &str, value: &Value) {
        if let Some(Value::Object(variable)) = self.globals.get_mut(variable) {
            variable.insert(property.to_string(), value.clone());
        }
    }
}

/// The locale of a shop's only language. `listed` is the one in the data, which may be that of a
/// second language. What isn't known, such as the name, is left out.
fn main_locale(language: &str, listed: Option<&Value>) -> Value {
    let mut locale = Map::new();
    // These two are the same in every shop. The name is in the shop's main language.
    for property in ["endonym_name", "direction"] {
        if let Some(value) = listed.and_then(|listed| listed.get(property)) {
            locale.insert(property.to_string(), value.clone());
        }
    }
    locale.insert("$type".to_string(), json!("shop_locale"));
    locale.insert("iso_code".to_string(), json!(language));
    locale.insert("primary".to_string(), json!(true));
    locale.insert("root_url".to_string(), json!("/"));
    Value::Object(locale)
}

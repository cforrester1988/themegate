//! Reads the settings of the theme itself: those that every file can read as `settings`.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::engine::store::Store;
use crate::core::engine::store::reference;
use crate::core::page::colors::color_object;
use crate::core::page::liquid_in_settings::Palette;
use crate::core::page::markers;
use crate::core::page::markers::unknown;
use crate::core::page::schema::SettingDefinition;
use crate::core::page::schema::read_theme_schema;
use crate::core::page::setting_values::SettingValues;
use crate::core::page::setting_values::scheme_id;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonValue;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;

const SCHEMA: &str = "config/settings_schema.json";
pub const DATA: &str = "config/settings_data.json";

pub struct ThemeSettings {
    pub values: Map<String, Value>,
    /// What the settings of sections and blocks need from them.
    pub for_parts: SettingValues,
    /// The sections that `{% section %}` places, by the name of their file.
    pub static_sections: Option<JsonValue>,
}

pub fn read_theme_settings(
    theme_root: &Path,
    store: Store,
    editor_texts: BTreeMap<String, String>,
) -> Result<ThemeSettings, Problem> {
    let text = read_text(theme_root, SCHEMA).map_err(|reason| unusable(SCHEMA, &reason))?;
    let definitions = read_theme_schema(SCHEMA, text)
        .map_err(|(line, reason)| unusable(SCHEMA, &format!("line {line}: {reason}")))?;
    let current = read_current(theme_root)?;

    let mut values = SettingValues {
        store,
        editor_texts,
        palette: palette_in(&definitions, current.as_ref()),
        color_schemes: Vec::new(),
    };
    let group = definitions
        .iter()
        .find(|one| one.setting_type == "color_scheme_group");
    if let Some(group) = group {
        add_color_schemes(group, current.as_ref(), &mut values);
    }

    let mut settings = values
        .read_all(&definitions, SCHEMA, current.as_ref(), DATA)
        .values;
    if let Some(group) = group {
        settings.insert(group.id.clone(), schemes_value(&values.color_schemes));
    }
    if !values.palette.id.is_empty() {
        settings.insert(values.palette.id.clone(), palette_value(&values.palette));
    }
    Ok(ThemeSettings {
        values: settings,
        for_parts: values,
        static_sections: current.and_then(|current| current.get("sections").cloned()),
    })
}

/// The saved values, or nothing for a theme without them.
/// <https://shopify.dev/docs/storefronts/themes/architecture/config/settings-data-json>
fn read_current(theme_root: &Path) -> Result<Option<JsonValue>, Problem> {
    if !theme_root.join(DATA).exists() {
        return Ok(None);
    }
    let text = read_text(theme_root, DATA).map_err(|reason| unusable(DATA, &reason))?;
    let data = read_json(&SourceText::new(DATA, text))
        .map_err(|(line, reason)| unusable(DATA, &format!("line {line}: {reason}")))?;
    let Some(current) = data.get("current") else {
        return Ok(None);
    };
    // It can also be the name of one of the presets.
    let JsonContent::Text(name) = &current.content else {
        return Ok(Some(current.clone()));
    };
    match data.get("presets").and_then(|presets| presets.get(name)) {
        Some(preset) => Ok(Some(preset.clone())),
        None => Err(unusable(
            DATA,
            &format!("`current` names the preset {name}, which isn't there"),
        )),
    }
}

fn unusable(path: &str, reason: &str) -> Problem {
    Problem {
        path: Some(path.to_string()),
        ..Problem::new(
            ProblemCode::UnreadableFile,
            format!("{path} can't be used, so nothing was rendered: {reason}"),
        )
    }
}

/// "Merchant-customized values are preserved and take precedence over new defaults."
fn palette_in(definitions: &[SettingDefinition], current: Option<&JsonValue>) -> Palette {
    let mut palettes = definitions.iter();
    let Some(definition) = palettes.find(|one| one.setting_type == "color_palette") else {
        return Palette::default();
    };
    let saved = current.and_then(|current| current.get(&definition.id));
    let mut colors: Vec<(String, String)> = Vec::new();
    for source in [saved, definition.default.as_ref()].into_iter().flatten() {
        for color in source.properties() {
            let is_new = !colors.iter().any(|(name, _)| *name == color.name);
            if is_new && let Some(text) = color.value.as_text() {
                colors.push((color.name.clone(), text.to_string()));
            }
        }
    }
    Palette {
        id: definition.id.clone(),
        colors,
    }
}

fn palette_value(palette: &Palette) -> Value {
    let mut colors = Map::new();
    for (name, written) in &palette.colors {
        let color = color_object(&palette.fill_in(written));
        let color = color.unwrap_or_else(|| unknown("a palette color in another format"));
        colors.insert(name.clone(), color);
    }
    markers::palette(Value::Object(colors))
}

/// Each scheme becomes an object of the store, because several settings can pick the same one.
fn add_color_schemes(
    group: &SettingDefinition,
    current: Option<&JsonValue>,
    values: &mut SettingValues,
) {
    let schemes = current.and_then(|current| current.get(&group.id));
    for scheme in schemes.map_or(&[][..], JsonValue::properties) {
        let saved = scheme.value.get("settings");
        let settings = values.read_all(&group.scheme_settings, SCHEMA, saved, DATA);
        let object = json!({
            "$type": "color_scheme",
            "id": scheme.name,
            "settings": markers::settings(Value::Object(settings.values)),
        });
        values.store.add_object(scheme_id(&scheme.name), object);
        values.color_schemes.push(scheme.name.clone());
    }
}

/// `settings.color_schemes`, which a theme loops over.
fn schemes_value(ids: &[String]) -> Value {
    if ids.is_empty() {
        return unknown("a color_scheme_group setting without a value");
    }
    ids.iter().map(|id| reference(&scheme_id(id))).collect()
}

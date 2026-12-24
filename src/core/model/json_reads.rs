//! Adds what the settings in a JSON template or section group read from metafields and
//! metaobjects.

use std::collections::BTreeMap;
use std::slice;

use crate::core::model::meanings::find_meanings;
use crate::core::model::metaobject_pages::metaobject_in_template;
use crate::core::model::settings::Settings;
use crate::core::model::template_names::TemplateNames;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::find_uses;
use crate::core::model::typing::theme_types::PlacedRead;
use crate::core::model::typing::theme_types::ThemeTypes;
use crate::core::model::typing::theme_types::UnreadJson;
use crate::core::project::files::FileKind;
use crate::core::project::files::LiquidPath;
use crate::core::shopify::connected_settings::find_connected_settings;
use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::read_liquid_file;
use crate::core::shopify::source_text::SourceText;

/// A JSON template or section group.
pub struct JsonFile {
    /// Without any text when the file can't be opened.
    pub source: SourceText,
    pub can_be_opened: bool,
}

/// The snippets that the settings render: a "Custom Liquid" section holds a whole piece of code.
pub fn calls_in_settings(json: &SourceText) -> Vec<Call> {
    let mut calls = Vec::new();
    match find_connected_settings(json, &["render", "include"]) {
        Some(settings) => {
            for setting in settings {
                calls.extend(setting.liquid.calls);
            }
        }
        // Broken JSON still says which names it can pass.
        None => {
            let file = LiquidPath {
                path: json.path.clone(),
                name: String::new(),
                kind: FileKind::Template,
            };
            calls = read_liquid_file(file, json.text.to_string()).calls;
        }
    }
    calls
}

pub fn add_json_reads(types: &mut ThemeTypes, json: &JsonFile, settings: &Settings) {
    let source = &json.source;
    let connected = if json.can_be_opened {
        find_connected_settings(source, &["metafields", "metaobject"])
    } else {
        None
    };
    let Some(connected) = connected else {
        // Nobody knows what its settings hold.
        let may_read = |word| !json.can_be_opened || source.text.contains(word);
        types.unread_json.push(UnreadJson {
            place: source.place(0, 0),
            may_read_metafields: may_read("metafields"),
            may_read_metaobjects: may_read("metaobject"),
        });
        return;
    };
    for setting in connected {
        for meanings in find_meanings(slice::from_ref(&setting.liquid)) {
            let uses = find_uses(&Context {
                file: &setting.liquid,
                meanings: &meanings,
                template_names: &TemplateNames::None,
                settings,
                objects: &types.objects,
                definitions: &types.definitions,
                metaobject: metaobject_in_template(&source.path),
                is_rendered: false,
                passed: BTreeMap::new(),
            });
            types
                .reads_in_json
                .extend(uses.reads.into_iter().map(|read| PlacedRead {
                    place: setting.place(read.key.span, source),
                    read,
                    from_callers: None,
                }));
        }
    }
}

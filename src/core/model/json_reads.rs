//! Adds what the settings in a JSON template or section group read from metafields.

use std::slice;

use crate::core::model::meanings::find_meanings;
use crate::core::model::theme::ThemeModel;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::find_property_reads;
use crate::core::model::typing::theme_types::PlacedRead;
use crate::core::shopify::connected_settings::find_connected_settings;
use crate::core::shopify::source_text::SourceText;

pub fn add_json_reads(theme: &mut ThemeModel, json: &SourceText) {
    let Some(types) = &mut theme.types else {
        return;
    };
    let Some(connected) = find_connected_settings(json, "metafields") else {
        types.unread_json.push(json.place(0, 0));
        return;
    };
    for setting in connected {
        for meanings in find_meanings(slice::from_ref(&setting.liquid)) {
            let reads = find_property_reads(&Context {
                file: &setting.liquid,
                meanings: &meanings,
                settings: &theme.settings,
                objects: &types.objects,
                definitions: &types.definitions,
            });
            types
                .reads_in_json
                .extend(reads.into_iter().map(|read| PlacedRead {
                    place: setting.place(read.key.span, json),
                    read,
                }));
        }
    }
}

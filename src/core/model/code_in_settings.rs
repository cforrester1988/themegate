//! Finds the code in settings that can render a snippet. Such code is a caller like any file:
//! a "Custom Liquid" section holds a whole piece of it.

use crate::core::model::json_reads::JsonFile;
use crate::core::project::files::FileKind;
use crate::core::project::schema_text::part_on_its_lines;
use crate::core::shopify::connected_settings::ConnectedSetting;
use crate::core::shopify::connected_settings::ValuesIn;
use crate::core::shopify::connected_settings::find_connected_settings;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::source_text::SourceText;

/// The theme's own settings stand directly in it, without a `settings` around them.
pub const SETTINGS_DATA: &str = "config/settings_data.json";

/// The value of one setting, and the JSON that it's in.
#[derive(Clone, Copy)]
pub struct CodeInSetting<'a> {
    pub setting: &'a ConnectedSetting,
    pub json: &'a SourceText,
}

/// The settings with a `{% render %}` or `{% include %}`. Nothing when a file that can have one
/// can't be read, because then nobody knows what it renders.
pub fn find_code_in_settings(files: &[&JsonFile]) -> Option<Vec<Vec<ConnectedSetting>>> {
    let mut found = Vec::new();
    for json in files {
        if !json.can_be_opened {
            return None;
        }
        let source = &json.source;
        // The texts of the theme editor don't say which of them is the default of a setting.
        let is_whole_file = source.path == SETTINGS_DATA || source.path.starts_with("locales/");
        let values_in = if is_whole_file {
            ValuesIn::WholeFile
        } else {
            ValuesIn::Settings
        };
        // Reading JSON takes time, and few files have a tag in it.
        found.push(if source.text.contains("{%") {
            find_connected_settings(source, values_in, &["render", "include"])?
        } else {
            Vec::new()
        });
    }
    Some(found)
}

/// The schemas of the sections and blocks, where a setting can have code as its default.
pub fn schemas_of(files: &[LiquidFile]) -> Vec<JsonFile> {
    let mut schemas = Vec::new();
    for file in files {
        if !matches!(file.kind, FileKind::Section | FileKind::Block) {
            continue;
        }
        for span in &file.schema_json {
            let json = part_on_its_lines(&file.source.text, span.start, span.end);
            schemas.push(JsonFile {
                source: SourceText::new(&file.source.path, json),
                can_be_opened: true,
            });
        }
    }
    schemas
}

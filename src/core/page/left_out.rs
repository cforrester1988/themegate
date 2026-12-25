//! Names the layouts, section groups and other JSON files that aren't rendered at all, because
//! a mistake in them would go unseen.

use std::collections::BTreeSet;

use crate::core::page::page_builder::PageBuilder;

impl PageBuilder<'_> {
    /// `json_files` are the theme's templates and section groups.
    pub fn name_what_is_left_out(&mut self, json_files: &[String]) {
        let rendered = self.parts.iter().map(|part| part.file.clone());
        let rendered: BTreeSet<String> = rendered.collect();
        let layouts = self.files.keys();
        for path in layouts.filter(|path| path.starts_with("layout/")) {
            if !rendered.contains(path) {
                let reason = format!("{path}, which no template asks for by its name");
                self.left_out.push(reason);
            }
        }
        for path in json_files {
            // Such as `templates/index.context.canada.json`.
            if let Some((parent, _)) = path.split_once(".context.") {
                self.left_out.push(match parent.strip_prefix("sections/") {
                    Some(group) => format!("the section group {group} for one market"),
                    None => "a template's changes for one market".to_string(),
                });
            } else if path.starts_with("sections/") && !self.asked_files.contains_key(path) {
                let reason =
                    format!("{path}, which no rendered layout or template asks for by its name");
                self.left_out.push(reason);
            }
        }
    }
}

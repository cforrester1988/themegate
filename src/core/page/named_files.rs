//! Keeps only what uses some files of the theme, for `gate render <file>` after an edit.

use std::collections::BTreeSet;

use crate::core::page::PlacedPart;
use crate::core::page::Role;
use crate::core::page::ThemePages;
use crate::core::page::liquid_tags::tags_in;
use crate::core::page::used_files::ThemeUses;
use crate::core::page::used_files::Uses;
use crate::core::page::used_files::files_of_part;
use crate::core::page::used_files::placed_file;

/// Every page can read what's in these.
const USED_EVERYWHERE: [&str; 2] = ["config/", "locales/"];

impl ThemePages {
    /// Leaves out the parts that use none of these files, which are paths from the theme's
    /// root. Gives back the files that no part uses.
    pub fn keep_what_uses(&mut self, named: &BTreeSet<String>) -> Vec<String> {
        let is_everywhere = |file: &String| {
            USED_EVERYWHERE
                .iter()
                .any(|folder| file.starts_with(folder))
        };
        if named.iter().any(is_everywhere) {
            return Vec::new();
        }
        let theme_uses = ThemeUses::read(&self.shared.files);
        let mut not_used = named.clone();
        for part in &mut self.parts {
            let uses = uses_of(part, &theme_uses);
            let used = named.iter().filter(|file| is_used(file, part, &uses));
            let used: Vec<&String> = used.collect();
            part.role = if used.is_empty() {
                Role::Unneeded
            } else {
                Role::Wanted
            };
            not_used.retain(|file| !used.contains(&file));
        }
        self.keep_who_asks();
        self.drop_unneeded();
        not_used.into_iter().collect()
    }

    /// Often only the engine can say whether a layout really places a section. Then the
    /// layout is rendered for that too.
    fn keep_who_asks(&mut self) {
        // The one that asks comes before what it asks for.
        for place in (0..self.parts.len()).rev() {
            let part = &self.parts[place];
            if part.role == Role::Unneeded {
                continue;
            }
            let Some(asker) = part.asked_by.as_ref().map(|asked_by| asked_by.part) else {
                continue;
            };
            let asks = &self.parts[asker];
            // A layout takes longer than its header, so it's left out when it can be.
            let text = self.shared.files.get(&asks.file);
            if asks.asked_by.is_none() && text.is_some_and(|text| always_places(text, &part.file)) {
                self.parts[place].asked_by = None;
                continue;
            }
            if asks.role == Role::Unneeded {
                self.parts[asker].role = Role::OnlyAsks;
            }
        }
    }

    fn drop_unneeded(&mut self) {
        let mut new_places = Vec::new();
        let mut kept = 0;
        for part in &self.parts {
            new_places.push(kept);
            if part.role != Role::Unneeded {
                kept += 1;
            }
        }
        self.parts.retain(|part| part.role != Role::Unneeded);
        for part in &mut self.parts {
            if let Some(asked_by) = &mut part.asked_by {
                asked_by.part = new_places[asked_by.part];
            }
        }
    }
}

/// Whether the tag for this section or group is outside of every condition, loop and other
/// block, so that it runs whenever the text is rendered.
fn always_places(text: &str, file: &str) -> bool {
    let tags = tags_in(text);
    let names: BTreeSet<&str> = tags.iter().map(|tag| tag.name).collect();
    let mut open_blocks = 0_usize;
    for tag in &tags {
        if tag.name.starts_with("end") {
            open_blocks = open_blocks.saturating_sub(1);
        } else if names.contains(format!("end{}", tag.name).as_str()) {
            open_blocks += 1;
        } else if ["break", "continue"].contains(&tag.name) {
            // Outside of a loop it ends the whole file.
            return false;
        } else if open_blocks == 0 && placed_file(tag.name, tag.markup).as_deref() == Some(file) {
            return true;
        }
    }
    false
}

fn uses_of(part: &PlacedPart, theme_uses: &ThemeUses) -> Uses {
    let mut files = vec![format!("{}.liquid", part.render.name)];
    files.extend(part.render.section.iter().flat_map(files_of_part));
    theme_uses.of_all(files)
}

fn is_used(file: &String, part: &PlacedPart, uses: &Uses) -> bool {
    // The second is the JSON file with the section's settings.
    uses.files.contains(file)
        || part.file == *file
        || (uses.any_asset && file.starts_with("assets/"))
}

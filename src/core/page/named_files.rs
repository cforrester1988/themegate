//! Finds which parts of the pages use some files of the theme, for `gate render <file>` after an
//! edit, and keeps only those.

use std::collections::BTreeSet;

use crate::core::engine::store::own_data;
use crate::core::page::AskedBy;
use crate::core::page::PlacedPart;
use crate::core::page::Role;
use crate::core::page::ThemePages;
use crate::core::page::liquid_tags::tags_in;
use crate::core::page::used_files::ThemeUses;
use crate::core::page::used_files::Uses;
use crate::core::page::used_files::placed_file;

/// Every page can read what's in these.
const USED_EVERYWHERE: [&str; 3] = ["config/", "locales/", own_data::FOLDER];

impl ThemePages {
    /// Sets the role of every part, for these paths from the theme's root. Gives back those of
    /// the files that no part uses.
    pub fn mark_what_uses(&mut self, named: &BTreeSet<String>) -> Vec<String> {
        let is_everywhere = |file: &str| {
            let mut folders = USED_EVERYWHERE.iter();
            folders.any(|folder| file.starts_with(folder))
        };
        let all_are_wanted = named.iter().any(|file| is_everywhere(file));
        let theme_uses = ThemeUses::read(
            &self.shared.files,
            &self.shared.theme_blocks,
            BTreeSet::new(),
        );
        let mut not_used = named.clone();
        for part in &mut self.parts {
            let uses = uses_of(part, &theme_uses);
            let used = named.iter().filter(|file| is_used(file, part, &uses));
            let used: Vec<&String> = used.collect();
            part.role = if used.is_empty() && !all_are_wanted {
                Role::Unneeded
            } else {
                Role::Wanted
            };
            not_used.retain(|file| !used.contains(&file));
        }
        self.mark_who_is_asked();

        // A template that can't be read has a problem of its own.
        let has_problem = |file: &String| {
            let mut problems = self.problems.iter();
            problems.any(|problem| problem.path.as_ref() == Some(file))
        };
        not_used.retain(|file| !is_everywhere(file) && !has_problem(file));
        not_used.into_iter().collect()
    }

    /// A layout with a section in a condition has to be rendered, because only the engine can
    /// say whether the section is on the page. A layout that places it in any case isn't
    /// needed. That saves time, because a layout takes longer than its header.
    fn mark_who_is_asked(&mut self) {
        // From the end, because the one that asks comes before what it asks for.
        for place in (0..self.parts.len()).rev() {
            let part = &self.parts[place];
            let Some(asked_by) = &part.asked_by else {
                continue;
            };
            let asker = &self.parts[asked_by.part];
            let text = self.shared.files.get(&asker.file);
            let is_certain = asker.asked_by.is_none()
                && text.is_some_and(|text| always_places(text, &asked_by.file));
            if part.role != Role::Unneeded && asker.role == Role::Unneeded && !is_certain {
                let asker = asked_by.part;
                self.parts[asker].role = Role::OnlyAsks;
            }
        }
    }

    /// The Liquid files that a part may come to, for one that was stopped and can't say.
    pub fn files_of(&self, part: &PlacedPart) -> BTreeSet<String> {
        let theme_uses = ThemeUses::read(
            &self.shared.files,
            &self.shared.theme_blocks,
            BTreeSet::new(),
        );
        uses_of(part, &theme_uses).files
    }

    /// Leaves out the parts that `mark_what_uses` found no use for.
    pub fn drop_unneeded(&mut self) {
        let mut new_places = Vec::new();
        let mut kept = 0;
        for part in &self.parts {
            let is_kept = part.role != Role::Unneeded;
            new_places.push(is_kept.then_some(kept));
            kept += usize::from(is_kept);
        }
        self.parts.retain(|part| part.role != Role::Unneeded);
        for part in &mut self.parts {
            part.asked_by = part.asked_by.take().and_then(|asked_by| {
                // Without its asker it's a part that is on the page in any case.
                let part = new_places[asked_by.part]?;
                Some(AskedBy { part, ..asked_by })
            });
        }
    }
}

/// Whether the tag for this section or group is outside of every condition, loop and other
/// block, so that it runs whenever the text is rendered.
pub fn always_places(text: &str, file: &str) -> bool {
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
    match &part.render.section {
        Some(section) => theme_uses.of_part(section),
        None => theme_uses.of_all([format!("{}.liquid", part.render.name)]),
    }
}

fn is_used(file: &String, part: &PlacedPart, uses: &Uses) -> bool {
    // The second is the JSON file with the section's settings.
    uses.files.contains(file)
        || part.file == *file
        || (uses.any_asset && file.starts_with("assets/"))
}

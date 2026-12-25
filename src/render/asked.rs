//! Which layouts and sections are really on a page. A tag can place one behind a condition, so
//! gate renders all that a page might ask for, and the engine says which tags ran.

use std::collections::BTreeSet;

use crate::core::engine::Rendered;
use crate::core::error::Error;
use crate::core::page::PartKind;
use crate::core::page::PlacedPart;
use crate::core::page::Role;
use crate::core::page::ThemePages;
use crate::core::page::layouts::Layout;
use crate::core::page::layouts::USUAL_LAYOUT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Yes,
    /// An unknown value decided it.
    Maybe,
    No,
}

/// One answer for each of the pages' parts. `results` are in the same order.
pub fn who_is_asked_for(pages: &ThemePages, results: &[Result<Rendered, Error>]) -> Vec<Asked> {
    let mut all: Vec<Asked> = Vec::new();
    for part in &pages.parts {
        let Some(asked_by) = &part.asked_by else {
            all.push(Asked::Yes);
            continue;
        };
        // The one that asks comes first in the list. When it isn't on a page itself, nothing
        // that it asks for is.
        let asker = asked_by.part;
        if all[asker] == Asked::No {
            all.push(Asked::No);
            continue;
        }
        all.push(match &results[asker] {
            // Without an answer the run isn't finished, and shows what it has.
            Err(_) => Asked::Yes,
            Ok(rendered) if part.kind == PartKind::Layout => {
                let chosen = layout_of(&pages.parts[asker], rendered);
                if chosen == Ok(Layout::File(part.file.clone())) {
                    Asked::Yes
                } else {
                    Asked::No
                }
            }
            Ok(rendered) => match rendered.asked_for.get(&asked_by.file) {
                Some(false) => Asked::Yes,
                Some(true) => Asked::Maybe,
                None => Asked::No,
            },
        });
    }
    all
}

/// The layout that a Liquid template chose while it was rendered, or why gate can't tell.
pub fn layout_of(template: &PlacedPart, rendered: &Rendered) -> Result<Layout, &'static str> {
    let ran = &rendered.layout_tags;
    // Another tag might have run instead of this one, or of none.
    let some_did_not_run = ran.len() < template.layout_tags.len();
    let may_be_another = some_did_not_run && !rendered.undecided_places.is_empty();
    if may_be_another || ran.iter().any(|tag| tag.is_undecided) {
        return Err("an unknown value decides which one it has");
    }
    match &ran[..] {
        [] => Ok(Layout::File(USUAL_LAYOUT.to_string())),
        [tag] => match Layout::of_tag(&tag.markup) {
            Layout::Unknown => Err("its `layout` tag has no plain name"),
            layout => Ok(layout),
        },
        _ => Err("more than one `layout` tag ran"),
    }
}

/// The sections and layouts that some page might have asked for, and none did. With named files,
/// only those that use one.
pub fn never_asked_for(pages: &ThemePages, asked: &[Asked]) -> BTreeSet<String> {
    let with = |is_asked: bool| -> BTreeSet<String> {
        let parts = pages.parts.iter().zip(asked);
        let parts = parts.filter(|(part, _)| part.role == Role::Wanted);
        let parts = parts.filter(|(_, asked)| (**asked != Asked::No) == is_asked);
        parts.map(|(part, _)| part.written_in()).collect()
    };
    &with(false) - &with(true)
}

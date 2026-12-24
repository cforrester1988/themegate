//! Which sections are really on a page. A layout can place one behind a condition, so gate
//! renders all that it might ask for, and the engine says which tags ran.

use crate::core::engine::Rendered;
use crate::core::error::Error;
use crate::core::page::ThemePages;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Yes,
    /// An unknown value decided it.
    Maybe,
    No,
}

/// One answer for each of the pages' parts. `results` are in the same order.
pub fn who_is_asked_for(pages: &ThemePages, results: &[Result<Rendered, Error>]) -> Vec<Asked> {
    let parts = pages.parts.iter();
    parts
        .map(|part| {
            let Some(asked_by) = &part.asked_by else {
                return Asked::Yes;
            };
            // Without an answer the run isn't finished, and shows what it has.
            let Some(Ok(asker)) = results.get(asked_by.part) else {
                return Asked::Yes;
            };
            match asker.asked_for.get(&asked_by.file) {
                Some(false) => Asked::Yes,
                Some(true) => Asked::Maybe,
                None => Asked::No,
            }
        })
        .collect()
}

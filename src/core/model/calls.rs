//! Follows the tags with which one file renders another.

use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::LiquidFile;

/// The files that a call can render, as positions in `files`. That's one, unless
/// its name isn't known.
pub fn called_files(call: &Call, files: &[LiquidFile]) -> Vec<usize> {
    let mut called = Vec::new();
    for (index, file) in files.iter().enumerate() {
        if file.kind == call.kind && call.name.as_ref().is_none_or(|name| *name == file.name) {
            called.push(index);
        }
    }
    called
}

/// Whether the file renders a theme block at a fixed place, such as
/// `{% content_for 'block', type: 'price', id: 'a' %}`, or a snippet does so for it.
pub fn renders_static_blocks(file: &LiquidFile, files: &[LiquidFile]) -> bool {
    let mut seen = Vec::new();
    let mut to_visit = vec![file];
    while let Some(file) = to_visit.pop() {
        if file.can_render_static_blocks {
            return true;
        }
        for call in &file.calls {
            // `{% render block %}` renders an app's block, not one of the snippets.
            // `{% include name %}` can be any snippet.
            let is_followed = call.name.is_some() || call.shares_names;
            if call.kind != FileKind::Snippet || !is_followed {
                continue;
            }
            for index in called_files(call, files) {
                if !seen.contains(&index) {
                    seen.push(index);
                    to_visit.push(&files[index]);
                }
            }
        }
    }
    false
}

/// The files for which `is_wanted` is true, together with those that they `include`, directly
/// or through others. Such files share their names.
pub fn with_included_files(
    is_wanted: impl Fn(&LiquidFile) -> bool,
    files: &[LiquidFile],
) -> Vec<usize> {
    let mut found = Vec::new();
    let mut to_visit = Vec::new();
    for (index, file) in files.iter().enumerate() {
        if is_wanted(file) {
            to_visit.push(index);
        }
    }
    while let Some(index) = to_visit.pop() {
        if found.contains(&index) {
            continue;
        }
        found.push(index);
        for call in &files[index].calls {
            if call.shares_names {
                to_visit.extend(called_files(call, files));
            }
        }
    }
    found
}

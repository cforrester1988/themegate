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
        for call in &file.calls {
            match call.kind {
                FileKind::Block => return true,
                FileKind::Snippet => {
                    for index in called_files(call, files) {
                        if !seen.contains(&index) {
                            seen.push(index);
                            to_visit.push(&files[index]);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    false
}

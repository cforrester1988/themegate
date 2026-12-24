//! Finds the names that Liquid templates set. They're still set when the layout around the
//! template runs, so there they can hold something else than the layout's own code says.

use std::collections::BTreeSet;

use crate::core::model::calls::with_included_files;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::steps::Step;

/// The names that each file can find set by a template, in the same order as the files.
pub fn find_template_names(files: &[LiquidFile]) -> Vec<TemplateNames> {
    let in_layouts = names_set_by_templates(files);
    let mut all = vec![TemplateNames::None; files.len()];
    for index in with_included_files(|file| file.kind == FileKind::Layout, files) {
        all[index] = in_layouts.clone();
    }
    all
}

#[derive(Clone, Debug, PartialEq)]
pub enum TemplateNames {
    /// Nothing of a template reaches the file.
    None,
    Some(BTreeSet<String>),
    /// Code that can't be read or an `include` without a written name can set any name.
    Any,
}

impl TemplateNames {
    pub fn has(&self, name: &str) -> bool {
        match self {
            TemplateNames::None => false,
            TemplateNames::Some(names) => names.contains(name),
            TemplateNames::Any => true,
        }
    }
}

fn names_set_by_templates(files: &[LiquidFile]) -> TemplateNames {
    let mut names = BTreeSet::new();
    let is_template_with_layout =
        |file: &LiquidFile| file.kind == FileKind::Template && !file.has_no_layout;
    for index in with_included_files(is_template_with_layout, files) {
        let file = &files[index];
        let includes_any = |call: &Call| call.shares_names && call.name.is_none();
        // A mistake in the HTML alone still leaves the steps.
        let is_unread = file.syntax_error.is_some() && file.steps.is_empty();
        if is_unread || file.calls.iter().any(includes_any) {
            return TemplateNames::Any;
        }
        names.extend(file.names_in_unread_code.iter().cloned());
        add_names_set(&file.steps, &mut names);
    }
    TemplateNames::Some(names)
}

/// The names of loops, `form` and `paginate` end with their tag, so those aren't among them.
fn add_names_set(steps: &[Step], names: &mut BTreeSet<String>) {
    for step in steps {
        match step {
            Step::Set { name, .. } | Step::Count(name) => {
                names.insert(name.clone());
            }
            Step::Capture { name, body } => {
                names.insert(name.clone());
                add_names_set(body, names);
            }
            Step::Loop(a_loop) => {
                add_names_set(&a_loop.body, names);
                add_names_set(&a_loop.when_empty, names);
            }
            Step::Branches { branches, .. } => {
                for branch in branches {
                    add_names_set(branch, names);
                }
            }
            Step::WithObject { body, .. } => add_names_set(body, names),
            Step::Read(_) | Step::ReadInSnippet(_) | Step::Compare(_) => {}
            Step::Print(_) | Step::LeaveLoop => {}
        }
    }
}

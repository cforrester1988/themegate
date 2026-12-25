//! Finds the names that each snippet can get from the code that renders it, whatever they hold.
//! With `include` that's every name which that code has, not only the arguments.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::typing::context::Context;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;

#[derive(Clone, Default, PartialEq)]
pub struct NamesGiven {
    pub names: BTreeSet<String>,
    /// Whether it can get any other name too: an `include` in a block shares the block's
    /// settings, and its schema can't be read.
    pub can_be_any: bool,
}

/// By the name of the snippet.
pub type NamesBySnippet = BTreeMap<String, NamesGiven>;

impl NamesGiven {
    pub fn has(&self, name: &str) -> bool {
        self.can_be_any || self.names.contains(name)
    }

    fn add(&mut self, more: &NamesGiven) {
        self.names.extend(more.names.iter().cloned());
        self.can_be_any |= more.can_be_any;
    }
}

/// A snippet can pass on what it got, so this goes over the files until nothing changes.
pub fn find_names_given(contexts: &[Context]) -> NamesBySnippet {
    let mut given = NamesBySnippet::new();
    for context in contexts {
        if context.file.kind == FileKind::Snippet {
            given.insert(context.file.name.clone(), NamesGiven::default());
        }
    }
    loop {
        let before = given.clone();
        for context in contexts {
            for call in snippet_calls(context) {
                let mut names = NamesGiven::default();
                if call.shares_names {
                    names = names_shared_by(context, &before);
                }
                for (snippet, given) in &mut given {
                    if call.name.as_ref().is_none_or(|name| name == snippet) {
                        given.add(&names);
                        given.names.extend(names_of_arguments(call, snippet));
                    }
                }
            }
        }
        if given == before {
            return given;
        }
    }
}

pub fn snippet_calls<'a>(context: &Context<'a>) -> impl Iterator<Item = &'a Call> {
    let calls = context.file.calls.iter();
    calls.filter(|call| call.kind == FileKind::Snippet && !call.is_app_block)
}

pub fn names_of_arguments(call: &Call, snippet: &str) -> Vec<String> {
    let mut names = Vec::new();
    for argument in &call.arguments {
        // `{% include kind with product %}`
        let is_called_after_snippet = argument.name.is_empty();
        names.push(if is_called_after_snippet {
            snippet.to_string()
        } else {
            argument.name.clone()
        });
    }
    names
}

/// What a snippet can get from an `include` in this file besides the arguments. The names that a
/// file sets itself are left to `Meanings`, which says that they're shared.
pub fn names_shared_by(context: &Context, given: &NamesBySnippet) -> NamesGiven {
    let mut shared = NamesGiven::default();
    shared
        .names
        .extend(context.meanings.parameter_names().cloned());
    if context.in_setting.is_some() {
        // `Meanings` only knows the files.
        shared.names.extend(context.meanings.names_set().cloned());
    }
    match context.file.kind {
        FileKind::Snippet => {
            if let Some(more) = given.get(&context.file.name) {
                shared.add(more);
            }
        }
        // In its file, a block's settings are variables.
        FileKind::Block => {
            shared.names.insert("content".to_string());
            let scope = Scope::ThemeBlock(context.file.source.path.clone());
            if let Some(defined) = context.settings.defined_in(&scope) {
                let settings = defined.settings().iter();
                shared
                    .names
                    .extend(settings.map(|setting| setting.id.clone()));
                shared.can_be_any = matches!(defined, Defined::Unknown(_));
            }
        }
        FileKind::Layout | FileKind::Template | FileKind::Section => {}
    }
    shared
}

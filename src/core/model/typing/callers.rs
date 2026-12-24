//! Works out what each snippet gets from the files that render it.
//!
//! A snippet can pass on what it was given, so this goes over the files until nothing changes.
//! Every round uses only what the round before found, so the order of the files doesn't matter.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::find_uses;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::passed::Passed;
use crate::core::model::typing::passed::PassedArgument;
use crate::core::model::typing::passed::SnippetCall;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;

/// A snippet that renders itself with `key | append: 'x'` never settles. Horizon and Dawn need
/// fewer than 10.
const MAX_ROUNDS: usize = 30;

/// The calls that one file makes.
struct Caller {
    /// Its position in the list of files.
    file: usize,
    calls: Vec<SnippetCall>,
}

/// What can't be told for some names of a snippet, and why.
type UnknownNames = BTreeMap<String, Reason>;

/// Fills in `passed` for each snippet. Nothing is known about what the `calls_elsewhere` pass:
/// they aren't in one of the files.
pub fn add_passed_values(contexts: &mut [Context], calls_elsewhere: &[Call]) {
    let mut callers = Vec::new();
    for (file, context) in contexts.iter().enumerate() {
        if context.file.calls.iter().any(|call| is_for_snippet(&call)) {
            let calls = find_uses(context).calls;
            callers.push(Caller { file, calls });
        }
    }
    callers.sort_by_key(|caller| &contexts[caller.file].file.source.path);
    let mut unknown = find_unread_calls(contexts, &callers);
    for call in calls_elsewhere.iter().filter(is_for_snippet) {
        for index in snippets_named(call.name.as_deref(), contexts) {
            for argument in &call.arguments {
                unknown[index].insert(argument.name.clone(), Reason::UnclearArgument);
            }
        }
    }
    // So a snippet that renders itself doesn't take its own names for unknown.
    for (index, names) in names_passed(contexts, &callers).into_iter().enumerate() {
        let nothing_yet = names.into_iter().map(|name| (name, Passed::nothing_yet()));
        contexts[index].passed = nothing_yet.collect();
    }

    let mut changed: Vec<usize> = (0..contexts.len()).collect();
    for round in 0.. {
        for caller in &mut callers {
            if changed.contains(&caller.file) {
                caller.calls = find_uses(&contexts[caller.file]).calls;
            }
        }
        changed.clear();
        for index in 0..contexts.len() {
            let passed = passed_to(index, contexts, &callers, &unknown[index]);
            if passed == contexts[index].passed {
                continue;
            }
            if round > MAX_ROUNDS {
                for (name, passed) in &passed {
                    if contexts[index].passed.get(name) != Some(passed) {
                        unknown[index].insert(name.clone(), Reason::FromOtherFile);
                    }
                }
            }
            changed.push(index);
            contexts[index].passed = passed;
        }
        if changed.is_empty() && !add_names_without_value(contexts, &mut unknown) {
            return;
        }
    }
}

/// Nothing gives such a name a value: all files that pass it are waiting for one themselves,
/// or pass `nil`. Returns whether there are any.
fn add_names_without_value(contexts: &[Context], unknown: &mut [UnknownNames]) -> bool {
    let mut has_any = false;
    for (context, unknown) in contexts.iter().zip(unknown) {
        for (name, passed) in &context.passed {
            if passed.its_type.has_no_value() {
                unknown.insert(name.clone(), Reason::FromOtherFile);
                has_any = true;
            }
        }
    }
    has_any
}

fn is_for_snippet(call: &&Call) -> bool {
    call.kind == FileKind::Snippet
}

/// The names that any call gives each file.
fn names_passed(contexts: &[Context], callers: &[Caller]) -> Vec<BTreeSet<String>> {
    let mut names = vec![BTreeSet::new(); contexts.len()];
    for call in callers.iter().flat_map(|caller| &caller.calls) {
        for index in snippets_named(Some(&call.snippet), contexts) {
            let arguments = call.arguments.iter();
            names[index].extend(arguments.map(|argument| argument.name.clone()));
        }
    }
    names
}

/// All snippets when there's no name.
fn snippets_named(name: Option<&str>, contexts: &[Context]) -> Vec<usize> {
    let mut found = Vec::new();
    for (index, context) in contexts.iter().enumerate() {
        let file = context.file;
        if file.kind == FileKind::Snippet && name.is_none_or(|name| *name == file.name) {
            found.push(index);
        }
    }
    found
}

/// For each file, the names that it can get from code that can't be read, or from an `include`
/// that can be of any snippet.
fn find_unread_calls(contexts: &[Context], callers: &[Caller]) -> Vec<UnknownNames> {
    let mut unknown = vec![UnknownNames::new(); contexts.len()];
    for caller in callers {
        let Context { file, meanings, .. } = &contexts[caller.file];
        for call in file.calls.iter().filter(is_for_snippet) {
            let name = call.name.as_deref();
            let all = file.calls.iter().filter(is_for_snippet);
            let all = all.filter(|other| other.name == call.name).count();
            let followed = caller.calls.iter();
            let followed = followed.filter(|other| Some(other.snippet.as_str()) == name);
            // One of them is in code that has no steps, and it can be this one.
            if followed.count() == all {
                continue;
            }
            for index in snippets_named(name, contexts) {
                let mut names: Vec<String> = Vec::new();
                names.extend(call.arguments.iter().map(|argument| argument.name.clone()));
                if call.shares_names {
                    names.extend(meanings.given_names().cloned());
                }
                let names = names.into_iter().map(|name| (name, Reason::UnreadCode));
                unknown[index].extend(names);
            }
        }
    }
    unknown
}

/// What a snippet gets for each name that any call gives it.
fn passed_to(
    index: usize,
    contexts: &[Context],
    callers: &[Caller],
    unknown: &UnknownNames,
) -> BTreeMap<String, Passed> {
    let context = &contexts[index];
    let mut calls = Vec::new();
    for caller in callers {
        for call in &caller.calls {
            if context.file.kind == FileKind::Snippet && call.snippet == context.file.name {
                calls.push(call);
            }
        }
    }
    let mut passed = BTreeMap::new();
    for name in context.passed.keys() {
        passed.insert(name.clone(), passed_by_all(name, &calls));
    }
    for (name, reason) in unknown {
        passed.insert(name.clone(), Passed::unknown(*reason));
    }
    passed
}

fn passed_by_all(name: &str, calls: &[&SnippetCall]) -> Passed {
    let mut all = Passed {
        is_always_given: true,
        ..Passed::nothing_yet()
    };
    let mut types = Vec::new();
    let mut every_text_is_sure = true;
    for call in calls {
        // Two, for `render 'card' with item as product, product: other`.
        let arguments = call.arguments.iter().filter(|one| one.name == name);
        let arguments: Vec<&PassedArgument> = arguments.collect();
        if arguments.is_empty() {
            all.is_left_out = true;
            all.texts = all.texts.or(&Texts::nothing());
        }
        all.is_always_given &= arguments.iter().any(|one| one.is_always_given);
        for argument in arguments {
            let its_type = type_in_snippet(&argument.value.its_type);
            all.texts = all.texts.or(&argument.value.texts);
            if !its_type.has_no_value() {
                all.is_sure |= call.is_sure;
                every_text_is_sure &= call.is_sure;
                let is_first_unknown = its_type.is_unknown() && !types.iter().any(Type::is_unknown);
                if all.argument.is_none() || is_first_unknown {
                    all.argument = Some(argument.place.clone());
                }
            }
            types.push(its_type);
        }
    }
    if !every_text_is_sure {
        all.texts = all.texts.in_branch();
    }
    all.its_type = Type::one_of(types);
    all
}

/// Why the caller doesn't know it says nothing to somebody who reads the snippet, unless it's
/// about a definition.
fn type_in_snippet(its_type: &Type) -> Type {
    match its_type {
        Type::Unknown(reason) if !its_type.has_no_value() && !reason.is_about_definitions() => {
            Type::Unknown(Reason::UnclearArgument)
        }
        _ => its_type.clone(),
    }
}

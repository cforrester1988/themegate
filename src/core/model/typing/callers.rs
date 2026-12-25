//! Works out what each snippet gets from the files that render it.
//!
//! A snippet can pass on what it was given, so this goes over the files until nothing changes.
//! Every round uses only what the round before found, so the order of the files doesn't matter.

use std::collections::BTreeMap;

use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::find_uses;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::passed::Passed;
use crate::core::model::typing::passed::PassedArgument;
use crate::core::model::typing::passed::SnippetCall;
use crate::core::model::typing::with_callers::Followed;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::LiquidFile;

/// A snippet that renders itself with `key | append: 'x'` never settles. Horizon and Dawn need
/// fewer than 10.
const MAX_ROUNDS: usize = 30;

/// What can't be told for some names of a snippet, and why.
type UnknownNames = BTreeMap<String, Reason>;

/// Follows every file by itself, and each snippet also with what other files pass to it, which
/// this fills in as `passed`. `calls_elsewhere` aren't in one of the files, so nothing is known
/// about what they pass. Without them, there can be calls that nobody knows of.
pub fn follow_files(contexts: &mut [Context], calls_elsewhere: Option<&[Call]>) -> Vec<Followed> {
    let mut followed: Vec<Followed> = Vec::new();
    for context in contexts.iter() {
        followed.push(Followed {
            alone: find_uses(context),
            with_callers: None,
        });
    }
    if let Some(calls) = calls_elsewhere {
        add_passed_values(contexts, &mut followed, calls);
    }
    for (followed, context) in followed.iter_mut().zip(contexts.iter()) {
        // Those that render others have been followed already.
        if context.is_rendered && followed.with_callers.is_none() {
            followed.with_callers = Some(find_uses(context));
        }
    }
    followed
}

fn add_passed_values(contexts: &mut [Context], followed: &mut [Followed], elsewhere: &[Call]) {
    let callers = files_that_render_snippets(contexts);
    let mut unknown = find_unread_calls(contexts, &callers, followed);
    add_names_from_elsewhere(contexts, elsewhere, &mut unknown);
    mark_rendered(contexts, &all_calls(&callers, followed), &unknown);
    follow_until_nothing_changes(contexts, followed, &callers, unknown);
}

/// Sorted by path, so the order of the files doesn't matter.
fn files_that_render_snippets(contexts: &[Context]) -> Vec<usize> {
    let mut callers = Vec::new();
    for (file, context) in contexts.iter().enumerate() {
        if context.file.calls.iter().any(|call| is_for_snippet(&call)) {
            callers.push(file);
        }
    }
    callers.sort_by_key(|file| &contexts[*file].file.source.path);
    callers
}

fn add_names_from_elsewhere(
    contexts: &[Context],
    elsewhere: &[Call],
    unknown: &mut [UnknownNames],
) {
    for call in elsewhere.iter().filter(is_for_snippet) {
        for index in snippets_named(call.name.as_deref(), contexts) {
            for argument in &call.arguments {
                unknown[index].insert(argument.name.clone(), Reason::UnclearArgument);
            }
        }
    }
}

/// Also notes which names each snippet gets, so one that renders itself doesn't take its own
/// names for unknown.
fn mark_rendered(contexts: &mut [Context], calls: &[&SnippetCall], unknown: &[UnknownNames]) {
    for call in calls {
        for index in snippets_named(Some(&call.snippet), contexts) {
            contexts[index].is_rendered = true;
            for argument in &call.arguments {
                let name = argument.name.clone();
                contexts[index].passed.insert(name, Passed::nothing_yet());
            }
        }
    }
    for (context, unknown) in contexts.iter_mut().zip(unknown) {
        context.is_rendered |= !unknown.is_empty();
    }
}

/// Following a file is what takes the time, so only those that get something else than in the
/// round before are followed again.
fn follow_until_nothing_changes(
    contexts: &mut [Context],
    followed: &mut [Followed],
    callers: &[usize],
    mut unknown: Vec<UnknownNames>,
) {
    let mut changed: Vec<usize> = (0..contexts.len()).collect();
    changed.retain(|index| contexts[*index].is_rendered);
    for round in 0.. {
        for file in callers {
            if changed.contains(file) {
                followed[*file].with_callers = Some(find_uses(&contexts[*file]));
            }
        }
        let calls = all_calls(callers, followed);
        changed = pass_values(contexts, &calls, &mut unknown, round > MAX_ROUNDS);
        if changed.is_empty() && !add_names_without_value(contexts, &mut unknown) {
            return;
        }
    }
}

/// Gives each file what the calls pass to it, and returns the files for which that changed.
/// With `gives_up`, the names that changed are unknown from the next round on.
fn pass_values(
    contexts: &mut [Context],
    calls: &[&SnippetCall],
    unknown: &mut [UnknownNames],
    gives_up: bool,
) -> Vec<usize> {
    let mut changed = Vec::new();
    for (index, context) in contexts.iter_mut().enumerate() {
        let passed = passed_to(context, calls, &unknown[index]);
        if passed == context.passed {
            continue;
        }
        if gives_up {
            for (name, passed) in &passed {
                if context.passed.get(name) != Some(passed) {
                    unknown[index].insert(name.clone(), Reason::FromOtherFile);
                }
            }
        }
        changed.push(index);
        context.passed = passed;
    }
    changed
}

/// What the callers pass, as far as that's known by now.
fn all_calls<'a>(callers: &[usize], followed: &'a [Followed]) -> Vec<&'a SnippetCall> {
    let callers = callers.iter().map(|file| &followed[*file]);
    callers.flat_map(calls_of).collect()
}

fn calls_of(followed: &Followed) -> &[SnippetCall] {
    let uses = followed.with_callers.as_ref();
    &uses.unwrap_or(&followed.alone).calls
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
fn find_unread_calls(
    contexts: &[Context],
    callers: &[usize],
    followed: &[Followed],
) -> Vec<UnknownNames> {
    let mut unknown = vec![UnknownNames::new(); contexts.len()];
    for caller in callers {
        let Context { file, meanings, .. } = &contexts[*caller];
        for call in file.calls.iter().filter(is_for_snippet) {
            let name = call.name.as_deref();
            // Which of the calls with this name it is isn't known, so it can be this one.
            if !has_unread_call(name, file, &followed[*caller]) {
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

/// Whether the file has a call of this name in code that couldn't be read. The other calls were
/// all found when it was followed.
fn has_unread_call(name: Option<&str>, file: &LiquidFile, followed: &Followed) -> bool {
    let calls = file.calls.iter().filter(is_for_snippet);
    let all = calls.filter(|call| call.name.as_deref() == name).count();
    let calls = calls_of(followed).iter();
    let read = calls.filter(|call| Some(call.snippet.as_str()) == name);
    read.count() != all
}

/// What a snippet gets for each name that any call gives it.
fn passed_to(
    context: &Context,
    calls: &[&SnippetCall],
    unknown: &UnknownNames,
) -> BTreeMap<String, Passed> {
    let mut calls = calls.to_vec();
    calls.retain(|call| call.snippet == context.file.name);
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

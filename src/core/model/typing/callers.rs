//! Works out what each snippet gets from the files, and the code in settings, that render it.
//!
//! A snippet can pass on what it was given, so this goes over the files until nothing changes.
//! Every round uses only what the round before found, so the order of the files doesn't matter.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::find_uses;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::names_given::find_names_given;
use crate::core::model::typing::names_given::names_of_arguments;
use crate::core::model::typing::names_given::names_shared_by;
use crate::core::model::typing::names_given::snippet_calls;
use crate::core::model::typing::passed::Passed;
use crate::core::model::typing::passed::PassedArgument;
use crate::core::model::typing::passed::SnippetCall;
use crate::core::model::typing::unclear_arguments::is_unclear;
use crate::core::model::typing::with_callers::Followed;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;

/// A snippet that renders itself with `key | append: 'x'` never settles. Horizon and Dawn need
/// fewer than 10.
const MAX_ROUNDS: usize = 30;

/// What a snippet gets from calls that can't be followed: code that Shopify's parser left as
/// text, and `{% include name %}`, which can be of any snippet.
#[derive(Clone, Default)]
struct NotFollowed {
    /// The names that nothing is known about, and why.
    unknown: BTreeMap<String, Reason>,
    /// Whether nothing is known about any name, because such a call can pass all of them.
    passes_any_name: bool,
    /// Whether such a call can leave out all other names.
    leaves_names_out: bool,
}

/// Follows every file by itself, and each snippet also with what other code passes to it, which
/// this fills in as `passed`. The `contexts` are those of the files and of the code in settings.
/// Unless `knows_all_callers`, there can be calls that nobody knows of, so nothing is passed.
pub fn follow_files(contexts: &mut [Context], knows_all_callers: bool) -> Vec<Followed> {
    let names_given = Rc::new(find_names_given(contexts));
    for context in contexts.iter_mut() {
        context.names_given = Rc::clone(&names_given);
    }
    let mut followed: Vec<Followed> = Vec::new();
    for context in contexts.iter() {
        followed.push(Followed {
            alone: find_uses(context),
            with_callers: None,
        });
    }
    if knows_all_callers {
        add_passed_values(contexts, &mut followed);
    }
    for (followed, context) in followed.iter_mut().zip(contexts.iter()) {
        // Those that render others have been followed already.
        if context.is_rendered && followed.with_callers.is_none() {
            followed.with_callers = Some(find_uses(context));
        }
    }
    followed
}

fn add_passed_values(contexts: &mut [Context], followed: &mut [Followed]) {
    let callers = files_that_render_snippets(contexts);
    let not_followed = find_calls_not_followed(contexts, &callers);
    mark_rendered(contexts, &all_calls(&callers, followed), &not_followed);
    follow_until_nothing_changes(contexts, followed, &callers, not_followed);
}

/// Sorted by path, so the order of the files doesn't matter.
fn files_that_render_snippets(contexts: &[Context]) -> Vec<usize> {
    let mut callers = Vec::new();
    for (file, context) in contexts.iter().enumerate() {
        if snippet_calls(context).next().is_some() {
            callers.push(file);
        }
    }
    callers.sort_by_key(|file| &contexts[*file].file.source.path);
    callers
}

/// Also notes which names each snippet gets, so one that renders itself doesn't take its own
/// names for unknown.
fn mark_rendered(contexts: &mut [Context], calls: &[&SnippetCall], not_followed: &[NotFollowed]) {
    for call in calls {
        for index in snippets_named(Some(&call.snippet), contexts) {
            contexts[index].is_rendered = true;
            for argument in &call.arguments {
                let name = argument.name.clone();
                contexts[index].passed.insert(name, Passed::nothing_yet());
            }
        }
    }
    for (context, not_followed) in contexts.iter_mut().zip(not_followed) {
        context.is_rendered |= !not_followed.unknown.is_empty();
    }
}

/// Following a file is what takes the time, so only those that get something else than in the
/// round before are followed again.
fn follow_until_nothing_changes(
    contexts: &mut [Context],
    followed: &mut [Followed],
    callers: &[usize],
    mut not_followed: Vec<NotFollowed>,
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
        changed = pass_values(contexts, &calls, &mut not_followed, round > MAX_ROUNDS);
        if changed.is_empty() && !add_names_without_value(contexts, &mut not_followed) {
            return;
        }
    }
}

/// Gives each file what the calls pass to it, and returns the files for which that changed.
/// With `gives_up`, the names that changed are unknown from the next round on.
fn pass_values(
    contexts: &mut [Context],
    calls: &[&SnippetCall],
    not_followed: &mut [NotFollowed],
    gives_up: bool,
) -> Vec<usize> {
    let mut changed = Vec::new();
    for (index, context) in contexts.iter_mut().enumerate() {
        let passed = passed_to(context, calls, &not_followed[index]);
        if passed == context.passed {
            continue;
        }
        if gives_up {
            for (name, passed) in &passed {
                if context.passed.get(name) != Some(passed) {
                    let unknown = &mut not_followed[index].unknown;
                    unknown.insert(name.clone(), Reason::FromOtherFile);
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
fn add_names_without_value(contexts: &[Context], not_followed: &mut [NotFollowed]) -> bool {
    let mut has_any = false;
    for (context, not_followed) in contexts.iter().zip(not_followed) {
        for (name, passed) in &context.passed {
            if passed.its_type.has_no_value() {
                let unknown = &mut not_followed.unknown;
                unknown.insert(name.clone(), Reason::FromOtherFile);
                has_any = true;
            }
        }
    }
    has_any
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

/// For each file, what it can get from such calls.
fn find_calls_not_followed(contexts: &[Context], callers: &[usize]) -> Vec<NotFollowed> {
    let mut found = vec![NotFollowed::default(); contexts.len()];
    for caller in callers {
        let context = &contexts[*caller];
        for call in snippet_calls(context) {
            if call.name.is_some() && !call.is_unread {
                continue;
            }
            for index in snippets_named(call.name.as_deref(), contexts) {
                let mut names = names_of_arguments(call, &contexts[index].file.name);
                if call.shares_names {
                    let shared = names_shared_by(context, &context.names_given);
                    names.extend(shared.names);
                    found[index].passes_any_name |= shared.can_be_any;
                }
                let names = names.into_iter().map(|name| (name, Reason::UnreadCode));
                found[index].unknown.extend(names);
                found[index].leaves_names_out |= call.is_unread || call.shares_names;
            }
        }
    }
    found
}

/// What a snippet gets for each name that any call gives it.
fn passed_to(
    context: &Context,
    calls: &[&SnippetCall],
    not_followed: &NotFollowed,
) -> BTreeMap<String, Passed> {
    let mut calls = calls.to_vec();
    calls.retain(|call| call.snippet == context.file.name);
    let mut passed = BTreeMap::new();
    for name in context.passed.keys() {
        let by_all = if not_followed.passes_any_name {
            Passed::unknown(Reason::UnreadCode)
        } else {
            passed_by_all(name, &calls, not_followed.leaves_names_out)
        };
        passed.insert(name.clone(), by_all);
    }
    for (name, reason) in &not_followed.unknown {
        passed.insert(name.clone(), Passed::unknown(*reason));
    }
    passed
}

/// `is_left_out` is whether a call that can't be followed may leave the name out.
fn passed_by_all(name: &str, calls: &[&SnippetCall], is_left_out: bool) -> Passed {
    let mut all = Passed {
        is_left_out,
        is_always_given: !is_left_out,
        ..Passed::nothing_yet()
    };
    let mut types = Vec::new();
    let mut texts = Vec::new();
    let mut every_text_is_sure = true;
    for call in calls {
        // Two, for `render 'card' with item as product, product: other`.
        let arguments = call.arguments.iter().filter(|one| one.name == name);
        let arguments: Vec<&PassedArgument> = arguments.collect();
        all.is_left_out |= arguments.is_empty();
        all.is_always_given &= arguments.iter().any(|one| one.is_always_given);
        for argument in arguments {
            let its_type = type_in_snippet(&argument.value.its_type);
            texts.push(argument.value.texts.clone());
            if !its_type.has_no_value() {
                all.is_sure |= call.is_sure;
                every_text_is_sure &= call.is_sure;
                let is_first_unclear = is_unclear(&its_type) && !types.iter().any(is_unclear);
                if all.argument.is_none() || is_first_unclear {
                    all.argument = Some(argument.place.clone());
                }
            }
            types.extend(its_type.possible().to_vec());
        }
    }
    if all.is_left_out {
        texts.push(Texts::nothing());
    }
    // In a fixed order, or two snippets that render each other would swap theirs in every round.
    types.sort();
    texts.sort();
    all.its_type = Type::one_of(types);
    for texts in texts {
        all.texts = all.texts.or(&texts);
    }
    if !every_text_is_sure {
        all.texts = all.texts.in_branch();
    }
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

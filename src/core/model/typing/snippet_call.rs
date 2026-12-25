//! Works out what one `{% render %}` or `{% include %}` passes to its snippet.

use crate::core::model::typing::context::Context;
use crate::core::model::typing::known_names::Value;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::passed::PassedArgument;
use crate::core::model::typing::passed::SnippetCall;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::report::Place;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::render_tag::Argument;
use crate::core::shopify::render_tag::Passes;
use crate::core::shopify::render_tag::RenderTag;

/// Nothing when it isn't written out which snippet it is. `value_of` gives what's known here of
/// something in the code.
pub fn snippet_call(
    tag: &RenderTag,
    context: &Context,
    value_of: &impl Fn(&Expression) -> Value,
) -> Option<SnippetCall> {
    let snippet = tag.snippet.clone()?;
    let source = &context.file.source;
    let place = source.place(tag.span.start, tag.span.end);
    let mut arguments = Vec::new();
    for argument in &tag.arguments {
        let value = value_passed(argument, tag.is_in_snippet, value_of);
        let place = source.place(argument.span.start, argument.span.end);
        arguments.push(passed_argument(
            &argument.name,
            value,
            place.clone(),
            context,
        ));
        if argument.passes == Passes::EachItem {
            let forloop = Value::of_type(Type::object("forloop"));
            arguments.push(passed_argument("forloop", forloop, place, context));
        }
    }
    if tag.shares_names && !tag.is_in_snippet {
        // What the file sets itself is left to `Meanings`, which says that it's shared.
        let given = context.meanings.given_names().map(String::as_str);
        let mut written = tag.arguments.iter();
        let has_with = written.any(|argument| argument.passes == Passes::ValueOrEachItem);
        for name in given.chain(["forloop", &snippet]) {
            if arguments.iter().any(|argument| argument.name == name) {
                continue;
            }
            let value = value_of(&Expression::Lookup(Lookup {
                variable: name.to_string(),
                keys: Vec::new(),
            }));
            // `include 'card'` does the same as `include 'card' with card`.
            let value = if name == snippet && !has_with {
                itself_or_item(value)
            } else {
                value
            };
            arguments.push(passed_argument(name, value, place.clone(), context));
        }
    }

    let mut depends_on_others = false;
    let mut is_sure = true;
    for argument in &arguments {
        let basis = &argument.value.basis;
        depends_on_others |= !basis.parameters.is_empty();
        is_sure &= basis.is_sure;
    }
    Some(SnippetCall {
        snippet,
        is_sure: is_sure || !depends_on_others,
        arguments,
    })
}

fn value_passed(
    argument: &Argument,
    is_in_snippet: bool,
    value_of: &impl Fn(&Expression) -> Value,
) -> Value {
    if is_in_snippet && !argument.value.variables().is_empty() {
        return Value::of_type(Type::Unknown(Reason::InlineSnippet));
    }
    let value = value_of(&argument.value);
    match argument.passes {
        Passes::TheValue => value,
        Passes::EachItem => Value {
            its_type: value.its_type.passed_item(),
            texts: value.texts.item(true),
            ..value
        },
        Passes::ValueOrEachItem => itself_or_item(value),
    }
}

fn itself_or_item(value: Value) -> Value {
    Value {
        its_type: value.its_type.itself_or_item(),
        texts: Texts::unknown(),
        ..value
    }
}

fn passed_argument(name: &str, value: Value, place: Place, context: &Context) -> PassedArgument {
    let has_value = !value.its_type.has_no_value();
    PassedArgument {
        name: name.to_string(),
        is_always_given: has_value && context.always_gets(&value.basis.parameters),
        value,
        place,
    }
}

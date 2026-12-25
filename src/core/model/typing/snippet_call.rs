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
    let mut arguments = Vec::new();
    for argument in &arguments_that_count(tag, &snippet, context) {
        let value = value_passed(argument, tag.is_in_snippet, value_of);
        let place = context.place(argument.span.start, argument.span.end);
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

    let mut depends_on_others = false;
    let mut is_sure = true;
    let with_value = arguments
        .iter()
        .filter(|argument| !argument.value.its_type.has_no_value());
    for argument in with_value {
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

/// With `include` that's also every name that the snippet gets from anybody, because this file
/// can have it too. Whatever it has here is what the snippet gets, or nothing.
///
/// The last thing that `include 'card'` sets is the name after `with`. Without a `with` that's
/// `card`, from the variable of this file with the same name. So another argument with that name
/// is lost, even when the variable has no value.
fn arguments_that_count(tag: &RenderTag, snippet: &str, context: &Context) -> Vec<Argument> {
    let mut arguments = tag.arguments.clone();
    if !tag.shares_names {
        return arguments;
    }
    let mut written = arguments.iter();
    let with = written.find(|argument| argument.passes == Passes::ValueOrEachItem);
    let set_last = with.cloned().unwrap_or_else(|| Argument {
        name: snippet.to_string(),
        value: variable(snippet),
        passes: Passes::ValueOrEachItem,
        span: tag.span,
    });
    arguments.retain(|argument| argument.name != set_last.name);
    arguments.push(set_last);
    let given = context.names_given.get(snippet);
    let given = given.into_iter().flat_map(|given| &given.names);
    for name in given.map(String::as_str).chain(["forloop"]) {
        if arguments.iter().all(|argument| argument.name != name) {
            arguments.push(Argument {
                name: name.to_string(),
                value: variable(name),
                passes: Passes::TheValue,
                span: tag.span,
            });
        }
    }
    arguments
}

fn variable(name: &str) -> Expression {
    Expression::Lookup(Lookup {
        variable: name.to_string(),
        keys: Vec::new(),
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
        Passes::ValueOrEachItem => Value {
            its_type: value.its_type.itself_or_item(),
            texts: Texts::unknown(),
            ..value
        },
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

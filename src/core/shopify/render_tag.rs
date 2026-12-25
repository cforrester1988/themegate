//! Reads what `{% render %}` and `{% include %}` pass to a snippet.

use theme_check::ast::LiquidTag;
use theme_check::ast::Markup;
use theme_check::ast::Node;
use theme_check::ast::RenderMarkup;
use theme_check::ast::Span;

use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::to_expression;

#[derive(Debug)]
pub struct RenderTag {
    /// Nothing when it isn't written out, as in `{% include name %}`.
    pub snippet: Option<String>,
    pub arguments: Vec<Argument>,
    /// `{% include %}` runs the snippet as if its code stood here, so all names are shared.
    pub shares_names: bool,
    /// Whether it's inside `{% snippet %}`, where names mean something else.
    pub is_in_snippet: bool,
    pub span: Span,
}

/// `product: item`, and `with item as product`.
#[derive(Clone, Debug)]
pub struct Argument {
    pub name: String,
    pub value: Expression,
    pub passes: Passes,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Passes {
    TheValue,
    /// `render 'card' for products`: the snippet runs once for each item, with a `forloop`.
    EachItem,
    /// `include 'card' with products`: the same when Liquid takes the value for a list.
    ValueOrEachItem,
}

/// Nothing for another tag, and for a `render` that the parser couldn't read.
pub fn read_render_tag(tag: &LiquidTag, is_in_snippet: bool) -> Option<RenderTag> {
    let shares_names = match tag.name.as_ref() {
        "include" => true,
        "render" => false,
        _ => return None,
    };
    let markup = match &tag.markup {
        Markup::Node(markup) => match markup.as_ref() {
            Node::RenderMarkup(markup) => Some(markup),
            _ => None,
        },
        _ => None,
    };
    let Some(markup) = markup else {
        // It still shares its names, whatever it includes.
        return shares_names.then(|| RenderTag {
            snippet: None,
            arguments: Vec::new(),
            shares_names,
            is_in_snippet,
            span: tag.start_tag,
        });
    };
    let snippet = match markup.snippet.as_ref() {
        Node::String(name) => Some(name.value.to_string()),
        _ => None,
    };
    Some(RenderTag {
        arguments: arguments_of(markup, snippet.as_deref(), shares_names),
        snippet,
        shares_names,
        is_in_snippet,
        span: tag.start_tag,
    })
}

fn arguments_of(markup: &RenderMarkup, snippet: Option<&str>, shares_names: bool) -> Vec<Argument> {
    let mut arguments = Vec::new();
    for argument in &markup.args {
        arguments.push(Argument {
            name: argument.name.to_string(),
            value: to_expression(&argument.value),
            passes: Passes::TheValue,
            span: argument.value.span(),
        });
    }
    if let Some(variable) = &markup.variable {
        // Without `as`, the name is that of the snippet.
        let alias = markup.alias.as_ref().map(|alias| alias.value.to_string());
        let name = alias.or_else(|| snippet.map(str::to_string));
        arguments.push(Argument {
            name: name.unwrap_or_default(),
            value: to_expression(&variable.name),
            passes: match variable.kind {
                _ if shares_names => Passes::ValueOrEachItem,
                "for" => Passes::EachItem,
                _ => Passes::TheValue,
            },
            span: variable.name.span(),
        });
    }
    arguments
}

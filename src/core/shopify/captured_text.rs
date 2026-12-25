//! Reads a `{% capture %}` that only holds text and `{{ output }}` as a list of its parts.

use theme_check::ast::LiquidTag;
use theme_check::ast::LiquidVariableOutput;
use theme_check::ast::Markup;
use theme_check::ast::Node;

use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::variable_to_expression;

/// Nothing when there's anything else in it, such as another tag. `text` is the whole file.
///
/// The text is taken from the file and not from the parser's nodes, because those don't have
/// the spaces around it.
pub fn captured_parts(capture: &LiquidTag, text: &str) -> Option<Vec<Expression>> {
    let end_tag = capture.end_tag?;
    // Inside `{% liquid %}` nothing between the tags is printed.
    if !text.get(capture.start_tag.start..)?.starts_with("{%") {
        return None;
    }
    let mut outputs: Vec<&LiquidVariableOutput> = Vec::new();
    for child in capture.children.as_deref().unwrap_or(&[]) {
        match child {
            Node::TextNode(_) => {}
            Node::LiquidVariableOutput(output) => outputs.push(output),
            _ => return None,
        }
    }

    let mut parts = Vec::new();
    let mut position = capture.start_tag.end;
    let mut is_trimmed = capture.trim_end;
    for output in outputs {
        let before = text.get(position..output.span.start)?;
        parts.push(printed_text(before, is_trimmed, output.trim_start));
        parts.push(output_expression(output)?);
        position = output.span.end;
        is_trimmed = output.trim_end;
    }
    let last = text.get(position..end_tag.start)?;
    let is_end_trimmed = capture.end_trim_start == Some(true);
    parts.push(printed_text(last, is_trimmed, is_end_trimmed));
    Some(parts)
}

/// A dash in the tag before or after it, as in `{%- endcapture %}`, takes away the spaces there.
fn printed_text(mut text: &str, trim_start: bool, trim_end: bool) -> Expression {
    if trim_start {
        text = text.trim_start();
    }
    if trim_end {
        text = text.trim_end();
    }
    Expression::Text(text.to_string())
}

fn output_expression(output: &LiquidVariableOutput) -> Option<Expression> {
    match &output.markup {
        Markup::Node(markup) => match markup.as_ref() {
            Node::LiquidVariable(variable) => Some(variable_to_expression(variable)),
            _ => None,
        },
        _ => None,
    }
}

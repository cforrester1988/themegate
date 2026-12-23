//! Turns what stands to the right of an `assign`, or after `in`, into plain data.

use theme_check::ast::LiquidFilter;
use theme_check::ast::LiquidVariable;
use theme_check::ast::Node;

use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::liquid_file::to_lookup;

#[derive(Debug)]
pub enum Expression {
    Text,
    Number,
    Boolean,
    /// `nil`, and also `blank` and `empty`: they stand for no value, though Liquid
    /// stores an empty text.
    Nothing,
    /// `(1..5)`
    Range,
    Lookup(Lookup),
    Filtered {
        value: Box<Expression>,
        filters: Vec<Filter>,
    },
}

#[derive(Debug)]
pub struct Filter {
    pub name: String,
    /// The first argument that has no name, such as `'x'` in `default: 'x', allow_false: true`.
    pub argument: Option<Expression>,
}

pub fn variable_to_expression(variable: &LiquidVariable) -> Expression {
    let value = to_expression(&variable.expression);
    if variable.filters.is_empty() {
        return value;
    }
    Expression::Filtered {
        value: Box::new(value),
        filters: variable.filters.iter().map(to_filter).collect(),
    }
}

pub fn to_expression(node: &Node) -> Expression {
    match node {
        Node::String(_) => Expression::Text,
        Node::Number(_) => Expression::Number,
        Node::LiquidLiteral(literal) if matches!(literal.keyword, "true" | "false") => {
            Expression::Boolean
        }
        Node::Range(_) => Expression::Range,
        Node::VariableLookup(lookup) => Expression::Lookup(to_lookup(lookup)),
        // Conditions, such as `a == b`.
        Node::BooleanExpression(_) => Expression::Boolean,
        _ => Expression::Nothing,
    }
}

fn to_filter(filter: &LiquidFilter) -> Filter {
    let mut arguments = filter.args.iter();
    let argument = arguments.find(|argument| !matches!(argument, Node::NamedArgument(_)));
    Filter {
        name: filter.name.to_string(),
        argument: argument.map(to_expression),
    }
}

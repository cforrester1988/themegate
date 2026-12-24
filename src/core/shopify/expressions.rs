//! Turns what stands to the right of an `assign`, or after `in`, into plain data.

use theme_check::ast::LiquidFilter;
use theme_check::ast::LiquidVariable;
use theme_check::ast::Node;

use crate::core::shopify::liquid_file::Key;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::liquid_file::to_lookup;

#[derive(Clone, Debug)]
pub enum Expression {
    /// Without its quotes.
    Text(String),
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

#[derive(Clone, Debug)]
pub struct Filter {
    pub name: String,
    /// The first argument that has no name, such as `'x'` in `default: 'x', allow_false: true`.
    pub argument: Option<Expression>,
    /// What comes after it, and every argument with a name.
    pub other_arguments: Vec<Expression>,
    /// Whether it's `append: ''` or `prepend: ''`. Themes write that to get an empty text for
    /// `nil`, and any other text stays as it is.
    pub adds_nothing: bool,
}

impl Expression {
    /// Every variable that it reads, those in brackets and in filters too.
    pub fn variables(&self) -> Vec<String> {
        match self {
            Expression::Lookup(lookup) => variables_in(&lookup.variable, &lookup.keys),
            Expression::Filtered { value, filters } => {
                let mut variables = value.variables();
                for filter in filters {
                    let arguments = filter.argument.iter().chain(&filter.other_arguments);
                    variables.extend(arguments.flat_map(Expression::variables));
                }
                variables
            }
            Expression::Text(_) | Expression::Number | Expression::Boolean => Vec::new(),
            Expression::Nothing | Expression::Range => Vec::new(),
        }
    }
}

/// The variable itself and those in the brackets of its keys.
pub fn variables_in(variable: &str, keys: &[Key]) -> Vec<String> {
    let mut variables = vec![variable.to_string()];
    for lookup in keys.iter().filter_map(|key| key.variable.as_ref()) {
        variables.extend(variables_in(&lookup.variable, &lookup.keys));
    }
    variables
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
        Node::String(text) => Expression::Text(text.value.to_string()),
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
    let mut argument = None;
    let mut other_arguments = Vec::new();
    for node in &filter.args {
        match node {
            Node::NamedArgument(named) => other_arguments.push(to_expression(&named.value)),
            _ if argument.is_none() => argument = Some(node),
            _ => other_arguments.push(to_expression(node)),
        }
    }
    let is_empty_text = matches!(argument, Some(Node::String(text)) if text.value.is_empty());
    Filter {
        name: filter.name.to_string(),
        argument: argument.map(to_expression),
        other_arguments,
        adds_nothing: matches!(filter.name.as_ref(), "append" | "prepend") && is_empty_text,
    }
}

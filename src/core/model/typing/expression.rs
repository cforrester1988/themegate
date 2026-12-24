//! Works out the type of an expression: a text, a variable with properties, or either
//! with filters.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `inferType`.

use crate::core::objects::list::ObjectList;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::Filter;
use crate::core::shopify::liquid_file::Lookup;

/// `type_of_lookup` gives the type of a variable with its properties.
pub fn type_of(
    expression: &Expression,
    type_of_lookup: &impl Fn(&Lookup) -> Type,
    objects: &ObjectList,
) -> Type {
    match expression {
        Expression::Text => Type::Text,
        Expression::Number => Type::Number,
        Expression::Boolean => Type::Boolean,
        Expression::Nothing => Type::Nothing,
        Expression::Range => Type::list_of(Type::Number),
        Expression::Lookup(lookup) => type_of_lookup(lookup),
        Expression::Filtered { value, filters } => {
            let mut result = type_of(value, type_of_lookup, objects);
            for filter in filters {
                let argument = filter.argument.as_ref();
                let argument = argument.map(|argument| type_of(argument, type_of_lookup, objects));
                result = apply(filter, &result, argument, objects);
            }
            result
        }
    }
}

/// Keeps in mind which metafield a value comes from, and that it may have changed.
fn apply(filter: &Filter, value: &Type, argument: Option<Type>, objects: &ObjectList) -> Type {
    let plain = value.without_origin();
    if filter.adds_nothing && plain == Type::Text {
        return value.clone();
    }
    let result = result_of(filter, plain, argument, objects);
    match value.field() {
        Some(field) => Type::value_of(field, result.without_origin(), true),
        None => result,
    }
}

/// The type of what a filter makes from a value. Most filters always give the same type.
fn result_of(filter: &Filter, value: Type, argument: Option<Type>, objects: &ObjectList) -> Type {
    match filter.name.as_str() {
        // Shopify's code takes the type of the fallback only.
        "default" => Type::one_of(vec![value, argument.unwrap_or(Type::Nothing)]),
        // It cuts a part out of a text or a list. Shopify's list only has the text.
        "slice" => match value {
            Type::Text | Type::List(_) => value,
            Type::Unknown(_) => value,
            _ => Type::Unknown(Reason::NoTypeInList),
        },
        name => objects.result_of_filter(name),
    }
}

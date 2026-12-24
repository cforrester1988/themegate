//! Works out the type of an expression: a text, a variable with properties, or either
//! with filters.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `inferType`.

use crate::core::objects::list::ObjectList;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Origin;
use crate::core::objects::types::Type;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::Filter;
use crate::core::shopify::liquid_file::Lookup;

/// They leave items out of a list or put them in another order.
const FILTERS_THAT_KEEP_ITEMS: [&str; 8] = [
    "compact",
    "reject",
    "reverse",
    "slice",
    "sort",
    "sort_natural",
    "uniq",
    "where",
];
/// They give one of the items.
const FILTERS_THAT_TAKE_AN_ITEM: [&str; 3] = ["find", "first", "last"];

/// `type_of_lookup` gives the type of a variable with its properties.
pub fn type_of(
    expression: &Expression,
    type_of_lookup: &impl Fn(&Lookup) -> Type,
    objects: &ObjectList,
) -> Type {
    match expression {
        Expression::Text(_) => Type::Text,
        Expression::Number => Type::Number,
        Expression::Boolean => Type::Boolean,
        Expression::Nothing => Type::Nothing,
        Expression::Range => Type::list_of(Type::Number),
        Expression::Lookup(lookup) => type_of_lookup(lookup),
        Expression::Filtered { value, filters } => {
            let mut result = type_of(value, type_of_lookup, objects);
            let type_of_part = |part: &Expression| type_of(part, type_of_lookup, objects);
            for filter in filters {
                let argument = filter.argument.as_ref().map(type_of_part);
                let mut others = filter.other_arguments.iter().map(type_of_part);
                let others_have_metafield = others.any(|other| other.is_from_metafield());
                result = apply(filter, &result, argument, others_have_metafield, objects);
            }
            result
        }
    }
}

/// Keeps in mind that something from a metafield went into the result, as the value or as in
/// `replace: 'X', product.metafields.custom.unit.value`.
fn apply(
    filter: &Filter,
    value: &Type,
    argument: Option<Type>,
    others_have_metafield: bool,
    objects: &ObjectList,
) -> Type {
    let name = filter.name.as_str();
    if FILTERS_THAT_KEEP_ITEMS.contains(&name)
        && let Some(list) = plain_list(value)
    {
        return list;
    }
    if FILTERS_THAT_TAKE_AN_ITEM.contains(&name)
        && let Some(list) = plain_list(value)
    {
        return list.item();
    }
    let plain = value.without_origin();
    if filter.adds_nothing && plain == Type::Text {
        return value.clone();
    }
    let is_from_metafield = value.is_from_metafield()
        || argument.as_ref().is_some_and(Type::is_from_metafield)
        || others_have_metafield;
    let argument = argument.map(|argument| argument.without_origin());
    let result = result_of(filter, plain, argument, objects);
    if is_from_metafield {
        result.with_origin(&Origin::Changed)
    } else {
        result
    }
}

/// The type of what a filter makes from a value. Most filters always give the same type.
fn result_of(filter: &Filter, value: Type, argument: Option<Type>, objects: &ObjectList) -> Type {
    match filter.name.as_str() {
        // Shopify's code takes the type of the fallback only.
        "default" => Type::one_of(vec![value, argument.unwrap_or(Type::Nothing)]),
        // It can also cut a part out of a list, and Shopify's list only has the text.
        "slice" => match value {
            Type::Text | Type::Unknown(_) => value,
            _ => Type::Unknown(Reason::NoTypeInList),
        },
        name => objects.result_of_filter(name),
    }
}

/// What a filter makes of a list when the items stay as they are: a list that can't be read by
/// handle any more. Nothing when the value may be something else.
fn plain_list(value: &Type) -> Option<Type> {
    match value {
        Type::List(item) | Type::ListByHandle(item) | Type::References(item) => {
            Some(Type::List(item.clone()))
        }
        Type::ValueOf(stored) => Some(plain_list(&stored.holds)?.with_origin(&stored.origin)),
        Type::OneOf(types) => {
            let lists: Option<Vec<Type>> = types.iter().map(plain_list).collect();
            Some(Type::one_of(lists?))
        }
        _ => None,
    }
}

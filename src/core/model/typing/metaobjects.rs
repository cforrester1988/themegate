//! Answers what is read from metaobjects: from all of them, from a list of references, or a
//! field from one entry.
//!
//! Shopify's code has one type for every entry and doesn't look at definitions.

use crate::core::model::definitions::Answer;
use crate::core::model::definitions::Definitions;
use crate::core::model::definitions::belongs_to_an_app;
use crate::core::model::definitions::is_standard_metaobject;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::metafields::defined_metafield;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::FieldName;
use crate::core::objects::types::Type;

/// What `metaobjects.author` or `closest.metaobject.author` is about: an entry of that type.
/// `name` is nothing when it isn't written out, as in `metaobjects[type]`.
pub fn entry_of_type(name: Option<&str>) -> Type {
    match name {
        Some(name) => Type::Metaobject(name.to_string()),
        None => Type::UnclearMetaobject(Reason::ComputedName),
    }
}

/// What `metaobjects.author.jane` or `metaobjects.author.values` is, when `entry` is what each
/// of the entries is. `name` is nothing when it isn't written out.
pub fn property_of_entries(entry: &Type, name: Option<&str>) -> Property {
    match name {
        Some("values") => Property::Exists(Type::list_of(entry.clone())),
        Some("values_count") => Property::Exists(Type::Number),
        // Shopify doesn't say whether these are handles here.
        Some("size" | "first" | "last") => Property::Unknown(Reason::Undocumented),
        // Any other name is a handle.
        _ => Property::Exists(entry.clone()),
    }
}

/// `system` or a field. An undefined type or field is unknown and not missing, because
/// `UndefinedMetaobject` reports it and the other checks shouldn't.
pub fn property_of_metaobject(metaobject: &str, name: &str, context: &Context) -> Property {
    if name == "system" {
        return system(context);
    }
    if let Some(reason) = why_type_is_unknown(metaobject, context.definitions) {
        return Property::Unknown(reason);
    }
    match context.definitions.metaobject_field(metaobject, name) {
        Answer::Defined(definition) => {
            let name = FieldName::MetaobjectField {
                metaobject: metaobject.to_string(),
                field: name.to_string(),
            };
            Property::Exists(defined_metafield(name, &definition))
        }
        Answer::NotDefined | Answer::NotInReducedFile => {
            Property::Unknown(Reason::NoMetaobjectField)
        }
        Answer::Conflict => Property::Unknown(Reason::ConflictingDefinitions),
        Answer::NotRead => Property::Unknown(Reason::MetaobjectNotRead),
    }
}

/// The same for an entry whose type isn't known.
pub fn property_of_unclear(reason: Reason, name: &str, context: &Context) -> Property {
    if name == "system" {
        return system(context);
    }
    Property::Unknown(reason)
}

fn system(context: &Context) -> Property {
    context.objects.property("metaobject", "system")
}

/// Nothing when the type is defined.
pub fn why_type_is_unknown(metaobject: &str, definitions: &Definitions) -> Option<Reason> {
    if definitions.has_metaobject(metaobject) {
        None
    } else if !definitions.files_covering_metaobject(metaobject).is_empty() {
        Some(Reason::NoMetaobjectType)
    } else if belongs_to_an_app(metaobject) {
        Some(Reason::AppDefinition)
    } else if is_standard_metaobject(metaobject) {
        Some(Reason::StandardMetaobject)
    } else {
        Some(Reason::MetaobjectNotRead)
    }
}

/// Shopify documents that a list of references has a `count` and can be looped over. An item
/// that is read in another way can only be one of the same references.
/// <https://shopify.dev/docs/api/liquid/objects/metafield#metafield-determining-the-length-of-a-list-metafield>
pub fn property_of_references(item: &Type, name: Option<&str>) -> Property {
    match name {
        None | Some("first" | "last") => Property::Exists(item.clone()),
        Some("count") => Property::Exists(Type::Number),
        Some(_) => Property::Unknown(Reason::Undocumented),
    }
}

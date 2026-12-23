//! Shopify's list of objects and filters, with our corrections, ready to look things up in.
//!
//! From Shopify's TypeSystem.ts at 2c67a54 (packages/theme-language-server-common/src of
//! Shopify/theme-tools): `docsetEntryReturnType` and `globalVariables`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::core::objects::corrections::Corrections;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::shopify::docset::Docset;
use crate::core::shopify::docset::read_docset;
use crate::core::shopify::type_names::TypeName;

/// What these hold is defined in each store, so only a store's definitions can tell
/// what's missing from them.
const DEFINED_IN_STORE: [&str; 5] = [
    "metafield",
    "metafield_namespace",
    "metafields",
    "metaobject",
    "metaobjects",
];

/// The answer to "what is `product.title`?"
#[derive(Clone, Debug, PartialEq)]
pub enum Property {
    /// It exists. Its type can still be unknown.
    Exists(Type),
    /// It's known what the owner is, and that has no such property.
    Missing,
    /// It isn't known what the owner is, or which properties that has.
    Unknown(Reason),
}

pub struct ObjectList {
    pub(super) objects: BTreeMap<String, Object>,
    pub(super) filters: BTreeMap<String, Type>,
}

pub(super) struct Object {
    pub(super) properties: BTreeMap<String, Type>,
    /// What a variable with the object's name holds. For `collections` that's a list.
    variable: Type,
    /// Whether every file has that variable, though it can be empty on some pages.
    is_in_every_file: bool,
}

/// An object, a property or a filter, as Shopify's files describe it.
#[derive(Deserialize)]
struct Entry {
    name: String,
    #[serde(default)]
    properties: Vec<Entry>,
    #[serde(default)]
    return_type: Vec<ReturnType>,
    access: Option<Access>,
}

#[derive(Deserialize)]
struct ReturnType {
    #[serde(rename = "type")]
    name: String,
    /// For a list, what its items are, such as `product` or `article | page`.
    #[serde(default)]
    array_value: String,
}

#[derive(Deserialize)]
struct Access {
    global: bool,
    /// The templates on whose pages the variable has a value.
    template: Vec<String>,
}

impl ObjectList {
    /// `folder` is the one with Shopify's `objects.json` and `filters.json`.
    pub fn read(folder: &Path) -> Result<ObjectList, String> {
        let mut list = ObjectList::without_corrections(read_docset(folder)?)?;
        Corrections::read()?.apply(&mut list);
        Ok(list)
    }

    pub fn without_corrections(docset: Docset) -> Result<ObjectList, String> {
        let mut objects = BTreeMap::new();
        for entry in to_entries(docset.objects)? {
            objects.insert(entry.name.clone(), to_object(entry));
        }
        let filters = to_entries(docset.filters)?.into_iter();
        Ok(ObjectList {
            objects,
            filters: filters
                .map(|filter| (filter.name, to_type(&filter.return_type)))
                .collect(),
        })
    }

    pub fn has(&self, object: &str) -> bool {
        self.objects.contains_key(object)
    }

    pub fn property(&self, object: &str, property: &str) -> Property {
        let known = self.objects.get(object);
        if let Some(known) = known
            && let Some(property) = known.properties.get(property)
        {
            return Property::Exists(property.clone());
        }
        if DEFINED_IN_STORE.contains(&object) {
            return Property::Unknown(Reason::StoreDefinition);
        }
        match known {
            Some(known) if known.properties.is_empty() => {
                Property::Unknown(Reason::NoPropertiesInList)
            }
            // `form_errors` is an object and a list of texts at once.
            Some(known)
                if matches!(known.variable, Type::List(_))
                    && matches!(property, "first" | "last" | "size") =>
            {
                Property::Unknown(Reason::NoTypeInList)
            }
            Some(_) => Property::Missing,
            None => Property::Unknown(Reason::NoPropertiesInList),
        }
    }

    /// What a variable holds that Shopify gives to every file.
    pub fn variable_in_every_file(&self, name: &str) -> Option<Type> {
        let object = self.objects.get(name)?;
        object.is_in_every_file.then(|| object.variable.clone())
    }

    /// What a variable holds that Shopify gives only to some files, such as `section`.
    pub fn variable_in_some_files(&self, name: &str) -> Option<Type> {
        self.objects.get(name).map(|object| object.variable.clone())
    }

    pub fn result_of_filter(&self, filter: &str) -> Type {
        let result = self.filters.get(filter).cloned();
        result.unwrap_or(Type::Unknown(Reason::NoTypeInList))
    }
}

/// The type with this name in Shopify's list.
pub fn named_type(name: &str) -> Type {
    match name {
        "string" => Type::Text,
        "number" => Type::Number,
        "boolean" => Type::Boolean,
        "" | "untyped" => Type::Unknown(Reason::NoTypeInList),
        _ => Type::object(name),
    }
}

pub fn written_type(written: &TypeName) -> Type {
    match written {
        TypeName::FixedTexts => Type::Text,
        TypeName::Single(name) => named_type(name),
        TypeName::ListOf(name) => Type::list_of(named_type(name)),
    }
}

fn to_entries(values: Vec<Value>) -> Result<Vec<Entry>, String> {
    let entries: Result<Vec<Entry>, _> = values.into_iter().map(serde_json::from_value).collect();
    entries.map_err(|error| format!("Shopify's object list isn't as gate expects: {error}"))
}

fn to_object(entry: Entry) -> Object {
    let is_global = entry.access.as_ref().is_none_or(|access| access.global);
    let has_template = entry
        .access
        .as_ref()
        .is_some_and(|access| !access.template.is_empty());
    let variable = if entry.return_type.is_empty() {
        Type::Object(entry.name)
    } else {
        to_type(&entry.return_type)
    };
    let properties = entry.properties.into_iter();
    Object {
        properties: properties
            .map(|property| (property.name, to_type(&property.return_type)))
            .collect(),
        variable: match variable {
            // Such as `collections`, which holds all collections of the store.
            Type::List(item) if is_global => Type::ListByHandle(item),
            other => other,
        },
        is_in_every_file: is_global || has_template,
    }
}

/// Shopify gives several types where the value can be any of them. For a text that's
/// one entry for each text it can be.
fn to_type(returned: &[ReturnType]) -> Type {
    if returned.is_empty() {
        return Type::Unknown(Reason::NoTypeInList);
    }
    let types = returned.iter().map(|one| {
        if one.name == "array" {
            let items = one.array_value.split('|');
            let items = items.map(|item| named_type(item.trim()));
            Type::list_of(Type::one_of(items.collect()))
        } else {
            named_type(&one.name)
        }
    });
    Type::one_of(types.collect())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::ObjectList;
    use super::Property;
    use crate::core::objects::reason::Reason;
    use crate::core::objects::types::Type;

    fn reference_list() -> ObjectList {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data");
        ObjectList::read(&folder).unwrap()
    }

    #[test]
    fn a_property_exists_is_missing_or_is_not_known() {
        let list = reference_list();
        for (object, property, expected) in [
            ("product", "title", Property::Exists(Type::Text)),
            ("product", "titel", Property::Missing),
            // The entry is there, without a type.
            (
                "product",
                "options_by_name",
                Property::Exists(Type::Unknown(Reason::NoTypeInList)),
            ),
            (
                "content_for_header",
                "x",
                Property::Unknown(Reason::NoPropertiesInList),
            ),
            ("wrong", "x", Property::Unknown(Reason::NoPropertiesInList)),
            (
                "metaobject",
                "price",
                Property::Unknown(Reason::StoreDefinition),
            ),
            (
                "form_errors",
                "size",
                Property::Unknown(Reason::NoTypeInList),
            ),
        ] {
            let found = list.property(object, property);
            assert_eq!(found, expected, "{object}.{property}");
        }
    }

    #[test]
    fn several_types_in_the_list_stay_apart_only_when_they_differ() {
        let list = reference_list();
        // One text for each kind of media.
        let one = list.property("media", "media_type");
        assert_eq!(one, Property::Exists(Type::Text));
        // Shopify's list has "untyped" beside the real types.
        let unclear = list.property("link", "object");
        let unknown = Type::Unknown(Reason::NoTypeInList);
        assert_eq!(unclear, Property::Exists(unknown));
        // `media` stands for an image, a model or a video, each with other properties.
        let sources = Property::Exists(Type::OneOf(vec![
            Type::list_of(Type::object("model_source")),
            Type::list_of(Type::object("video_source")),
        ]));
        assert_eq!(list.property("media", "sources"), sources);
    }

    #[test]
    fn filters_have_their_other_names_too() {
        let list = reference_list();
        assert_eq!(list.result_of_filter("t"), Type::Text);
        assert_eq!(list.result_of_filter("times"), Type::Number);
        for without_type in ["first", "weight", "wrong"] {
            let unknown = Type::Unknown(Reason::NoTypeInList);
            assert_eq!(list.result_of_filter(without_type), unknown);
        }
    }
}

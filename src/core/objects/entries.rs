//! Turns the entries of Shopify's `objects.json` and `filters.json` into types.
//!
//! From Shopify's TypeSystem.ts at 2c67a54 (packages/theme-language-server-common/src of
//! Shopify/theme-tools): `docsetEntryReturnType` and `globalVariables`.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;

use crate::core::objects::list::Object;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;

/// An object, a property or a filter.
#[derive(Deserialize)]
pub struct Entry {
    pub name: String,
    #[serde(default)]
    properties: Vec<Entry>,
    /// Several where the value can be any of them. For a text that's one entry for each
    /// text it can be.
    #[serde(default)]
    return_type: Vec<ReturnType>,
    /// Only objects have it, and not all of them.
    #[serde(default)]
    access: Access,
}

#[derive(Deserialize)]
struct ReturnType {
    #[serde(rename = "type")]
    name: String,
    /// For a list, what its items are, such as `product` or `article | page`.
    #[serde(default)]
    array_value: String,
}

/// Which files have a variable with the object's name.
#[derive(Deserialize)]
struct Access {
    global: bool,
    /// The templates on whose pages the variable has a value.
    template: Vec<String>,
}

impl Default for Access {
    /// Shopify's code takes an object that doesn't say it for one that every file has.
    fn default() -> Access {
        Access {
            global: true,
            template: Vec::new(),
        }
    }
}

pub fn to_entries(values: Vec<Value>) -> Result<Vec<Entry>, String> {
    let entries: Result<Vec<Entry>, _> = values.into_iter().map(serde_json::from_value).collect();
    entries.map_err(|error| format!("it has another form than gate knows: {error}"))
}

impl Entry {
    pub fn into_object(self) -> Object {
        let variable = if self.return_type.is_empty() {
            Type::from_name(&self.name)
        } else {
            match self.result() {
                // Such as `collections`, which holds all collections of the store.
                Type::List(item) if self.access.global => Type::ListByHandle(item),
                other => other,
            }
        };
        let properties = self.properties.into_iter();
        Object {
            properties: properties
                .map(|property| (property.name.clone(), property.result()))
                .collect(),
            doubtful: BTreeSet::new(),
            is_incomplete: false,
            variable,
            is_in_every_file: self.access.global || !self.access.template.is_empty(),
        }
    }

    /// What the property holds or the filter gives.
    pub fn result(&self) -> Type {
        if self.return_type.is_empty() {
            return Type::Unknown(Reason::NoTypeInList);
        }
        Type::one_of(self.return_type.iter().map(ReturnType::to_type).collect())
    }
}

impl ReturnType {
    fn to_type(&self) -> Type {
        if self.name != "array" {
            return Type::from_name(&self.name);
        }
        let items = self.array_value.split('|');
        let items = items.map(|item| Type::from_name(item.trim()));
        Type::list_of(Type::one_of(items.collect()))
    }
}

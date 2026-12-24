//! Gives each object in the data its type, and reports a property that the type doesn't
//! have or an object that isn't there.

use std::collections::BTreeSet;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use super::DataMistake;
use super::reference;
use crate::core::objects::list::ObjectList;
use crate::core::objects::list::Property;
use crate::core::objects::types::Type;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonProperty;
use crate::core::shopify::json_text::JsonValue;

const TYPE: &str = "$type";
const HANDLE: &str = "$handle";

pub struct TypedValues<'a> {
    path: &'a str,
    list: &'a ObjectList,
    /// Every object in the data, such as `product/linen-shirt`.
    known: &'a BTreeSet<String>,
    mistakes: &'a mut Vec<DataMistake>,
}

impl<'a> TypedValues<'a> {
    pub fn new(
        path: &'a str,
        list: &'a ObjectList,
        known: &'a BTreeSet<String>,
        mistakes: &'a mut Vec<DataMistake>,
    ) -> TypedValues<'a> {
        TypedValues {
            path,
            list,
            known,
            mistakes,
        }
    }

    pub fn report(&mut self, line: usize, message: String) {
        self.mistakes.push(DataMistake {
            path: self.path.to_string(),
            line,
            message,
        });
    }

    /// `expected` is what Shopify's list says about the place of this value. After a
    /// mistake the result has no meaning, because the data isn't used then.
    pub fn read(&mut self, value: &JsonValue, expected: &Type) -> Value {
        match &value.content {
            JsonContent::Null => Value::Null,
            JsonContent::Boolean(value) => json!(value),
            JsonContent::Number(number) => json!(number),
            JsonContent::Text(text) => json!(text),
            JsonContent::List(items) => {
                let expected = match expected {
                    Type::List(item) | Type::ListByHandle(item) => (**item).clone(),
                    other => other.clone(),
                };
                items
                    .iter()
                    .map(|item| self.read(item, &expected))
                    .collect()
            }
            JsonContent::Object(properties) => self.read_object(value.line, properties, expected),
        }
    }

    fn read_object(&mut self, line: usize, properties: &[JsonProperty], expected: &Type) -> Value {
        let written = text_of(properties, TYPE);
        let type_name = match (&written, expected) {
            (Some(name), _) => name.clone(),
            (None, Type::Object(name)) => name.clone(),
            _ => {
                let message = format!(
                    "Shopify's list doesn't say what this object is. Add it as `{TYPE}`, such as \"product\""
                );
                self.report(line, message);
                return Value::Null;
            }
        };
        if !self.list.has(&type_name) {
            self.report(line, format!("Shopify has no object `{type_name}`"));
            return Value::Null;
        }
        if let Some(handle) = text_of(properties, HANDLE) {
            return self.read_reference(line, properties, &format!("{type_name}/{handle}"));
        }

        let mut typed = Map::new();
        typed.insert(TYPE.to_string(), json!(type_name));
        for JsonProperty { name, line, value } in properties {
            if name == TYPE {
                continue;
            }
            let expected = match self.list.property(&type_name, name) {
                Property::Exists(expected) => expected,
                Property::Unknown(reason) => Type::Unknown(reason),
                Property::Missing => {
                    self.report(*line, format!("`{type_name}` has no property `{name}`"));
                    continue;
                }
            };
            let value = self.read(value, &expected);
            typed.insert(name.clone(), value);
        }
        Value::Object(typed)
    }

    fn read_reference(&mut self, line: usize, properties: &[JsonProperty], id: &str) -> Value {
        let is_other = |property: &&JsonProperty| ![TYPE, HANDLE].contains(&&*property.name);
        if let Some(other) = properties.iter().find(is_other) {
            let message = format!(
                "`{}` can't stand beside `{HANDLE}`, which takes the other object as it is",
                other.name
            );
            self.report(other.line, message);
        }
        if !self.known.contains(id) {
            self.report(line, format!("the data has no `{id}`"));
        }
        reference(id)
    }
}

fn text_of(properties: &[JsonProperty], name: &str) -> Option<String> {
    let property = properties.iter().find(|property| property.name == name)?;
    match &property.value.content {
        JsonContent::Text(text) => Some(text.clone()),
        _ => None,
    }
}

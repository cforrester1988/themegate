//! Gives each object in the data its type, and reports what doesn't fit Shopify's list: a
//! property that the type doesn't have, a value of another type, or an object that isn't
//! there. Otherwise a render would blame the theme for it.

use std::collections::BTreeSet;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use super::DataMistake;
use super::copies::COPY_OF;
use super::reference;
use super::worked_out::CHANGED;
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
    /// Note in each object which properties the data gives (worked_out.rs).
    pub marks_changes: bool,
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
            marks_changes: false,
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
        if !can_be(&value.content, expected) {
            let (expected, found) = (describe(expected), describe_content(&value.content));
            self.report(
                value.line,
                format!("this has to be {expected}, not {found}"),
            );
            return Value::Null;
        }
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
        for name in [TYPE, HANDLE] {
            if let Some(property) = property(properties, name)
                && !matches!(property.value.content, JsonContent::Text(_))
            {
                self.report(property.line, format!("`{name}` has to be a text"));
                return Value::Null;
            }
        }
        let written = property(properties, TYPE).and_then(text_of);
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
        if !fits(&type_name, expected) {
            let expected = describe(expected);
            self.report(
                line,
                format!("this has to be {expected}, not `{type_name}`"),
            );
            return Value::Null;
        }
        if let Some(property) = property(properties, HANDLE)
            && let Some(handle) = text_of(property)
        {
            let id = format!("{type_name}/{handle}");
            if !self.known.contains(&id) {
                self.report(property.line, format!("the data has no `{id}`"));
            }
            let mut changes = self.read_properties(properties, &type_name);
            if changes.is_empty() {
                return reference(&id);
            }
            changes.insert(COPY_OF.to_string(), json!(id));
            return Value::Object(changes);
        }

        let mut typed = self.read_properties(properties, &type_name);
        typed.insert(TYPE.to_string(), json!(type_name));
        Value::Object(typed)
    }

    /// Without those that say which object it is.
    fn read_properties(
        &mut self,
        properties: &[JsonProperty],
        type_name: &str,
    ) -> Map<String, Value> {
        let mut typed = Map::new();
        for JsonProperty { name, line, value } in properties {
            if [TYPE, HANDLE].contains(&name.as_str()) {
                continue;
            }
            let expected = match self.list.property(type_name, name) {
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
        if self.marks_changes && !typed.is_empty() {
            let names: Vec<&String> = typed.keys().collect();
            typed.insert(CHANGED.to_string(), json!(names));
        }
        typed
    }
}

fn property<'a>(properties: &'a [JsonProperty], name: &str) -> Option<&'a JsonProperty> {
    properties.iter().find(|property| property.name == name)
}

fn text_of(property: &JsonProperty) -> Option<String> {
    match &property.value.content {
        JsonContent::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// Whether a value of this kind can stand where Shopify's list has `expected`. Which object
/// it is comes later, in `fits`.
fn can_be(content: &JsonContent, expected: &Type) -> bool {
    match (content, expected) {
        // Anything in Liquid can be without a value.
        (JsonContent::Null, _) => true,
        (_, Type::OneOf(types)) => types.iter().any(|one_type| can_be(content, one_type)),
        (_, Type::Text) => matches!(content, JsonContent::Text(_)),
        (_, Type::Number) => matches!(content, JsonContent::Number(_)),
        (_, Type::Boolean) => matches!(content, JsonContent::Boolean(_)),
        (_, Type::List(_) | Type::ListByHandle(_)) => matches!(content, JsonContent::List(_)),
        // The tags of most products are texts. Shopify's list has an object for those that
        // know how many products have them.
        (JsonContent::Text(_), Type::Object(name)) if name == "tag" => true,
        (_, Type::Object(_)) => matches!(content, JsonContent::Object(_)),
        _ => true,
    }
}

/// Whether an object of the type `name` can stand where Shopify's list has `expected`.
fn fits(name: &str, expected: &Type) -> bool {
    match expected {
        Type::Object(expected) if expected == "media" => {
            ["media", "image", "video", "external_video", "model"].contains(&name)
        }
        Type::Object(expected) => expected == name,
        Type::OneOf(types) => types.iter().any(|one_type| fits(name, one_type)),
        Type::Text | Type::Number | Type::Boolean => false,
        Type::List(_) | Type::ListByHandle(_) => false,
        _ => true,
    }
}

fn describe(expected: &Type) -> String {
    match expected {
        Type::Text => "a text".to_string(),
        Type::Number => "a number".to_string(),
        Type::Boolean => "true or false".to_string(),
        Type::List(_) | Type::ListByHandle(_) => "a list".to_string(),
        Type::Object(name) => format!("an object of the type `{name}`"),
        Type::OneOf(types) => {
            let types: Vec<String> = types.iter().map(describe).collect();
            types.join(" or ")
        }
        _ => "another value".to_string(),
    }
}

fn describe_content(content: &JsonContent) -> &str {
    match content {
        JsonContent::Null => "null",
        JsonContent::Boolean(_) => "true or false",
        JsonContent::Number(_) => "a number",
        JsonContent::Text(_) => "a text",
        JsonContent::List(_) => "a list",
        JsonContent::Object(_) => "an object",
    }
}

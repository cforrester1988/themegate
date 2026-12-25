//! The data of a store that pages are rendered with. It's written in JSON files, each of
//! which holds objects by kind and handle:
//!
//! ```json
//! {
//!   "product": {
//!     "linen-shirt": { "title": "Linen shirt", "collections": [{ "$handle": "summer" }] }
//!   },
//!   "collection": { "summer": { "title": "Summer" } },
//!   "globals": { "shop": { "name": "Sample shop" } }
//! }
//! ```
//!
//! An object has the properties of Shopify's list, and a property's own type comes from
//! there too. `$handle` refers to another object, and properties beside it change a copy of that
//! one, as in `{ "$handle": "linen-shirt", "available": false }`. `$type` says what an object is
//! where the list doesn't. `globals` are the variables that every file can read.

mod copies;
pub mod sample;
mod stand_ins;
mod typed_values;

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt;

use serde::Serialize;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::objects::list::ObjectList;
use crate::core::objects::list::PropertyNames;
use crate::core::objects::types::Type;
use crate::core::shopify::json_text::JsonContent;
use crate::core::shopify::json_text::JsonProperty;
use crate::core::shopify::json_text::read_json;
use crate::core::shopify::source_text::SourceText;
use copies::COPY_OF;
use copies::Copies;
use copies::CopyOfItself;
use typed_values::TypedValues;

/// The name under which a file has the variables for every file.
const GLOBALS: &str = "globals";

/// The data in the form that theme_data.rb reads.
#[derive(Serialize)]
pub struct Store {
    /// Which properties each type of object has.
    types: BTreeMap<String, PropertyNames>,
    /// By kind and handle, such as `product/linen-shirt`.
    objects: BTreeMap<String, Value>,
    /// The same for objects that only the real store has. `collections` and the like leave
    /// them out.
    stand_ins: BTreeMap<String, Value>,
    globals: Map<String, Value>,
    /// The variables that aren't a mistake when they have no value here.
    global_names: Vec<String>,
}

/// Something in a data file that can't be right.
#[derive(Debug, PartialEq)]
pub struct DataMistake {
    pub path: String,
    pub line: usize,
    pub message: String,
}

impl fmt::Display for DataMistake {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}:{}: {}", self.path, self.line, self.message)
    }
}

/// One object or variable, as a file has it.
struct Entry {
    path: String,
    /// `GLOBALS` for a variable.
    kind: String,
    property: JsonProperty,
}

impl Store {
    /// A store without data and without Shopify's list, for Liquid on its own.
    pub fn empty() -> Store {
        Store {
            types: BTreeMap::new(),
            objects: BTreeMap::new(),
            stand_ins: BTreeMap::new(),
            globals: Map::new(),
            global_names: Vec::new(),
        }
    }

    pub fn read(files: &[SourceText], list: &ObjectList) -> Result<Store, Vec<DataMistake>> {
        let mut mistakes = Vec::new();
        let mut entries = Vec::new();
        for file in files {
            match entries_in(file) {
                Ok(found) => entries.extend(found),
                Err(mistake) => mistakes.push(mistake),
            }
        }

        let known = entries.iter().filter(|entry| entry.kind != GLOBALS);
        let known: BTreeSet<String> = known.map(Entry::id).collect();
        let mut store = Store {
            types: list.all_property_names(),
            objects: BTreeMap::new(),
            stand_ins: BTreeMap::new(),
            globals: lists_of_everything(list),
            global_names: names_without_mistake(list),
        };
        for entry in &entries {
            let mut values = TypedValues::new(&entry.path, list, &known, &mut mistakes);
            store.add(entry, list, &mut values);
        }
        mistakes.extend(store.make_copies(&entries));
        if mistakes.is_empty() {
            Ok(store)
        } else {
            Err(mistakes)
        }
    }

    fn add(&mut self, entry: &Entry, list: &ObjectList, values: &mut TypedValues) {
        let JsonProperty { name, line, value } = &entry.property;
        if entry.kind == GLOBALS {
            let Some(expected) = list.variable_in_some_files(name) else {
                values.report(*line, format!("Shopify has no variable `{name}`"));
                return;
            };
            let value = values.read(value, &expected);
            self.globals.insert(name.clone(), value);
            return;
        }

        let mut object = values.read(value, &Type::object(&entry.kind));
        // `{ "$handle": "linen-shirt" }` alone makes a copy here, with a handle of its own.
        if let Some(original) = object.get("$object") {
            object = json!({ COPY_OF: original });
        }
        let has_handle = list.property_names(&entry.kind).contains(&"handle");
        if let Value::Object(properties) = &mut object
            && has_handle
            && !properties.contains_key("handle")
        {
            properties.insert("handle".to_string(), json!(name));
        }
        if self.objects.insert(entry.id(), object).is_some() {
            values.report(*line, format!("there is another {} `{name}`", entry.kind));
        }
    }

    /// Gives back what would need a copy of itself.
    fn make_copies(&mut self, entries: &[Entry]) -> Vec<DataMistake> {
        let written = self.objects.clone();
        let mut mistakes = Vec::new();
        for entry in entries {
            let mut copies = Copies::of(&written);
            let id = entry.id();
            let name = &entry.property.name;
            let (place, value) = match self.globals.get_mut(name) {
                Some(global) if entry.kind == GLOBALS => {
                    let value = copies.finish(global);
                    (Some(global), value)
                }
                _ => (self.objects.get_mut(&id), copies.object(&id)),
            };
            match (place, value) {
                (Some(place), Ok(value)) => *place = value,
                (_, Err(CopyOfItself(original))) => mistakes.push(DataMistake {
                    path: entry.path.clone(),
                    line: entry.property.line,
                    message: format!("`{original}` would need a copy of itself"),
                }),
                // Its mistake was reported already.
                (None, _) => {}
            }
        }
        mistakes
    }

    /// A variable that every file can read, such as `request`.
    pub fn global(&self, name: &str) -> Option<&Value> {
        self.globals.get(name)
    }

    /// Makes this the only language of the shop, as when a merchant writes in it. What isn't
    /// known about it, such as its name, is left out and so unknown.
    pub fn set_language(&mut self, language: &str) {
        let places = [
            ("request", "locale"),
            ("localization", "language"),
            ("localization", "available_languages"),
            ("shop", "published_locales"),
        ];
        for (object, property) in places {
            let Some(written) = self
                .globals
                .get_mut(object)
                .and_then(|one| one.get_mut(property))
            else {
                continue;
            };
            let first = written.get(0).unwrap_or(written);
            if first["iso_code"] == language {
                continue;
            }
            let locale = json!({
                "$type": first["$type"], "iso_code": language, "primary": true, "root_url": "/",
            });
            *written = if written.is_array() {
                json!([locale])
            } else {
                locale
            };
        }
    }

    /// That of the pages. Nothing when the data doesn't say it.
    pub fn language(&self) -> Option<&str> {
        self.globals.get("request")?["locale"]["iso_code"].as_str()
    }

    /// Adds an object that belongs to the theme and not to the store, such as a color scheme.
    pub fn add_object(&mut self, id: String, object: Value) {
        self.objects.insert(id, object);
    }

    /// The value to pass to a render for one of the store's objects. Nothing when the
    /// store doesn't have it.
    pub fn object(&self, kind: &str, handle: &str) -> Option<Value> {
        let id = format!("{kind}/{handle}");
        self.objects.contains_key(&id).then(|| reference(&id))
    }
}

impl Entry {
    fn id(&self) -> String {
        format!("{}/{}", self.kind, self.property.name)
    }
}

/// `id` has the kind and the handle, such as `product/linen-shirt`.
pub fn reference(id: &str) -> Value {
    json!({ "$object": id })
}

/// The variables that Shopify gives to every file. `section` and `block` aren't there in a
/// layout, but a snippet can't tell where it's rendered from.
fn names_without_mistake(list: &ObjectList) -> Vec<String> {
    let global = list.variables_in_every_file().into_keys();
    global
        .chain(["section", "block"])
        .map(str::to_string)
        .collect()
}

/// Variables such as `collections`, which have every object of their kind.
fn lists_of_everything(list: &ObjectList) -> Map<String, Value> {
    let mut variables = Map::new();
    for (name, holds) in list.variables_in_every_file() {
        if let Type::ListByHandle(item) = holds
            && let Type::Object(kind) = &**item
        {
            variables.insert(name.to_string(), json!({ "$all": kind }));
        }
    }
    variables
}

fn entries_in(file: &SourceText) -> Result<Vec<Entry>, DataMistake> {
    let mistake = |line, message: &str| DataMistake {
        path: file.path.clone(),
        line,
        message: message.to_string(),
    };
    // Some editors put an invisible mark at the start. The spaces have its length.
    let text = match file.text.strip_prefix('\u{feff}') {
        Some(rest) => format!("   {rest}"),
        None => file.text.to_string(),
    };
    let root = read_json(&SourceText::new(&file.path, text))
        .map_err(|(line, message)| mistake(line, &message))?;
    let JsonContent::Object(kinds) = root.content else {
        return Err(mistake(root.line, "the file has to be an object of kinds"));
    };
    let mut entries = Vec::new();
    for kind in kinds {
        let JsonContent::Object(objects) = kind.value.content else {
            let message = format!("`{}` has to hold objects by handle", kind.name);
            return Err(mistake(kind.line, &message));
        };
        entries.extend(objects.into_iter().map(|property| Entry {
            path: file.path.clone(),
            kind: kind.name.clone(),
            property,
        }));
    }
    Ok(entries)
}

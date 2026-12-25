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
mod languages;
pub mod own_data;
pub mod sample;
mod stand_ins;
mod typed_values;
mod worked_out;
mod worked_out_product;
#[cfg(test)]
mod worked_out_tests;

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
use worked_out::work_out;
use worked_out::work_out_cart;

/// The name under which a file has the variables for every file.
const GLOBALS: &str = "globals";

/// The sample store has these for a page that shows no object. Each page sets its own.
const OF_THE_PAGE: [&str; 8] = [
    "canonical_url",
    "current_page",
    "current_tags",
    "handle",
    "page_description",
    "page_image",
    "page_title",
    "template",
];

/// The data in the form that theme_data.rb reads.
#[derive(Clone, Serialize)]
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
    #[serde(skip)]
    listed_languages: Vec<String>,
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
            listed_languages: Vec::new(),
        }
    }

    pub fn read(files: &[SourceText], list: &ObjectList) -> Result<Store, Vec<DataMistake>> {
        let mut store = Store {
            types: list.all_property_names(),
            globals: lists_of_everything(list),
            global_names: names_without_mistake(list),
            ..Store::empty()
        };
        store.add_files(files, list, false)?;
        Ok(store)
    }

    /// Adds the data of a theme. An object that's there already keeps every property that the
    /// files don't name.
    pub fn add_own_data(
        &mut self,
        files: &[SourceText],
        list: &ObjectList,
    ) -> Result<(), Vec<DataMistake>> {
        self.add_files(files, list, true)
    }

    /// After a mistake, the store can't be used.
    fn add_files(
        &mut self,
        files: &[SourceText],
        list: &ObjectList,
        are_own: bool,
    ) -> Result<(), Vec<DataMistake>> {
        let mut mistakes = Vec::new();
        let mut entries = Vec::new();
        for file in files {
            match entries_in(file) {
                Ok(found) => entries.extend(found),
                Err(mistake) => mistakes.push(mistake),
            }
        }

        let new = entries.iter().filter(|entry| entry.kind != GLOBALS);
        let new = new.map(Entry::id);
        let before: BTreeSet<String> = self.objects.keys().cloned().collect();
        let known: BTreeSet<String> = new.chain(self.objects.keys().cloned()).collect();
        let mut done = BTreeSet::new();
        for entry in &entries {
            let mut values = TypedValues::new(&entry.path, list, &known, &mut mistakes);
            values.marks_changes = are_own;
            let JsonProperty { name, line, .. } = &entry.property;
            if !done.insert(entry.id()) {
                let kind = if entry.kind == GLOBALS {
                    "variable"
                } else {
                    &entry.kind
                };
                values.report(*line, format!("there is another {kind} `{name}`"));
            } else if entry.kind == GLOBALS {
                self.add_global(entry, list, &mut values, are_own);
            } else {
                self.add_object_of_file(entry, list, &mut values);
            }
        }
        mistakes.extend(self.make_copies(&entries));
        if are_own {
            work_out(self, |id| !before.contains(id));
            mistakes.extend(self.read_languages(&entries));
        }
        if mistakes.is_empty() {
            Ok(())
        } else {
            Err(mistakes)
        }
    }

    fn add_global(
        &mut self,
        entry: &Entry,
        list: &ObjectList,
        values: &mut TypedValues,
        is_own: bool,
    ) {
        let JsonProperty { name, line, value } = &entry.property;
        let Some(expected) = list.variable_in_some_files(name) else {
            values.report(*line, format!("Shopify has no variable `{name}`"));
            return;
        };
        if is_own && !self.can_be_changed(name) {
            let message = format!(
                "`{name}` can't be set for all pages. An object of the store stands under its \
                 kind, as in {{ \"product\": {{ \"linen-shirt\": {{}} }} }}"
            );
            values.report(*line, message);
            return;
        }
        // Only a value that may be missing, such as `customer`, is nothing in the sample store.
        let is_needed = self.globals.get(name).is_some_and(|value| !value.is_null());
        if is_own && is_needed && matches!(value.content, JsonContent::Null) {
            values.report(
                *line,
                format!("`{name}` is there in every shop, so it can't be null"),
            );
            return;
        }
        let value = values.read(value, &expected);
        put_over(
            self.globals.entry(name.clone()).or_insert(Value::Null),
            value,
        );
    }

    /// A theme can set the variables that the sample store has, but not a list of everything,
    /// such as `collections`, nor what depends on the page.
    fn can_be_changed(&self, variable: &str) -> bool {
        let value = self.globals.get(variable);
        value.is_some_and(|value| value.get("$all").is_none()) && !OF_THE_PAGE.contains(&variable)
    }

    fn add_object_of_file(&mut self, entry: &Entry, list: &ObjectList, values: &mut TypedValues) {
        let JsonProperty { name, line, value } = &entry.property;
        if matches!(value.content, JsonContent::Null) {
            let kind = &entry.kind;
            values.report(
                *line,
                format!("the {kind} `{name}` has to be an object, not null"),
            );
            return;
        }
        let mut object = values.read(&entry.property.value, &Type::object(&entry.kind));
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
        put_over(self.objects.entry(entry.id()).or_default(), object);
    }

    /// Gives back what would need a copy of itself.
    fn make_copies(&mut self, entries: &[Entry]) -> Vec<DataMistake> {
        let written = self.objects.clone();
        let mut mistakes = Vec::new();
        for entry in entries {
            let mut copies = Copies::of(&written);
            let made = if entry.kind == GLOBALS {
                self.make_copies_in_global(&entry.property.name, &mut copies)
            } else {
                self.make_copies_in_object(entry.id(), &mut copies)
            };
            if let Err(CopyOfItself(original)) = made {
                mistakes.push(DataMistake {
                    path: entry.path.clone(),
                    line: entry.property.line,
                    message: format!("`{original}` would need a copy of itself"),
                });
            }
        }
        mistakes
    }

    fn make_copies_in_global(
        &mut self,
        name: &str,
        copies: &mut Copies,
    ) -> Result<(), CopyOfItself> {
        // One that isn't there was a mistake, which was reported already.
        if let Some(global) = self.globals.get_mut(name) {
            *global = copies.finish(global)?;
        }
        Ok(())
    }

    fn make_copies_in_object(
        &mut self,
        id: String,
        copies: &mut Copies,
    ) -> Result<(), CopyOfItself> {
        let object = copies.object(&id)?;
        self.objects.insert(id, object);
        Ok(())
    }

    /// A variable that every file can read, such as `request`.
    pub fn global(&self, name: &str) -> Option<&Value> {
        self.globals.get(name)
    }

    /// Adds an object that belongs to the theme and not to the store, such as a color scheme.
    pub fn add_object(&mut self, id: String, object: Value) {
        self.objects.insert(id, object);
    }

    /// Nothing when it isn't known.
    pub fn property(&self, kind: &str, handle: &str, property: &str) -> Option<&Value> {
        self.objects.get(&format!("{kind}/{handle}"))?.get(property)
    }

    /// The shop's cart without its lines.
    pub fn empty_cart(&self) -> Value {
        let mut cart = self.globals.get("cart").cloned().unwrap_or_default();
        if let Value::Object(cart) = &mut cart {
            cart.insert("items".to_string(), json!([]));
            work_out_cart(cart, &["items".to_string()].into());
        }
        cart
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

/// Puts the properties of the new object in place of those that the old one has. Anything else,
/// and a copy of another object, takes the place of the old value.
fn put_over(old: &mut Value, new: Value) {
    match (old, new) {
        (Value::Object(old), Value::Object(new))
            if !new.contains_key(COPY_OF) && !new.contains_key("$object") =>
        {
            old.extend(new);
        }
        (old, new) => *old = new,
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

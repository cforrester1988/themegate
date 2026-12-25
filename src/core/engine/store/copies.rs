//! Copies objects of the store. Data can describe one as another with some changes, as
//! `{ "$handle": "linen-shirt", "available": false }` does, and a stand-in is a copy too.

use std::collections::BTreeMap;

use serde_json::Value;
use serde_json::json;

use super::worked_out::CHANGED;

/// Has the ID of the object that a value is a copy of. The other properties are the changes.
pub const COPY_OF: &str = "$copy_of";

/// Makes all copies in the data. What `written` has are the objects by their ID, as the files say
/// it.
pub struct Copies<'a> {
    written: &'a BTreeMap<String, Value>,
    /// The objects that are being made. One that needs itself would never end.
    open: Vec<String>,
}

/// An object is a copy of itself, maybe through others. Has its ID.
pub struct CopyOfItself(pub String);

impl Copies<'_> {
    pub fn of(written: &BTreeMap<String, Value>) -> Copies<'_> {
        let open = Vec::new();
        Copies { written, open }
    }

    /// The object with this ID, with all that it takes from others.
    pub fn object(&mut self, id: &str) -> Result<Value, CopyOfItself> {
        if self.open.iter().any(|open| open == id) {
            return Err(CopyOfItself(id.to_string()));
        }
        // One that isn't there was reported already, and the data isn't used then.
        let Some(written) = self.written.get(id) else {
            return Ok(Value::Null);
        };
        self.open.push(id.to_string());
        let object = match written.get(COPY_OF).and_then(Value::as_str) {
            Some(original) => {
                let mut copy = self.object(original)?;
                rename(&mut copy, handle_in(original), id);
                self.change(copy, written)?
            }
            None => self.finish(written)?,
        };
        self.open.pop();
        Ok(object)
    }

    /// Any value of the data. A copy inside of it stays the same object, in another state.
    pub fn finish(&mut self, value: &Value) -> Result<Value, CopyOfItself> {
        match value {
            Value::Array(items) => items.iter().map(|item| self.finish(item)).collect(),
            Value::Object(properties) => {
                let original = match properties.get(COPY_OF).and_then(Value::as_str) {
                    Some(original) => self.object(original)?,
                    None => json!({}),
                };
                self.change(original, value)
            }
            other => Ok(other.clone()),
        }
    }

    /// Puts the properties of `changes` in place of those of `object`.
    fn change(&mut self, mut object: Value, changes: &Value) -> Result<Value, CopyOfItself> {
        for (name, value) in changes.as_object().into_iter().flatten() {
            if name == CHANGED {
                // The original's own changes count for the copy too.
                let before = object[name].as_array().cloned().unwrap_or_default();
                let names = value.as_array().into_iter().flatten().cloned();
                object[name] = before.into_iter().chain(names).collect();
            } else if name != COPY_OF {
                object[name] = self.finish(value)?;
            }
        }
        Ok(object)
    }
}

fn handle_in(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, handle)| handle)
}

/// Makes a copy an object of its own. `id` is the new one, such as `product/linen-shirt`.
pub fn rename(copy: &mut Value, old_handle: &str, id: &str) {
    let handle = handle_in(id);
    // The address of a variant ends with its ID, as in `?variant=1018`.
    let old_number = copy["id"]
        .as_u64()
        .map(|number| format!("variant={number}"));
    let number = format!("variant={}", id_for(id));
    for (property, value) in copy.as_object_mut().into_iter().flatten() {
        match property.as_str() {
            "handle" => *value = json!(handle),
            // Two objects with the same ID would count as the same one.
            "id" => *value = json!(id_for(id)),
            // An address ends with the handle, and that of an image with its file name.
            "url" | "src" => {
                let new = value.as_str().map(|text| match &old_number {
                    Some(old) if text.ends_with(old) => text.replace(old, &number),
                    _ => text.replace(old_handle, handle),
                });
                *value = new.map_or(Value::Null, Value::from);
            }
            _ => {}
        }
    }
}

/// A made-up number that is always the same for the same object, by the method FNV-1a.
fn id_for(name: &str) -> u64 {
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    // Shopify's own IDs have about this many digits.
    hash % 10_000_000_000_000
}

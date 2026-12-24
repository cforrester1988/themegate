//! Stands in for objects that only the real store has. A setting that picks the collection
//! `sale` gets one of the sample store's collections, under the handle `sale`.

use serde_json::Value;
use serde_json::json;

use super::Store;

/// The object that is copied for each kind.
const MODELS: [(&str, &str); 7] = [
    ("article", "journal/washing-linen"),
    ("blog", "journal"),
    ("collection", "summer"),
    ("image", "linen-shirt-1.jpg"),
    ("linklist", "main-menu"),
    ("page", "about"),
    ("product", "linen-shirt"),
];

impl Store {
    /// The ID of the object, such as `product/linen-shirt`. It's a stand-in unless the store
    /// has the object itself. Nothing for a kind that has no stand-ins.
    pub fn object_or_stand_in(&mut self, kind: &str, handle: &str) -> Option<String> {
        let id = format!("{kind}/{handle}");
        if self.objects.contains_key(&id) || self.stand_ins.contains_key(&id) {
            return Some(id);
        }
        let (_, model) = MODELS.iter().find(|(name, _)| *name == kind)?;
        let mut copy = self.objects.get(&format!("{kind}/{model}"))?.clone();
        for (property, value) in copy.as_object_mut()? {
            match property.as_str() {
                "handle" => *value = json!(handle),
                // Two objects with the same ID would count as the same one.
                "id" => *value = json!(id_for(&id)),
                // An address ends with the handle, and that of an image with its file name.
                "url" | "src" => {
                    let new = value.as_str().map(|text| text.replace(model, handle));
                    *value = new.map_or(Value::Null, Value::from);
                }
                _ => {}
            }
        }
        self.stand_ins.insert(id.clone(), copy);
        Some(id)
    }

    /// How many objects are copies.
    pub fn stand_in_count(&self) -> usize {
        self.stand_ins.len()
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

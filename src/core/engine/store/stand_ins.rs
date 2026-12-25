//! Stands in for objects that only the real store has. A setting that picks the collection
//! `sale` gets one of the sample store's collections, under the handle `sale`.

use super::Store;
use super::copies::rename;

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
        rename(&mut copy, model, &id);
        self.stand_ins.insert(id.clone(), copy);
        Some(id)
    }

    /// How many objects are copies.
    pub fn stand_in_count(&self) -> usize {
        self.stand_ins.len()
    }
}

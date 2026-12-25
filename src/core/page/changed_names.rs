//! Which variables have another value when a page is in another state than usual, such as
//! `product` and `request.path`. They come from comparing what the page gets in both states, so
//! that no list has to be kept in step with it.

use std::collections::BTreeSet;

use serde_json::Map;
use serde_json::Value;

use crate::core::engine::store::Store;
use crate::core::page::page_objects::page_objects;
use crate::core::page::page_states::PageState;
use crate::core::page::page_states::all_states;

/// Those of any state.
pub fn names_that_change(store: &Store) -> BTreeSet<String> {
    let states = all_states();
    let names = states.map(|state| {
        let template = format!("templates/{}", state.page_type);
        names_changed_by(&template, state, store)
    });
    names.flatten().collect()
}

/// `template` has no ending. Of an object that stands in the page itself, such as `request`, only
/// the properties that differ are named, as in `request.path`.
pub fn names_changed_by(template: &str, state: &PageState, store: &Store) -> BTreeSet<String> {
    let usual = page_objects(template, None, store);
    let in_state = page_objects(template, Some(state), store);
    let mut names = BTreeSet::new();
    for name in in_state.keys().chain(usual.keys()) {
        // What the page doesn't set is the same as everywhere in the store.
        let before = usual.get(name).or(store.global(name));
        let after = in_state.get(name).or(store.global(name));
        if before == after {
            continue;
        }
        match (before, after) {
            (Some(Value::Object(before)), Some(Value::Object(after)))
                if is_written_out(before) && is_written_out(after) =>
            {
                let properties = before.keys().chain(after.keys());
                let changed = properties.filter(|one| before.get(*one) != after.get(*one));
                names.extend(changed.map(|property| format!("{name}.{property}")));
            }
            _ => {
                names.insert(name.clone());
            }
        }
    }
    names
}

/// Not a reference to an object of the store, nor an unknown value.
fn is_written_out(object: &Map<String, Value>) -> bool {
    object.contains_key("$type")
}

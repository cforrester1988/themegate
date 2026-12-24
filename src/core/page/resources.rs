//! Finds the store's object for a setting that picks one, such as a product or an image.

use serde_json::Value;
use serde_json::json;

use crate::core::engine::store::Store;
use crate::core::page::markers::chosen;
use crate::core::page::markers::unknown;

/// What such a setting picks. Nothing for the other types of settings.
pub fn kind_picked_by(setting_type: &str) -> Option<&str> {
    match setting_type.trim_end_matches("_list") {
        // `link_list` isn't a list of links but a menu.
        "link" => Some("linklist"),
        kind @ ("article" | "blog" | "collection" | "page" | "product" | "metaobject") => {
            Some(kind)
        }
        "image_picker" => Some("image"),
        _ => None,
    }
}

/// The object of this kind that a template calls `written`.
pub fn pick(kind: &str, written: &str, store: &mut Store) -> Value {
    // `shopify://shop_images/hat.jpg`, and `shopify://products/hat`.
    let handle = match written.strip_prefix("shopify://") {
        Some(path) => path.split_once('/').map_or(path, |(_, handle)| handle),
        None => written,
    };
    match store.object_or_stand_in(kind, real_handle(handle)) {
        // These two don't print a handle, so the setting needs no value of its own.
        Some(id) if kind == "image" || kind == "linklist" => json!({ "$object": id }),
        Some(id) => chosen(&id),
        None => unknown(format!("a chosen {kind}")),
    }
}

/// Without what can follow it in an address.
pub fn real_handle(written: &str) -> &str {
    let end = written.find(['?', '#']).unwrap_or(written.len());
    &written[..end]
}

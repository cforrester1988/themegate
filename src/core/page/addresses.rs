//! Reads the address in a `url` or `video_url` setting.

use serde_json::Value;
use serde_json::json;

use crate::core::engine::store::Store;
use crate::core::page::markers::address;
use crate::core::page::markers::unknown;
use crate::core::page::resources::real_handle;

/// By the word in the address of a resource, with the end of the type's name.
const RESOURCES: [(&str, &str); 4] = [
    ("products", "product"),
    ("collections", "collection"),
    ("pages", "page"),
    ("blogs", "blog"),
];

/// <https://shopify.dev/docs/api/liquid/objects/url>
pub fn url(text: &str, store: &mut Store) -> Value {
    let Some(resource) = text.strip_prefix("shopify://") else {
        return entered_url(text);
    };
    let path = format!("/{resource}");
    let link = |link_type: &str| address(&path, json!({ "type": link_type, "object": null }));
    match resource {
        "collections" => return link("collections_link"),
        "collections/all" => return link("catalog_link"),
        _ => {}
    }
    let found = RESOURCES.iter().find_map(|(word, kind)| {
        let handle = resource.strip_prefix(word)?.strip_prefix('/')?;
        // `blogs/news/first-article` is an article.
        let kind = if *kind == "blog" && handle.contains('/') {
            "article"
        } else {
            kind
        };
        Some((kind, handle))
    });
    let Some((kind, handle)) = found else {
        let place = resource.split('/').next().unwrap_or_default();
        return unknown(format!("a link to shopify://{place}"));
    };
    match store.object_or_stand_in(kind, real_handle(handle)) {
        Some(id) => {
            let properties = json!({
                "type": format!("{kind}_link"),
                "object": { "$object": id },
            });
            address(&path, properties)
        }
        None => unknown(format!("a link to a {kind}")),
    }
}

/// One that was entered as text, and not picked.
fn entered_url(text: &str) -> Value {
    let is_absolute = ["http:", "https:", "mailto:", "tel:"]
        .iter()
        .any(|start| text.starts_with(start));
    let link_type = match text {
        "/" => "home_link",
        // Without picking anything, a schema's default can be one of these two.
        "/collections" => "collections_link",
        "/collections/all" => "catalog_link",
        _ if text.starts_with('#') => "anchor",
        _ if is_absolute => "external_link",
        _ => "relative_link",
    };
    let link_type = match link_type {
        // As text, both would be a relative link.
        "collections_link" | "catalog_link" => unknown(format!("the type of the link {text}")),
        known => json!(known),
    };
    let object = if is_absolute {
        json!(text)
    } else {
        Value::Null
    };
    address(text, json!({ "type": link_type, "object": object }))
}

/// <https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings#video_url>
pub fn video_url(text: &str) -> Value {
    let from = |start: &str| {
        let (_, id) = text.split_once(start)?;
        let end = id.find(['&', '?', '#', '/']).unwrap_or(id.len());
        Some(&id[..end]).filter(|id| !id.is_empty())
    };
    let youtube = from("youtube.com/watch?v=").or_else(|| from("youtu.be/"));
    let (id, service) = match (youtube, from("//vimeo.com/")) {
        (Some(id), _) => (json!(id), json!("youtube")),
        (None, Some(id)) => (json!(id), json!("vimeo")),
        _ => {
            let cause = "the id and type of a video address in another form";
            (unknown(cause), unknown(cause))
        }
    };
    address(text, json!({ "id": id, "type": service }))
}

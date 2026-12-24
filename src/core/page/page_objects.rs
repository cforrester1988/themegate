//! What the files of a page can read beside the store: the product on a product page, and
//! what `request` and `template` say.

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::engine::store::Store;
use crate::core::engine::store::reference;
use crate::core::page::markers::unknown;

/// The kinds of templates that show one of the store's objects, with the one they get. A
/// second template of the same kind gets the same.
const SHOWN: [(&str, &str); 6] = [
    ("product", "linen-shirt"),
    ("collection", "all-products"),
    ("blog", "journal"),
    ("article", "journal/washing-linen"),
    ("page", "about"),
    ("search", "sample"),
];

/// Pages without an object, whose address is always the same.
const ADDRESSES: [(&str, &str); 3] = [
    ("index", "/"),
    ("cart", "/cart"),
    ("list-collections", "/collections"),
];

/// The sample store has no customer, no order and no metaobject.
const NOT_IN_STORE: [(&str, &str); 7] = [
    ("customers/account", "customer"),
    ("customers/addresses", "customer"),
    ("customers/order", "customer"),
    ("customers/order", "order"),
    ("metaobject", "metaobject"),
    ("policy", "policy"),
    ("gift_card", "gift_card"),
];

/// `product` is nothing on a page that doesn't show one, and so on.
const ONLY_ON_THEIR_PAGE: [&str; 10] = [
    "article",
    "blog",
    "collection",
    "gift_card",
    "metaobject",
    "order",
    "page",
    "policy",
    "product",
    "search",
];

/// These depend on the page's title and description in the shop's admin.
const ABOUT_THE_PAGE: [&str; 4] = [
    "canonical_url",
    "page_description",
    "page_image",
    "page_title",
];

/// `template` is the path without its ending, such as `templates/product.gift`.
pub fn page_objects(template: &str, store: &Store) -> Map<String, Value> {
    let name = template.trim_start_matches("templates/");
    let (directory, file) = match name.split_once('/') {
        Some((directory, file)) => (Some(directory), file),
        None => (None, name),
    };
    let (kind, suffix) = match file.split_once('.') {
        Some((kind, suffix)) => (kind, Some(suffix)),
        None => (file, None),
    };
    let page_type = match directory {
        Some("metaobject") => "metaobject".to_string(),
        Some(directory) => format!("{directory}/{kind}"),
        None => kind.to_string(),
    };

    let mut objects = Map::new();
    for name in ONLY_ON_THEIR_PAGE {
        objects.insert(name.to_string(), Value::Null);
    }
    let mut path = ADDRESSES
        .iter()
        .find(|(kind, _)| *kind == page_type)
        .map(|(_, path)| json!(path));
    let mut handle = Value::Null;
    if let Some((kind, shown)) = SHOWN.iter().find(|(kind, _)| *kind == page_type)
        && store.object(kind, shown).is_some()
    {
        objects.insert(kind.to_string(), reference(&format!("{kind}/{shown}")));
        path = Some(match *kind {
            "search" => json!("/search"),
            "article" => json!(format!("/blogs/{shown}")),
            kind => json!(format!("/{kind}s/{shown}")),
        });
        if *kind != "search" {
            handle = json!(shown);
        }
        if *kind == "article" {
            objects.insert("blog".to_string(), reference("blog/journal"));
        }
    }
    for (kind, object) in NOT_IN_STORE {
        if kind == page_type {
            objects.insert(
                object.to_string(),
                unknown(format!("the {object} of a page")),
            );
        }
    }
    if page_type != "index" {
        for name in ABOUT_THE_PAGE {
            objects.insert(
                name.to_string(),
                unknown(format!("{name} of a {page_type} page")),
            );
        }
    }

    objects.insert("handle".to_string(), handle);
    objects.insert(
        "template".to_string(),
        json!({ "$type": "template", "name": kind, "suffix": suffix, "directory": directory }),
    );
    if let Some(request) = store.global("request") {
        let mut request = request.clone();
        request["page_type"] = json!(page_type);
        request["path"] =
            path.unwrap_or_else(|| unknown(format!("the path of a {page_type} page")));
        objects.insert("request".to_string(), request);
    }
    objects
}

//! What the files of a page can read beside the store: the product on a product page, and
//! what `request` and `template` say.

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::core::engine::store::Store;
use crate::core::engine::store::reference;
use crate::core::page::markers::unknown;
use crate::core::page::page_states::PageState;
use crate::core::page::template_name::TemplateName;
use crate::core::page::template_name::is_plain_text;
use crate::core::page::template_name::name_of;
use crate::core::page::template_name::page_type_of;

/// The kinds of templates that show one of the store's objects, with the one they get. A
/// second template of the same kind gets the same.
const SHOWN: [(&str, &str); 7] = [
    ("product", "linen-shirt"),
    ("collection", "all-products"),
    ("blog", "journal"),
    ("article", "journal/washing-linen"),
    ("page", "about"),
    ("search", "sample"),
    ("gift_card", "sample"),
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
    ("robots.txt", "robots"),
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

/// Only sections that a script asks for have these:
/// <https://shopify.dev/docs/api/ajax/section-rendering>
const ONLY_FOR_SCRIPTS: [&str; 2] = ["predictive_search", "recommendations"];

/// Whether gate knows what a page of this kind shows, such as `product`.
pub fn is_page_type(name: &str) -> bool {
    let shown = SHOWN.iter().chain(&ADDRESSES).map(|(kind, _)| *kind);
    let others = ["404", "password"];
    shown.chain(others).any(|kind| kind == name)
}

/// For a section when nothing says on which page it is. Whether there's a product then is
/// unknown, so a mistake that depends on it isn't reported.
pub fn objects_of_any_page(store: &Store) -> Map<String, Value> {
    let names = ONLY_ON_THEIR_PAGE.iter().chain(&ABOUT_THE_PAGE);
    let names = names.chain(&ONLY_FOR_SCRIPTS);
    let names = names.chain(&["handle", "template", "current_page", "current_tags"]);
    let on_unknown_page = |name: &str| unknown(format!("{name} in a section without a page"));
    let mut objects: Map<String, Value> = names
        .map(|name| (name.to_string(), on_unknown_page(name)))
        .collect();
    if let Some(request) = store.global("request") {
        let mut request = request.clone();
        for property in ["page_type", "path"] {
            request[property] = on_unknown_page(property);
        }
        objects.insert("request".to_string(), request);
    }
    objects
}

/// `template` is the path without its ending, such as `templates/product.gift`. `state` is nothing
/// for the usual one.
pub fn page_objects(
    template: &str,
    state: Option<&PageState>,
    store: &Store,
) -> Map<String, Value> {
    let page_type = page_type_of(template);
    let TemplateName {
        directory,
        kind,
        suffix,
    } = name_of(template);

    let mut objects = Map::new();
    for name in ONLY_ON_THEIR_PAGE {
        objects.insert(name.to_string(), Value::Null);
    }
    let mut path = ADDRESSES
        .iter()
        .find(|(kind, _)| *kind == page_type)
        .map(|(_, path)| json!(path));
    let mut handle = Value::Null;
    if let Some((kind, usual)) = SHOWN.iter().find(|(kind, _)| *kind == page_type) {
        let shown = state.map_or(*usual, |state| state.handle);
        let object = store.object(kind, shown);
        objects.insert(kind.to_string(), object.unwrap_or(Value::Null));
        path = Some(match *kind {
            "search" => json!("/search"),
            "gift_card" => unknown("the path of a gift_card page"),
            "article" => json!(format!("/blogs/{shown}")),
            kind => json!(format!("/{kind}s/{shown}")),
        });
        if !["search", "gift_card"].contains(kind) {
            handle = json!(shown);
        }
        if *kind == "article" {
            objects.insert("blog".to_string(), reference("blog/journal"));
        }
    }
    // Every page has a cart, and this one is in place of it.
    if let Some(state) = state.filter(|state| state.page_type == "cart") {
        let cart = store.object("cart", state.handle);
        objects.insert("cart".to_string(), cart.unwrap_or(Value::Null));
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
    let is_page = !is_plain_text(template);
    let template = if is_page {
        json!({ "$type": "template", "name": kind, "suffix": suffix, "directory": directory })
    } else {
        unknown(format!("template in {kind}"))
    };
    objects.insert("template".to_string(), template);
    if let Some(request) = store.global("request") {
        let mut request = request.clone();
        request["page_type"] = if is_page {
            json!(page_type)
        } else {
            unknown(format!("the page type of {kind}"))
        };
        request["path"] =
            path.unwrap_or_else(|| unknown(format!("the path of a {page_type} page")));
        objects.insert("request".to_string(), request);
    }
    objects
}

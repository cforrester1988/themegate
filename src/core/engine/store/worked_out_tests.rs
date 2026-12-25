//! What follows from a theme's own data, by Shopify's rules for each property.

use serde_json::{Value, json};

use super::Store;
use super::sample::sample_store;
use crate::core::engine::unknown_tests::reference_list;
use crate::core::shopify::source_text::SourceText;

fn store_with(data: &Value) -> Store {
    let list = reference_list();
    let mut store = sample_store(&list).unwrap();
    let file = SourceText::new("tests/store/data.json", data.to_string());
    let mistakes = store.add_own_data(&[file], &list).err();
    assert_eq!(mistakes, None);
    // It's only a note for the work.
    assert!(!json!(store).to_string().contains("$changed"));
    store
}

/// These properties of an object. One that is unknown is "?".
fn values(store: &Store, id: &str, names: &[&str]) -> Vec<Value> {
    let object = match id.split_once('/') {
        Some(_) => &store.objects[id],
        None => &store.globals[id],
    };
    let values = names.iter().map(|name| object.get(*name).cloned());
    values.map(|value| value.unwrap_or(json!("?"))).collect()
}

const PRICES: [&str; 4] = ["price", "price_min", "price_max", "price_varies"];

#[test]
fn a_product_and_its_variants_agree_about_prices() {
    let store = store_with(&json!({ "product": {
        "gift-box": { "$handle": "clay-mug", "price": 12000 },
        "linen-shirt": { "price": 4000 },
        "straw-hat": { "price": 100, "price_max": 100, "compare_at_price": 200 },
        "tent": { "variants": [{ "price": 5 }, { "price": 7, "compare_at_price": null }] },
        "wool-blanket": { "compare_at_price": null },
    }, "variant": { "creme-brulee-dish-default-title": { "price": 3 } } }));
    let one_price = |price: u64| json!([price, price, price, false]);
    let prices = |id: &str| json!(values(&store, id, &PRICES));
    assert_eq!(prices("product/gift-box"), one_price(12000));
    // Of four variants, at least one costs that.
    assert_eq!(prices("product/linen-shirt"), json!([4000, 4000, "?", "?"]));
    assert_eq!(prices("product/straw-hat"), one_price(100));
    assert_eq!(prices("product/tent"), json!([5, 5, 7, true]));
    assert_eq!(prices("product/creme-brulee-dish"), one_price(3));

    let of_variant = |id: &str| json!(values(&store, id, &["price", "compare_at_price"]));
    assert_eq!(
        store.objects["product/gift-box"]["variants"][0]["price"],
        12000
    );
    // The other product keeps its own.
    assert_eq!(
        of_variant("variant/clay-mug-default-title"),
        json!([1850, null])
    );
    assert_eq!(
        of_variant("variant/linen-shirt-small-white"),
        json!(["?", null])
    );
    assert_eq!(of_variant("variant/straw-hat-large"), json!([100, "?"]));
    assert_eq!(
        of_variant("variant/wool-blanket-default-title"),
        json!([8000, null])
    );
    let names = [
        "compare_at_price",
        "compare_at_price_min",
        "compare_at_price_varies",
    ];
    let tent = values(&store, "product/tent", &names);
    assert_eq!(tent, [json!("?"), json!("?"), json!("?")]);
    let blanket = values(&store, "product/wool-blanket", &names);
    assert_eq!(blanket, [json!(null), json!(0), json!(false)]);
}

#[test]
fn a_product_and_its_variants_agree_about_what_can_be_bought() {
    let small = "linen-shirt-small-white";
    let store = store_with(&json!({ "product": {
        "clay-mug": { "available": false },
        "cotton-scarf": { "available": true },
    }, "variant": {
        small: { "inventory_quantity": 0 },
        "wool-blanket-default-title": { "available": false },
    } }));
    let names = [
        "available",
        "first_available_variant",
        "selected_or_first_available_variant",
    ];
    let variant = |handle: &str| json!({ "$object": format!("variant/{handle}") });
    let mug = json!(variant("clay-mug-default-title"));
    let found = values(&store, "product/clay-mug", &names);
    assert_eq!(found, [json!(false), Value::Null, mug]);
    let of_variant = |id: &str| json!(values(&store, id, &["available", "inventory_quantity"]));
    assert_eq!(
        of_variant("variant/clay-mug-default-title"),
        json!([false, "?"])
    );
    let option = &store.objects["product/clay-mug"]["options_with_values"][0];
    assert_eq!(option["values"][0]["available"], false);

    let found = values(&store, "product/cotton-scarf", &names);
    assert_eq!(found, [json!(true), json!("?"), json!("?")]);
    assert_eq!(of_variant("variant/cotton-scarf-short"), json!(["?", "?"]));

    // The next one is the first that can be bought.
    assert_eq!(of_variant(&format!("variant/{small}")), json!([false, 0]));
    let next = variant("linen-shirt-small-blue");
    let found = values(&store, "product/linen-shirt", &names);
    assert_eq!(found, [json!(true), next.clone(), next]);
    let blanket = values(&store, "product/wool-blanket", &["available"]);
    assert_eq!(blanket, [json!(false)]);
}

#[test]
fn new_variants_and_pictures_change_what_the_product_says_of_them() {
    let picture = json!({ "$handle": "straw-hat-1.jpg" });
    let mug = json!({ "$handle": "clay-mug-default-title" });
    let store = store_with(&json!({ "product": {
        "clay-mug": { "variants": [mug, { "title": "Large", "available": true }] },
        "straw-hat": { "variants": [
            { "$handle": "straw-hat-large" }, { "$handle": "straw-hat-one-size", "price": 1 }
        ] },
        "linen-shirt": { "images": [picture] },
        "wool-blanket": { "images": [] },
        "cotton-scarf": { "media": [{ "$type": "video", "$handle": "cotton-scarf-video" }],
            "description": "New", "featured_image": picture },
    } }));
    let names = ["variants_count", "has_only_default_variant", "options"];
    let found = values(&store, "product/clay-mug", &names);
    assert_eq!(found, [json!(2), json!(false), json!("?")]);
    // It uses the same sizes.
    let found = values(&store, "product/straw-hat", &names);
    assert_eq!(found, [json!(2), json!(false), json!(["Size"])]);

    let names = [
        "media",
        "images",
        "featured_media",
        "featured_image",
        "content",
    ];
    let image = json!({ "$object": "image/straw-hat-1.jpg" });
    let video = json!({ "$object": "video/cotton-scarf-video" });
    let text = json!("<p>A light shirt for warm days.</p>");
    // The videos can be before or after the new picture.
    let found = values(&store, "product/linen-shirt", &names);
    assert_eq!(
        found,
        [json!("?"), json!([image]), json!("?"), image.clone(), text]
    );
    let found = values(&store, "product/wool-blanket", &names[..4]);
    assert_eq!(found, [json!([]), json!([]), Value::Null, Value::Null]);
    let found = values(&store, "product/cotton-scarf", &names);
    assert_eq!(
        found,
        [json!([video]), json!([]), video, image, json!("New")]
    );
}

#[test]
fn a_list_and_its_counts_agree() {
    let hat = json!({ "$handle": "straw-hat" });
    let line = json!({ "quantity": 2, "final_line_price": 300, "original_line_price": 500 });
    let store = store_with(&json!({
        "product": { "tent": { "type": "Tents", "vendor": "Us", "tags": ["new"] } },
        "collection": {
            "all-products": { "products": [] },
            "winter": { "products": [hat, { "$handle": "tent" }], "all_products_count": 90 },
            "coming-soon": { "image": null },
        },
        "blog": { "journal": { "articles": [] } },
        "search": { "sample": { "results": [{ "$type": "product", "$handle": "tent" }] } },
        "globals": { "cart": { "items": [line, line] } },
    }));
    let names = [
        "products_count",
        "all_products_count",
        "all_tags",
        "all_types",
        "filters",
    ];
    let found = values(&store, "collection/all-products", &names);
    assert_eq!(
        found,
        [json!(0), json!(0), json!([]), json!([]), json!("?")]
    );
    let found = values(&store, "collection/winter", &names[..2]);
    assert_eq!(found, [json!(2), json!(90)]);
    let types = &store.objects["collection/winter"]["all_types"];
    assert!(
        types.as_array().unwrap().contains(&json!("Tents")),
        "{types}"
    );
    let found = values(&store, "blog/journal", &["articles_count", "all_tags"]);
    assert_eq!(found, [json!(0), json!([])]);
    let found = values(&store, "search/sample", &["results_count", "filters"]);
    assert_eq!(found, [json!(1), json!("?")]);
    let names = [
        "item_count",
        "empty?",
        "items_subtotal_price",
        "total_price",
        "currency",
    ];
    let found = values(&store, "cart", &names[..4]);
    assert_eq!(found, [json!(4), json!(false), json!(600), json!("?")]);
    let found = values(&store, "shop", &["products_count", "vendors"]);
    assert_eq!(found, [json!(9), json!(["Sample maker", "Us"])]);

    let store = store_with(&json!({ "globals": { "cart": { "items": [], "note": "Hi" } } }));
    let names = [
        "item_count",
        "empty?",
        "total_price",
        "requires_shipping",
        "note",
    ];
    let found = values(&store, "cart", &names);
    assert_eq!(
        found,
        [json!(0), json!(true), json!(0), json!(false), json!("Hi")]
    );
}

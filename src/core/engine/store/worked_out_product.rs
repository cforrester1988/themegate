//! Works out what follows from the own data about a product and its variants. A product takes its
//! price and whether it's available from its variants:
//! <https://shopify.dev/docs/api/liquid/objects/product>. The other way round, what the data says
//! of the product has to be true of its variants, and is unknown where that leaves a choice.

use std::collections::BTreeSet;

use serde_json::Value;
use serde_json::json;

use super::worked_out::Names;
use super::worked_out::Object;
use super::worked_out::Worker;
use super::worked_out::id_of;
use super::worked_out::set;
use super::worked_out::set_count;

/// The properties of a product that say the same about one kind of price of its variants.
struct Prices {
    of_variant: &'static str,
    lowest: [&'static str; 2],
    highest: &'static str,
    varies: &'static str,
}

const PRICES: [Prices; 2] = [
    Prices {
        of_variant: "price",
        lowest: ["price", "price_min"],
        highest: "price_max",
        varies: "price_varies",
    },
    Prices {
        of_variant: "compare_at_price",
        lowest: ["compare_at_price", "compare_at_price_min"],
        highest: "compare_at_price_max",
        varies: "compare_at_price_varies",
    },
];

/// "For a variant to be available, it needs to meet one of the following criteria".
const STOCK: [&str; 3] = [
    "inventory_management",
    "inventory_policy",
    "inventory_quantity",
];

/// The same picture has two names.
const PICTURE: [&str; 2] = ["featured_image", "image"];

pub fn work_out_variant(variant: &mut Object, given: &Names) {
    let is_in_stock = is_in_stock(variant);
    if STOCK.iter().any(|name| given.contains(*name)) {
        set(
            variant,
            given,
            "available",
            is_in_stock.map(|one| json!(one)),
        );
    } else if given.contains("available") && variant.get("available") != Some(&json!(is_in_stock)) {
        set(variant, given, "inventory_quantity", None);
    }
    make_same(variant, given, PICTURE);
}

/// Nothing when the data doesn't say it.
fn is_in_stock(variant: &Object) -> Option<bool> {
    let quantity = variant.get("inventory_quantity")?.as_i64()?;
    let is_sold_without_stock = variant.get("inventory_policy")? == "continue";
    let isnt_tracked = variant.get("inventory_management")?.is_null();
    Some(quantity > 0 || is_sold_without_stock || isnt_tracked)
}

/// Shopify documents that both have the same value.
fn make_same(object: &mut Object, given: &Names, names: [&str; 2]) {
    let [first, second] = names;
    for (from, to) in [(first, second), (second, first)] {
        if given.contains(from) {
            let value = object.get(from).cloned();
            set(object, given, to, value);
        }
    }
}

impl Worker<'_> {
    /// Gives back what changed, also through the variants. `id` is nothing for a product inside of
    /// another object, which is always a copy.
    pub fn work_out_product(
        &mut self,
        id: Option<&str>,
        product: &mut Object,
        given: Names,
    ) -> Names {
        make_same(product, &given, ["content", "description"]);
        work_out_pictures(product, &given);

        let of_variants = self.changed_in(product, "variants");
        let mut changed = &given | &of_variants;
        let has_new_variants = given.contains("variants");
        let names = PRICES.iter().flat_map(|prices| prices.lowest);
        let names = names.chain(PRICES.iter().map(|prices| prices.highest));
        let mut names = names.chain(["available", "variants"]).chain(STOCK);
        if !names.any(|name| changed.contains(name)) {
            return changed;
        }
        let Some(mut variants) = self.items(product, "variants") else {
            forget_what_variants_say(product, &given);
            return changed;
        };
        if !has_new_variants {
            let before = variants.clone();
            for prices in &PRICES {
                if !of_variants.contains(prices.of_variant) {
                    price_variants(prices, product, &given, &mut variants);
                }
            }
            if given.contains("available") && !of_variants.contains("available") {
                let is_available = product.get("available") == Some(&json!(true));
                make_available(&mut variants, is_available);
            }
            if variants != before {
                self.put_back(id, product, &variants);
            }
        }
        for prices in &PRICES {
            work_out_prices(prices, product, &given, &variants);
        }
        set_count(product, &given, "variants", "variants_count");
        if has_new_variants {
            self.work_out_options(product, &given, &variants);
        }
        work_out_choice(product, &given, &variants);
        let mut stock = STOCK.iter().chain(&["available", "variants"]);
        if stock.any(|name| changed.contains(*name)) {
            self.work_out_option_values(product, &given, &variants);
        }
        changed.extend(["available".to_string(), "price".to_string()]);
        changed
    }

    /// The variants of a product in the store are objects there. A copy of a product has those of
    /// the original, which stay as they are, so it gets variants of its own.
    fn put_back(&mut self, id: Option<&str>, product: &mut Object, variants: &[Object]) {
        let Some(Value::Array(places)) = product.get_mut("variants") else {
            return;
        };
        for (place, variant) in places.iter_mut().zip(variants) {
            let owner = variant.get("product").and_then(id_of);
            match id_of(place) {
                Some(variant_id) if id.is_some() && owner == id => {
                    let variant = Value::Object(variant.clone());
                    self.store.objects.insert(variant_id.to_string(), variant);
                }
                _ => *place = Value::Object(variant.clone()),
            }
        }
    }

    /// The options stay when the new variants use exactly the values that the product has.
    fn work_out_options(&self, product: &mut Object, given: &Names, variants: &[Object]) {
        let options = product.get("options_with_values").and_then(Value::as_array);
        let options = options.map(Vec::as_slice).unwrap_or_default();
        let names = ["option1", "option2", "option3"];
        let mut positions = names.iter().enumerate();
        let are_the_same = positions.all(|(place, name)| {
            let values = options.get(place).map(|option| &option["values"]);
            let values = values.and_then(Value::as_array).into_iter().flatten();
            let there = values.filter_map(|value| self.object_of(value)?.get("name"));
            let used = variants.iter().filter_map(|variant| variant.get(*name));
            let is_known = variants.iter().all(|variant| variant.contains_key(*name));
            // An option that the product doesn't have is null.
            let used = used.filter_map(Value::as_str);
            is_known && used.collect::<BTreeSet<_>>() == there.filter_map(Value::as_str).collect()
        });
        if !are_the_same {
            for property in ["options", "options_with_values"] {
                set(product, given, property, None);
            }
            let has_options = (variants.len() > 1).then_some(json!(false));
            set(product, given, "has_only_default_variant", has_options);
        }
    }

    /// Whether each value of an option, such as the size `Small`, can be bought. That's only known
    /// when it's the same for all variants.
    fn work_out_option_values(&self, product: &mut Object, given: &Names, variants: &[Object]) {
        let Some(Value::Array(mut options)) = product.get("options_with_values").cloned() else {
            return;
        };
        let places = product.get("variants").and_then(Value::as_array);
        let places = places.cloned().unwrap_or_default();
        let mut available = variants.iter().map(|variant| variant.get("available"));
        let first = available.next().flatten().cloned();
        let of_all = first.filter(|first| available.all(|one| one == Some(first)));
        let work_out = |value: &Value| {
            let mut value = self.object_of(value)?.clone();
            // It can have a variant that the product had before.
            if !value.get("variant").is_some_and(|one| places.contains(one)) {
                set(&mut value, &Names::new(), "variant", None);
            }
            set(&mut value, &Names::new(), "available", of_all.clone());
            Some(Value::Object(value))
        };
        for option in &mut options {
            if let Some(value) = option.get_mut("selected_value") {
                *value = work_out(value).unwrap_or(Value::Null);
            }
            if let Some(Value::Array(values)) = option.get_mut("values") {
                *values = values.iter().filter_map(work_out).collect();
            }
        }
        set(
            product,
            given,
            "options_with_values",
            Some(Value::Array(options)),
        );
    }
}

/// `media` has the pictures and the videos, and `images` only the pictures.
fn work_out_pictures(product: &mut Object, given: &Names) {
    let list = |product: &Object, name: &str| product.get(name).and_then(Value::as_array).cloned();
    if given.contains("media") {
        let mut images = list(product, "media");
        if let Some(images) = &mut images {
            images.retain(is_image);
        }
        set(product, given, "images", images.map(Value::Array));
    } else if given.contains("images") {
        // Where the videos stand between the new pictures isn't known.
        let media = list(product, "media").filter(|media| media.iter().all(is_image));
        let media = media.and(list(product, "images"));
        set(product, given, "media", media.map(Value::Array));
    } else {
        return;
    }
    for (property, name) in [("featured_media", "media"), ("featured_image", "images")] {
        let items = list(product, name);
        let first = items.map(|items| items.into_iter().next().unwrap_or(Value::Null));
        set(product, given, property, first);
    }
}

fn is_image(media: &Value) -> bool {
    match id_of(media) {
        Some(id) => id.starts_with("image/"),
        None => media.get("$type") == Some(&json!("image")),
    }
}

/// Takes the prices of the product over into its variants, when the data gives them there.
fn price_variants(prices: &Prices, product: &Object, given: &Names, variants: &mut [Object]) {
    let given_price = |names: &[&str]| {
        let mut names = names.iter().filter(|name| given.contains(**name));
        names.next().and_then(|name| product.get(*name)).cloned()
    };
    let lowest = given_price(&prices.lowest);
    let highest = given_price(&[prices.highest]);
    if lowest.is_none() && highest.is_none() {
        return;
    }
    let is_one_price = variants.len() == 1 || lowest == highest || lowest == Some(Value::Null);
    let price = lowest.or(highest).filter(|_| is_one_price);
    for variant in variants {
        set(variant, &Names::new(), prices.of_variant, price.clone());
    }
}

fn work_out_prices(prices: &Prices, product: &mut Object, given: &Names, variants: &[Object]) {
    let of_variants = variants
        .iter()
        .map(|variant| variant.get(prices.of_variant));
    let of_variants: Option<Vec<&Value>> = of_variants.collect();
    let numbers: Option<Vec<i64>> = of_variants.as_ref().and_then(|values| {
        let numbers = values.iter().map(|value| value.as_i64());
        numbers.collect()
    });
    let are_all_null = of_variants.is_some_and(|values| values.iter().all(|one| one.is_null()));
    let (lowest, highest) = match &numbers {
        Some(numbers) => (numbers.iter().min(), numbers.iter().max()),
        None => (None, None),
    };
    let [price, price_min] = prices.lowest;
    if are_all_null {
        set(product, given, price, Some(Value::Null));
        set(product, given, price_min, Some(json!(0)));
        set(product, given, prices.highest, Some(json!(0)));
        set(product, given, prices.varies, Some(json!(false)));
        return;
    }
    set(product, given, price, lowest.map(|one| json!(one)));
    set(product, given, price_min, lowest.map(|one| json!(one)));
    set(
        product,
        given,
        prices.highest,
        highest.map(|one| json!(one)),
    );
    make_same(product, given, prices.lowest);
    let ends = (product.get(price_min), product.get(prices.highest));
    let varies = match ends {
        (Some(lowest), Some(highest)) => Some(json!(lowest != highest)),
        _ => None,
    };
    set(product, given, prices.varies, varies);
}

fn make_available(variants: &mut [Object], is_available: bool) {
    let is = |variant: &Object| variant.get("available") == Some(&json!(is_available));
    // "At least one of the variants": then one that is available is enough.
    if is_available && variants.iter().any(is) {
        return;
    }
    let is_certain = !is_available || variants.len() == 1;
    for variant in variants {
        if !is(variant) {
            let available = is_certain.then_some(json!(is_available));
            set(variant, &Names::new(), "available", available);
            set(variant, &Names::new(), "inventory_quantity", None);
        }
    }
}

/// Whether the product is available, and the variants that a page shows first.
fn work_out_choice(product: &mut Object, given: &Names, variants: &[Object]) {
    let places = match product.get("variants") {
        Some(Value::Array(places)) => places.clone(),
        _ => Vec::new(),
    };
    // Up to the first one that is available or not known.
    let mut in_order = variants.iter().zip(&places);
    let first = in_order.find(|(variant, _)| variant.get("available") != Some(&json!(false)));
    let first_available = match first {
        None => Some(Value::Null),
        Some((variant, place)) => variant.get("available").map(|_| place.clone()),
    };
    let mut available = variants.iter().map(|variant| variant.get("available"));
    let is_available = if available.any(|one| one == Some(&json!(true))) {
        Some(json!(true))
    } else {
        first_available.as_ref().map(|_| json!(false))
    };
    set(product, given, "available", is_available);
    set(
        product,
        given,
        "first_available_variant",
        first_available.clone(),
    );
    let selected = product.get("selected_variant").cloned();
    let shown = match (selected, first_available) {
        (Some(Value::Null), Some(Value::Null)) => places.first().cloned(),
        (Some(Value::Null), first_available) => first_available,
        (selected, _) => selected,
    };
    set(product, given, "selected_or_first_available_variant", shown);
}

/// For variants that aren't known.
fn forget_what_variants_say(product: &mut Object, given: &Names) {
    for prices in &PRICES {
        for property in [
            prices.lowest[0],
            prices.lowest[1],
            prices.highest,
            prices.varies,
        ] {
            set(product, given, property, None);
        }
    }
    for property in [
        "available",
        "first_available_variant",
        "has_only_default_variant",
        "options",
        "options_with_values",
        "selected_or_first_available_variant",
        "variants_count",
    ] {
        set(product, given, property, None);
    }
}

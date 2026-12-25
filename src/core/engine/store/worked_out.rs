//! Works out what Shopify itself makes of the values that a theme's own data gives, such as the
//! number of products in a collection. Otherwise the sample store's old number would stand beside
//! the new products. The rules are those that Shopify documents for each property:
//! <https://shopify.dev/docs/api/liquid/objects>. A value without a documented rule is left out,
//! which makes it unknown.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use super::Store;
use super::worked_out_product::work_out_variant;

/// Has the names of the properties that the theme's own data gives to an object. It's only there
/// until everything is worked out.
pub const CHANGED: &str = "$changed";

pub type Object = Map<String, Value>;
pub type Names = BTreeSet<String>;

/// What a change of a product can change in a list of products, and so on.
const COUNTED: [&str; 5] = ["available", "price", "tags", "type", "vendor"];

/// `is_new` says whether the sample store lacks an object with this ID.
pub fn work_out(store: &mut Store, is_new: impl Fn(&str) -> bool) {
    let mut worker = Worker {
        store,
        changed: BTreeMap::new(),
    };
    let ids: Vec<String> = worker.store.objects.keys().cloned().collect();
    // Those that others depend on come first.
    let order = |id: &String| {
        let kinds = ["variant/", "product/", "article/"];
        kinds
            .iter()
            .position(|kind| id.starts_with(kind))
            .unwrap_or(kinds.len())
    };
    for place in 0..=3 {
        for id in ids.iter().filter(|id| order(id) == place) {
            worker.work_out_object(id);
        }
    }
    let mut globals = std::mem::take(&mut worker.store.globals);
    for (name, value) in &mut globals {
        let names = worker.work_out_value(None, value);
        if name == "shop"
            && let Value::Object(shop) = value
        {
            worker.count_in_shop(shop, &names, ids.iter().filter(|id| is_new(id)));
        }
    }
    worker.store.globals = globals;
}

pub struct Worker<'a> {
    pub store: &'a mut Store,
    /// By the ID of an object, the properties that changed.
    pub changed: BTreeMap<String, Names>,
}

impl Worker<'_> {
    fn work_out_object(&mut self, id: &str) {
        let Some(mut value) = self.store.objects.remove(id) else {
            return;
        };
        let names = self.work_out_value(Some(id), &mut value);
        self.store.objects.insert(id.to_string(), value);
        if !names.is_empty() {
            self.changed.insert(id.to_string(), names);
        }
    }

    /// Gives back the names of what changed. `id` is nothing for an object inside of another one.
    fn work_out_value(&mut self, id: Option<&str>, value: &mut Value) -> Names {
        let object = match value {
            Value::Array(items) => {
                for item in items {
                    self.work_out_value(None, item);
                }
                return Names::new();
            }
            Value::Object(object) => object,
            _ => return Names::new(),
        };
        // First what's inside, because the object depends on it.
        for inner in object.values_mut() {
            self.work_out_value(None, inner);
        }
        let given = object.remove(CHANGED).unwrap_or_default();
        let given = given.as_array().into_iter().flatten();
        let given: Names = given
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let kind = object.get("$type").and_then(Value::as_str);
        match kind.unwrap_or_default() {
            "variant" => work_out_variant(object, &given),
            "product" => return self.work_out_product(id, object, given),
            "collection" => self.work_out_collection(object, &given),
            "blog" => self.work_out_blog(object, &given),
            "article" => set_count(object, &given, "comments", "comments_count"),
            "search" => work_out_search(object, &given),
            "cart" => work_out_cart(object, &given),
            _ => {}
        }
        given
    }

    fn work_out_collection(&self, collection: &mut Object, given: &Names) {
        let changed = self.changed_in(collection, "products");
        if !given.contains("products") && COUNTED.iter().all(|name| !changed.contains(*name)) {
            return;
        }
        set_count(collection, given, "products", "products_count");
        set_count(collection, given, "products", "all_products_count");
        for (property, of_product) in [
            ("all_tags", "tags"),
            ("tags", "tags"),
            ("all_types", "type"),
            ("all_vendors", "vendor"),
        ] {
            let all = self.all_in(collection, "products", of_product);
            set(collection, given, property, all);
        }
        set(collection, given, "filters", None);
        let image = match collection.get("image") {
            Some(Value::Null) => self.first_image(collection),
            image => image.cloned(),
        };
        set(collection, given, "featured_image", image);
    }

    fn first_image(&self, collection: &Object) -> Option<Value> {
        match self.items(collection, "products")?.first() {
            Some(product) => product.get("featured_image").cloned(),
            None => Some(Value::Null),
        }
    }

    fn work_out_blog(&self, blog: &mut Object, given: &Names) {
        let changed = self.changed_in(blog, "articles");
        if given.contains("articles") || changed.contains("tags") {
            set_count(blog, given, "articles", "articles_count");
            for property in ["all_tags", "tags"] {
                let all = self.all_in(blog, "articles", "tags");
                set(blog, given, property, all);
            }
        }
    }

    fn count_in_shop<'b>(
        &self,
        shop: &mut Object,
        given: &Names,
        new: impl Iterator<Item = &'b String>,
    ) {
        for id in new {
            let count = match id.split_once('/') {
                Some(("product", _)) => "products_count",
                Some(("collection", _)) => "collections_count",
                _ => continue,
            };
            let more = shop
                .get(count)
                .and_then(Value::as_u64)
                .map(|old| json!(old + 1));
            set(shop, given, count, more);
        }
        for (property, of_product) in [("types", "type"), ("vendors", "vendor")] {
            let products = self.store.objects.iter();
            let products = products.filter(|(id, _)| id.starts_with("product/"));
            let products = products.filter_map(|(_, product)| product.as_object());
            set(shop, given, property, sorted(products, of_product));
        }
    }

    /// The names of what changed in the objects of a list, all together.
    pub fn changed_in(&self, object: &Object, list: &str) -> Names {
        let items = object.get(list).and_then(Value::as_array);
        let ids = items.into_iter().flatten().filter_map(id_of);
        let names = ids.filter_map(|id| self.changed.get(id));
        names.flatten().cloned().collect()
    }

    /// The objects in a list. Nothing when one of them isn't known.
    pub fn items(&self, object: &Object, list: &str) -> Option<Vec<Object>> {
        let items = object.get(list)?.as_array()?.iter();
        items.map(|item| self.object_of(item).cloned()).collect()
    }

    /// The object itself, also when the value only names it.
    pub fn object_of<'b>(&'b self, value: &'b Value) -> Option<&'b Object> {
        match id_of(value) {
            Some(id) => self.store.objects.get(id)?.as_object(),
            None => value.as_object(),
        }
    }

    /// Each text that some item of the list has in this property, once.
    fn all_in(&self, object: &Object, list: &str, property: &str) -> Option<Value> {
        sorted(self.items(object, list)?.iter(), property)
    }
}

/// Nothing when it isn't known of one of the objects.
fn sorted<'a>(objects: impl Iterator<Item = &'a Object>, property: &str) -> Option<Value> {
    let mut all = BTreeSet::new();
    for object in objects {
        match object.get(property)? {
            Value::Array(texts) => all.extend(texts.iter().filter_map(Value::as_str)),
            Value::String(text) => {
                all.insert(text);
            }
            _ => {}
        }
    }
    Some(json!(all))
}

/// The ID of an object that a value names.
pub fn id_of(value: &Value) -> Option<&str> {
    value.get("$object")?.as_str()
}

/// Nothing makes the value unknown. What the theme's own data gives stays.
pub fn set(object: &mut Object, given: &Names, property: &str, value: Option<Value>) {
    if given.contains(property) {
        return;
    }
    match value {
        Some(value) => object.insert(property.to_string(), value),
        None => object.remove(property),
    };
}

/// When the data gives the list, its count follows.
pub fn set_count(object: &mut Object, given: &Names, list: &str, count: &str) {
    if given.contains(list) {
        let items = object.get(list).and_then(Value::as_array);
        let number = items.map(|items| json!(items.len()));
        set(object, given, count, number);
    }
}

fn work_out_search(search: &mut Object, given: &Names) {
    if given.contains("results") {
        set_count(search, given, "results", "results_count");
        // How many of them are products isn't in Shopify's list of properties.
        for property in ["products_count", "filters"] {
            set(search, given, property, None);
        }
    }
}

/// From the lines of the cart. gate doesn't work out what a discount changes.
pub fn work_out_cart(cart: &mut Object, given: &Names) {
    let Some(Value::Array(items)) = cart.get("items").cloned() else {
        return;
    };
    if !given.contains("items") {
        return;
    }
    // Nothing when a line doesn't say it.
    let sum = |value_of: fn(&Value) -> Option<i64>| {
        let sum: Option<i64> = items.iter().map(value_of).sum();
        sum.map(|sum| json!(sum))
    };
    let count = sum(|line| line.get("quantity")?.as_i64());
    let after = sum(|line| line.get("final_line_price")?.as_i64());
    let before = sum(|line| line.get("original_line_price")?.as_i64());
    set(cart, given, "item_count", count);
    set(cart, given, "empty?", Some(json!(items.is_empty())));
    set(cart, given, "items_subtotal_price", after);
    set(cart, given, "original_total_price", before);
    // Without lines, all of this is nothing.
    let is_empty = items.is_empty();
    let none = |value: Value| is_empty.then_some(value);
    for property in [
        "total_price",
        "total_discount",
        "checkout_charge_amount",
        "total_weight",
    ] {
        set(cart, given, property, none(json!(0)));
    }
    for property in ["discount_applications", "cart_level_discount_applications"] {
        set(cart, given, property, none(json!([])));
    }
    set(cart, given, "requires_shipping", none(json!(false)));
}

//! What happens with a value that gate can't know, and with the store's data.

use std::path::Path;

use serde_json::json;

use super::store::DataMistake;
use super::store::Store;
use super::tests::{engine, error, files, strict};
use super::{Rendered, Shared, UnknownValue};
use crate::core::objects::list::ObjectList;
use crate::core::shopify::source_text::SourceText;

pub fn reference_list() -> ObjectList {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data");
    ObjectList::read(&folder).unwrap()
}

fn store(text: &str) -> Result<Store, Vec<DataMistake>> {
    let file = SourceText::new("tests/store/data.json", text.to_string());
    Store::read(&[file], &reference_list())
}

/// Renders `sections/a` with strict names and with the product `shirt` in the data.
fn render(theme: &[(&str, &str)], data: &str) -> Rendered {
    render_with(theme, data, true)
}

fn render_with(theme: &[(&str, &str)], data: &str, strict_names: bool) -> Rendered {
    let shared = Shared {
        data: store(data).unwrap(),
        shopify_filters: reference_list().filter_names(),
        shopify_tags: vec!["form".to_string()],
        ..files(theme)
    };
    let mut question = strict("sections/a", json!({}));
    question.strict_names = strict_names;
    let product = shared.data.object("product", "shirt").unwrap();
    question.globals.insert("product".to_string(), product);
    let mut results = engine().render_all(&shared, &[question]).unwrap();
    results.remove(0).unwrap()
}

fn unknown(name: &str, line: usize, cause: &str) -> UnknownValue {
    UnknownValue {
        name: name.to_string(),
        line: Some(line),
        cause: cause.to_string(),
    }
}

const SHIRT: &str = r#"{ "product": { "shirt": { "title": "Shirt", "price": 100 } } }"#;

/// The filter `payment_terms` stays unknown, because Shopify doesn't document its output.
#[test]
fn an_unknown_value_leaves_the_rest_and_is_counted_once() {
    for (text, printed) in [
        ("{{ 1 | payment_terms }}", "MARK"),
        ("{{ 1 | payment_terms | plus: 1 | json }}", "MARK"),
        (
            "{% assign x = 1 | payment_terms %}{{ x }}{{ x.size }}",
            "MARKMARK",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% if x %}yes{% else %}no{% endif %}",
            "yes",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% if x == blank %}no{% else %}yes{% endif %}",
            "yes",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% if x > 5 and 5 != x %}yes{% endif %}",
            "yes",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% if 'abc' contains x %}yes{% endif %}",
            "yes",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% case x %}{% when 1 %}yes{% endcase %}",
            "yes",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% for i in x %}{{ i }}!{% endfor %}",
            "MARK!",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% for i in (1..x) %}{{ i }}!{% endfor %}",
            "MARK!",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% for i in (1..3) limit: x %}no{% endfor %}",
            "MARK",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% cycle x, 'b' %}",
            "MARK",
        ),
        (
            "{% assign x = 1 | payment_terms %}{{ 1 | plus: x }}{{ x | times: 2 }}",
            "MARKMARK",
        ),
        (
            "{% assign x = 1 | payment_terms %}{{ x | default: 'no' }}{{ 'a' | default: x }}",
            "MARKa",
        ),
        (
            "{% assign x = 1 | payment_terms %}{{ 'a' | append: x | upcase }}",
            "aMARK",
        ),
        (
            "{% capture x %}a{{ 1 | payment_terms }}{% endcapture %}{{ x }}{{ x | size }}",
            "aMARKaMARK",
        ),
        (
            "{% capture x %}a{{ 1 | payment_terms }}{% endcapture %}{% if x == 'a' %}yes{% endif %}",
            "yes",
        ),
        ("{% assign x = 1 | payment_terms %}{{ product[x] }}", "MARK"),
        (
            "{% assign x = 1 | payment_terms %}{% render 'b', y: x %}",
            "MARKyes",
        ),
        (
            "{% assign x = 1 | payment_terms %}{% render 'b' for x as y %}",
            "MARKyes",
        ),
        // In a loop it's still one place.
        (
            "{% for i in (1..2) %}{{ i | payment_terms }}{% endfor %}",
            "MARKMARK",
        ),
    ] {
        let theme = [
            ("sections/a.liquid", &*format!("before {text} after")),
            ("snippets/b.liquid", "{{ y }}{% if y.z > 1 %}yes{% endif %}"),
        ];
        let rendered = render(&theme, SHIRT);
        let printed = printed.replace("MARK", "[unknown: the filter payment_terms]");
        assert_eq!(rendered.text, format!("before {printed} after"), "{text}");
        assert_eq!(rendered.errors, [], "{text}");
        let expected = [unknown("sections/a", 1, "the filter payment_terms")];
        assert_eq!(rendered.unknown_values, expected, "{text}");
    }
}

/// An unknown value nearby doesn't hide them.
#[test]
fn mistakes_beside_an_unknown_value_are_reported() {
    let text = "{% assign x = 1 | payment_terms %}{% if x and levle %}{% endif %}\n\
                {{ x | shout }}\n\
                {% if x %}{{ 1 | divided_by: 0 }}{% endif %}";
    let rendered = render(&[("sections/a.liquid", text)], SHIRT);
    let expected = [
        error("sections/a", 1, "undefined variable levle"),
        error("sections/a", 2, "undefined filter shout"),
        error("sections/a", 3, "divided by 0"),
    ];
    assert_eq!(rendered.errors, expected);
}

#[test]
fn a_tag_that_is_not_built_is_unknown_and_its_content_renders() {
    let text = "{% if false %}{% form 'x' %}{% endform %}{% endif %}\n\
                {% form 'x' %}in{{ form.errors }}{% endform %}{% sparkle %}";
    let rendered = render(&[("sections/a.liquid", text)], SHIRT);
    let mark = "[unknown: the tag form]";
    let printed = format!("\n{mark}in{mark}Liquid syntax error");
    assert!(rendered.text.starts_with(&printed), "{}", rendered.text);
    let expected = error("sections/a", 2, "Unknown tag 'sparkle'");
    assert_eq!(rendered.errors, [expected]);
    let expected = unknown("sections/a", 2, "the tag form");
    assert_eq!(rendered.unknown_values, [expected]);
}

#[test]
fn a_property_is_misspelled_or_only_left_out_of_the_data() {
    let theme = [
        (
            "sections/a.liquid",
            "{{ product.title }}\n{% render 'b', item: product %}",
        ),
        (
            "snippets/b.liquid",
            "{{ item.titel }}\n{{ item.vendor }}{% render 'c', item: item %}",
        ),
        (
            "snippets/c.liquid",
            "\n\n{{ item.pirce }}{{ item.collections.first.title }}",
        ),
    ];
    let rendered = render(&theme, SHIRT);
    let expected = [
        error("snippets/b", 1, "undefined property titel"),
        error("snippets/c", 3, "undefined property pirce"),
    ];
    assert_eq!(rendered.errors, expected);
    let expected = [
        unknown("snippets/b", 2, "product.vendor isn't in the data"),
        unknown("snippets/c", 3, "product.collections isn't in the data"),
    ];
    assert_eq!(rendered.unknown_values, expected);

    // Without strict names nobody reports it, so it can't pass for nothing.
    let rendered = render_with(&theme, SHIRT, false);
    assert_eq!(rendered.errors, []);
    let expected = unknown("snippets/b", 1, "Shopify's list doesn't have product.titel");
    assert_eq!(rendered.unknown_values[0], expected);
}

#[test]
fn what_shopifys_list_may_lack_is_unknown() {
    let text = "{{ cart.total_discounts }}\n{{ cart.attributes.gift }}\n{{ shop.name }}\n\
                {{ collections.sale.title }}\n{{ collections.size }}\n{{ product.metafields.a.b }}";
    let data = r#"{
        "product": { "shirt": { "metafields": {} } },
        "globals": { "cart": { "attributes": null } }
    }"#;
    let rendered = render(&[("sections/a.liquid", text)], data);
    assert_eq!(rendered.errors, []);
    let expected = [
        unknown(
            "sections/a",
            1,
            "Shopify's list doesn't say whether cart.total_discounts exists",
        ),
        unknown("sections/a", 3, "shop isn't in the data"),
        unknown("sections/a", 4, "the data has no collection sale"),
        unknown(
            "sections/a",
            6,
            "Shopify's list doesn't say whether metafields.a exists",
        ),
    ];
    assert_eq!(rendered.unknown_values, expected);
}

#[test]
fn lists_of_objects_with_unknown_properties() {
    let text = "{{ collections | map: 'title' | join: ',' }}\n\
                {{ collections | where: 'title', 'Summer' | size }}\n\
                {{ collections | sort: 'title' | size }}\n\
                {{ collections | where: 'handle', 'b' | map: 'handle' }}\n\
                {{ collections | size }}{{ collections.first.handle }}";
    let data = r#"{
        "product": { "shirt": {} },
        "collection": { "a": { "title": "Summer" }, "b": {} }
    }"#;
    let rendered = render(&[("sections/a.liquid", text)], data);
    let mark = "[unknown: collection.title isn't in the data]";
    let expected = format!("Summer,{mark}\n{mark}\n{mark}\nb\n2a");
    assert_eq!(rendered.text, expected);
    let expected =
        [1, 2, 3].map(|line| unknown("sections/a", line, "collection.title isn't in the data"));
    assert_eq!(rendered.unknown_values, expected);
}

#[test]
fn objects_compare_with_each_other_but_not_with_texts() {
    let text = "{% if product == collections.all.products.first %}same{% endif %}\n\
                {% if product == collections.all.products.last %}{% else %}other{% endif %}\n\
                {% if product == blank or product == nil %}{% else %}there{% endif %}\n\
                {% if product == 'shirt' %}unknown{% endif %}";
    let data = r#"{
        "product": { "shirt": { "id": 1 }, "hat": { "id": 2 } },
        "collection": { "all": { "products": [{ "$handle": "shirt" }, { "$handle": "hat" }] } }
    }"#;
    let rendered = render(&[("sections/a.liquid", text)], data);
    assert_eq!(rendered.text, "same\nother\nthere\nunknown");
    let expected = unknown("sections/a", 4, "how product compares with something else");
    assert_eq!(rendered.unknown_values, [expected]);
}

#[test]
fn a_mistake_in_the_data_has_its_line() {
    let data = r#"{
        "product": {
            "shirt": {
                "titel": "Shirt",
                "collections": [{ "$handle": "sale" }],
                "featured_media": { "$type": "image", "widht": 5 }
            }
        },
        "prodct": { "hat": {} },
        "globals": { "shpo": {}, "shop": { "metafields": { "a": {} } } }
    }"#;
    let mistakes = store(data).err().unwrap();
    let expected = [
        "4: `product` has no property `titel`",
        "5: the data has no `collection/sale`",
        "6: `image` has no property `widht`",
        "9: Shopify has no object `prodct`",
        "10: Shopify has no variable `shpo`",
        "10: Shopify's list doesn't say what this object is. Add it as `$type`, such as \"product\"",
    ];
    let expected = expected.map(|text| format!("tests/store/data.json:{text}"));
    let mistakes: Vec<String> = mistakes.iter().map(ToString::to_string).collect();
    assert_eq!(mistakes, expected);

    let broken = store("{\n  \"product\": {\n").err().unwrap();
    assert_eq!(broken[0].line, 3, "{broken:?}");
}

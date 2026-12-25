//! What happens with a value that gate can't know, and with the store's data.

use std::path::Path;

use serde_json::json;

use super::store::DataMistake;
use super::store::Store;
use super::tests::{engine, error, files, missing_property, strict};
use super::{ErrorKind, Rendered, Shared, UnknownValue};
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
        shopify_tags: vec!["partial".to_string()],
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
            "{% assign x = 1 | payment_terms %}{% assign list = '' | split: ',' %}\
             {% if list contains x %}yes{% else %}no{% endif %}",
            "no",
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
            "{% assign x = 1 | payment_terms %}{% cycle x, 'b' %}{% cycle x: 'a', 'b' %}",
            "MARKMARK",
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
        (
            "{% assign x = 1 | payment_terms %}{{ product[x] }}{{ collections[x].title }}",
            "MARKMARK",
        ),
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

/// For `case`, at most one of the branches that may match would run on Shopify.
#[test]
fn a_case_with_an_unknown_value_runs_one_branch() {
    let text = "{% assign x = 1 | payment_terms %}\
                {% case x %}{% when 'a', 'b' %}T{% when 'c' %}U{% else %}V{% endcase %}\
                {% case 'a' %}{% when 'b' %}T{% when x %}U{% when 'a' %}V{% endcase %}\
                {% case 'a' %}{% when 'a' %}T{% when x %}U{% endcase %}";
    let rendered = render(&[("sections/a.liquid", text)], SHIRT);
    assert_eq!(rendered.text, "TUT");
}

#[test]
fn loops_over_an_unknown_value_run_once() {
    let loops = "{% assign x = 1 | payment_terms %}\
                 {% for i in x offset: 1 %}{{ forloop.last }}{% break %}{% else %}no{% endfor %}\n\
                 {% tablerow i in x offset: 1 %}{{ tablerowloop.length }}{% endtablerow %}\
                 {% render 'b' for x as y %}\n\
                 {% for i in x %}{% for j in (1..1) %}{{ forloop.parentloop.last }}{% endfor %}{% endfor %}";
    let theme = [
        ("sections/a.liquid", loops),
        ("snippets/b.liquid", "{{ forloop.last }}"),
    ];
    let rendered = render(&theme, SHIRT);
    let mark = "[unknown: the filter payment_terms]";
    let row = format!("<tr class=\"row1\">\n<td class=\"col1\">{mark}</td></tr>\n");
    assert_eq!(rendered.text, format!("{mark}\n{row}{mark}\n{mark}"));
}

/// A caller can't take a page for complete when one of these is in it.
#[test]
fn conditions_and_loops_that_an_unknown_value_decides_are_listed() {
    let text = "{% assign x = 1 | payment_terms %}\n\
                {% if x %}{% endif %}\n\
                {% unless x == blank %}{% endunless %}\n\
                {% if x and product %}{% endif %}\n\
                {% if x == nil or false %}{% endif %}\n\
                {% case x %}{% when 'a' %}{% endcase %}\n\
                {% if x and false %}{% endif %}\n\
                {% if product or x %}{% endif %}\n\
                {% if x == nil or product %}{% endif %}\n\
                {% for i in x %}{% assign n = n | plus: 1 %}{% endfor %}\n\
                {% for i in (1..2) limit: x %}{% endfor %}\n\
                {% tablerow i in x %}{% endtablerow %}\n\
                {% tablerow i in (1..2) cols: x %}{% endtablerow %}\n\
                {% render 'b' for x as y %}\n\
                {% include 'b' for x as y %}\n\
                {% render 'b' with x as y %}";
    let theme = [("sections/a.liquid", text), ("snippets/b.liquid", "b")];
    let rendered = render(&theme, SHIRT);
    let lines: Vec<Option<usize>> = rendered
        .undecided_places
        .iter()
        .map(|one| one.line)
        .collect();
    // Those from 7 to 9 have the same answer, whatever `x` is. The rest are loops,
    // except the last line, which renders its snippet once either way.
    assert_eq!(lines, [2, 3, 4, 5, 6, 10, 11, 12, 13, 14, 15].map(Some));
}

/// The gem's filters would make a text or a number of an object, or take an unknown item
/// for one that's there.
#[test]
fn filters_do_not_hide_what_is_unknown() {
    let cases = [
        (
            "{% assign x = product | split: ',' %}{{ x.size }}",
            "what product prints",
        ),
        ("{{ product | truncate: 5 }}", "what product prints"),
        ("{{ product | slice: 0, 3 }}", "what product prints"),
        ("{{ 'a' | replace: 'a', product }}", "what product prints"),
        ("{{ product | plus: 1 }}", "plus with product"),
        (
            "{{ product.media | reject: 'src', product | size }}",
            "how product compares with something else",
        ),
        (
            "{{ collections | map: 'title' | compact | size }}",
            "collection.title isn't in the data",
        ),
    ];
    let data = r#"{
        "product": { "shirt": { "media": [{ "$type": "image", "src": "a.jpg" }] } },
        "collection": { "a": {} }
    }"#;
    for (text, cause) in cases {
        let rendered = render(&[("sections/a.liquid", text)], data);
        assert_eq!(rendered.text, format!("[unknown: {cause}]"), "{text}");
        assert_eq!(rendered.unknown_values, [unknown("sections/a", 1, cause)]);
    }
}

/// <https://shopify.dev/docs/api/liquid/objects/cart#cart-empty>
#[test]
fn a_cart_can_be_empty() {
    let text = "{% if cart == empty %}yes{% else %}no{% endif %}\
                {% if cart != empty %}yes{% else %}no{% endif %}\
                {% if cart == nil %}yes{% endif %}";
    for (cart, printed, conditions) in [
        (r#"{ "empty?": true }"#, "yesno", 0),
        (r#"{ "empty?": false }"#, "noyes", 0),
        ("{}", "yesyes", 1),
    ] {
        let data =
            format!(r#"{{ "product": {{ "shirt": {{}} }}, "globals": {{ "cart": {cart} }} }}"#);
        let rendered = render(&[("sections/a.liquid", text)], &data);
        assert_eq!(rendered.text, printed, "{cart}");
        assert_eq!(rendered.undecided_places.len(), conditions, "{cart}");
    }
}

#[test]
fn snippets_know_the_same_filters() {
    let theme = [
        ("sections/a.liquid", "{% render 'b' %}"),
        (
            "snippets/b.liquid",
            "{{ 1 | shout }}{{ section.id }}{{ block.id }}",
        ),
    ];
    let rendered = render(&theme, SHIRT);
    let expected = error("snippets/b", 1, "undefined filter shout");
    assert_eq!(rendered.errors, [expected]);
    // A snippet has these two when a section or block renders it.
    let expected = ["section", "block"]
        .map(|name| unknown("snippets/b", 1, &format!("{name} isn't in the data")));
    assert_eq!(rendered.unknown_values, expected);
}

/// An unknown value nearby doesn't hide them.
#[test]
fn mistakes_beside_an_unknown_value_are_reported() {
    let text = "{% assign x = 1 | payment_terms %}{% if x and levle %}{% endif %}\n\
                {{ x | shout }}\n\
                {{ x }}{{ 1 | divided_by: 0 }}";
    let rendered = render(&[("sections/a.liquid", text)], SHIRT);
    let expected = [
        error("sections/a", 1, "undefined variable levle"),
        error("sections/a", 2, "undefined filter shout"),
        error("sections/a", 3, "divided by 0"),
    ];
    assert_eq!(rendered.errors, expected);
}

/// Shopify may never come there with the values that the page has here. What doesn't depend on
/// a value is a mistake anyway.
#[test]
fn errors_behind_an_undecided_condition() {
    let unknown_x = "{% assign x = 1 | payment_terms %}";
    let bad = "{{ 1 | divided_by: 0 }}";
    let cases = [
        "{% if x %}BAD{% endif %}",
        "{% if x == nil %}{% else %}BAD{% endif %}",
        "{% unless x == nil %}{% if true %}BAD{% endif %}{% endunless %}",
        "{% case x %}{% when 1 %}BAD{% endcase %}",
        "{% for y in x %}BAD{% endfor %}",
        "{% if x %}{% render 'b' %}{% endif %}",
        // Through a name that was set there, also in a branch that didn't run here.
        "{% if x %}{% assign y = 1 %}{% endif %}{% if y %}BAD{% endif %}",
        "{% assign y = 1 %}{% if x == nil %}{% assign y = 2 %}{% endif %}{% if y == 1 %}BAD{% endif %}",
        "{% if x %}{% assign y = 1 %}{% endif %}{% assign z = y %}{% if z %}BAD{% endif %}",
        "{% if x %}{% capture y %}1{% endcapture %}{% endif %}{% if y == '1' %}BAD{% endif %}",
        // The rest of the loop, when it may have ended before.
        "{% for i in (1..2) %}{% unless x %}{% continue %}{% endunless %}BAD{% endfor %}",
        "{% for i in (1..2) %}{% if i %}{% if x == nil %}{% break %}{% endif %}{% endif %}BAD{% endfor %}",
    ];
    let cause = "an error behind a condition or loop that an unknown value decided";
    for case in cases {
        let text = format!("{unknown_x}{}", case.replace("BAD", bad));
        let theme = [
            ("sections/a.liquid", text.as_str()),
            ("snippets/b.liquid", bad),
        ];
        let rendered = render(&theme, SHIRT);
        assert_eq!(rendered.errors, [], "{case}");
        let last = rendered.unknown_values.last().unwrap();
        assert_eq!(last.cause, cause, "{case}");
    }

    // After the condition, and with a name that is known again.
    for case in [
        "{% if x %}{% endif %}BAD",
        "{% if x %}{% assign y = 1 %}{% endif %}{% assign y = 2 %}{% if y %}BAD{% endif %}",
        "{% if true or x %}BAD{% endif %}",
        "{% for i in (1..2) %}{% unless x %}{% break %}{% endunless %}{% endfor %}BAD",
        "{% if x %}{% for i in (1..2) %}{% break %}{% endfor %}{% endif %}BAD",
    ] {
        let text = format!("{unknown_x}{}", case.replace("BAD", bad));
        let rendered = render(&[("sections/a.liquid", &text)], SHIRT);
        assert_eq!(
            rendered.errors,
            [error("sections/a", 1, "divided by 0")],
            "{case}"
        );
    }

    let text = format!("{unknown_x}{{% if x %}}{{{{ 1 | shout }}}}{{% render 'b' %}}{{% endif %}}");
    let theme = [
        ("sections/a.liquid", text.as_str()),
        ("snippets/b.liquid", "{{ 'a }}"),
    ];
    let messages = render(&theme, SHIRT)
        .errors
        .into_iter()
        .map(|error| error.message);
    let messages: Vec<String> = messages.collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
}

/// The gem leaves out the message of a tag that never prints, and Shopify runs the gem.
#[test]
fn errors_that_shopify_does_not_print() {
    let silent = |name: Option<&str>| ErrorKind::Silent(name.map(str::to_string));
    let captured = || ErrorKind::Captured("y".to_string());
    let bad = "{{ 1 | divided_by: 0 }}";
    let cases = [
        (
            "{% assign y = 5 %}{% assign y = 1 | divided_by: 0 %}{{ y }}",
            "5",
            silent(Some("y")),
        ),
        (
            "{% if 1 > 'a' %} {% assign y = 1 %} {% endif %}",
            "",
            silent(None),
        ),
        ("{% capture y %}BAD{% endcapture %}", "", captured()),
        (
            "{% capture y %}{% render 'b' %}{% endcapture %}",
            "",
            captured(),
        ),
    ];
    for (text, printed, kind) in cases {
        let text = text.replace("BAD", bad);
        let theme = [
            ("sections/a.liquid", text.as_str()),
            ("snippets/b.liquid", bad),
        ];
        let rendered = render(&theme, SHIRT);
        assert_eq!(rendered.text, printed, "{text}");
        let kinds: Vec<ErrorKind> = rendered.errors.into_iter().map(|one| one.kind).collect();
        assert_eq!(kinds, [kind], "{text}");
    }

    for text in [
        "{% if 1 > 'a' %}text{% endif %}",
        "{% capture y %}BAD{% endcapture %}<p>{{ y | strip }}</p>",
        "{% capture y %}BAD{% endcapture %}{% capture z %}{{ y }}{% endcapture %}{{ z }}",
    ] {
        let text = text.replace("BAD", bad);
        let rendered = render(&[("sections/a.liquid", &text)], SHIRT);
        assert!(rendered.text.contains("Liquid error"), "{text}");
        let kinds: Vec<ErrorKind> = rendered.errors.into_iter().map(|one| one.kind).collect();
        assert_eq!(kinds, [ErrorKind::Liquid], "{text}");
    }

    // With letters beyond ASCII in the message and in what is printed after it.
    let text = "{% capture y %}{% render 'b' %}{% endcapture %}{{ 'Größe' }}";
    let theme = [
        ("sections/a.liquid", text),
        ("snippets/b.liquid", "{{ 'Größe }}"),
    ];
    let rendered = render(&theme, SHIRT);
    assert_eq!(rendered.text, "Größe");
    assert_eq!(rendered.errors.len(), 1, "{:?}", rendered.errors);
}

#[test]
fn a_tag_that_is_not_built_is_unknown_and_its_content_renders() {
    let text = "{% if false %}{% partial 'x' %}{% endpartial %}{% endif %}\n\
                {% partial 'x' %}in{% endpartial %}{% sparkle %}";
    let rendered = render(&[("sections/a.liquid", text)], SHIRT);
    let mark = "[unknown: the tag partial]";
    let printed = format!("\n{mark}inLiquid syntax error");
    assert!(rendered.text.starts_with(&printed), "{}", rendered.text);
    let expected = error("sections/a", 2, "Unknown tag 'sparkle'");
    assert_eq!(rendered.errors, [expected]);
    let expected = unknown("sections/a", 2, "the tag partial");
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
        missing_property("snippets/b", 1, "titel", "the object `product`"),
        missing_property("snippets/c", 3, "pirce", "the object `product`"),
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
                {{ collections | size }}{{ collections.first.handle }}\
                {% assign titles = collections | map: 'title' %}{{ titles | concat: titles | size }}";
    let data = r#"{
        "product": { "shirt": {} },
        "collection": { "a": { "title": "Summer" }, "b": {} }
    }"#;
    let rendered = render(&[("sections/a.liquid", text)], data);
    let mark = "[unknown: collection.title isn't in the data]";
    let expected = format!("Summer,{mark}\n{mark}\n{mark}\nb\n2a4");
    assert_eq!(rendered.text, expected);
    let expected =
        [1, 2, 3, 5].map(|line| unknown("sections/a", line, "collection.title isn't in the data"));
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

    let data = r#"{
        "product": {
            "shirt": {
                "featured_image": { "$type": "cart" },
                "vendor": { "$type": 5 },
                "price": "10.00",
                "media": [{ "$type": "image" }, { "$type": "product" }],
                "selected_variant": "small",
                "tags": ["blue"],
                "collections": [{
                    "$handle": "sale"
                }]
            },
            "hat": "a hat"
        }
    }"#;
    let mistakes = store(data).err().unwrap();
    let expected = [
        "4: this has to be an object of the type `image`, not `cart`",
        "5: this has to be a text, not an object",
        "6: this has to be a number, not a text",
        "7: this has to be an object of the type `media`, not `product`",
        "8: this has to be an object of the type `variant`, not a text",
        "11: the data has no `collection/sale`",
        "14: this has to be an object of the type `product`, not a text",
    ];
    let expected = expected.map(|text| format!("tests/store/data.json:{text}"));
    let mistakes: Vec<String> = mistakes.iter().map(ToString::to_string).collect();
    assert_eq!(mistakes, expected);

    // Some editors put this mark at the start of a file.
    assert!(store(&format!("\u{feff}{SHIRT}")).is_ok());
    let broken = store("{\n  \"product\": {\n").err().unwrap();
    assert_eq!(broken[0].line, 3, "{broken:?}");
}

/// `{ "$handle": ... }` with other properties beside it.
#[test]
fn an_object_can_be_a_changed_copy_of_another() {
    let data = r#"{
        "product": {
            "shirt": {
                "id": 1, "title": "Shirt", "url": "/products/shirt", "available": true,
                "variants": [{ "$handle": "small" }]
            },
            "sold-out-shirt": { "$handle": "shirt", "available": false },
            "sold-out-hat": { "$handle": "sold-out-shirt", "title": "Hat" },
            "tent": { "variants": [{ "$handle": "large" }] }
        },
        "variant": {
            "small": { "title": "Small", "id": 18, "url": "/products/shirt?variant=18" },
            "large": { "$handle": "small", "title": "Large" }
        },
        "globals": {
            "collection": { "products": [
                { "$handle": "shirt", "variants": [{ "$handle": "small", "title": "S" }] }
            ] }
        }
    }"#;
    let line =
        "{{ p.title }} {{ p.handle }} {{ p.url }} {{ p.available }} {{ p.variants[0].title }}";
    let text = format!(
        "{{% assign hat = all_products['sold-out-hat'] %}}{}\n\
         {{% assign shirt = collection.products[0] %}}{}\n\
         {{% if hat != product and shirt == product %}}right{{% endif %}}\n\
         {{% assign tent = all_products['tent'].variants[0] %}}{{{{ tent.id }}}} {{{{ tent.url }}}}",
        line.replace("p.", "hat."),
        line.replace("p.", "shirt.")
    );
    let rendered = render(&[("sections/a.liquid", &text)], data);
    let expected = "Hat sold-out-hat /products/sold-out-hat false Small\n\
                    Shirt shirt /products/shirt true S\n";
    // The address has the ID of the copy.
    let (before, tent) = rendered.text.rsplit_once('\n').unwrap();
    assert_eq!(before, format!("{expected}right"));
    let (id, address) = tent.split_once(' ').unwrap();
    assert_ne!(id, "18");
    assert_eq!(address, format!("/products/shirt?variant={id}"));

    let data = r#"{ "product": {
        "a": { "$handle": "b" },
        "b": { "variants": [{ "product": { "$handle": "a", "title": "A" } }] }
    } }"#;
    let mistakes = store(data).err().unwrap();
    let mistakes: Vec<String> = mistakes.iter().map(ToString::to_string).collect();
    let expected = [
        "tests/store/data.json:2: `product/a` would need a copy of itself",
        "tests/store/data.json:3: `product/b` would need a copy of itself",
    ];
    assert_eq!(mistakes, expected);
}

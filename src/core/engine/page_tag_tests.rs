//! The tags `form` and `paginate` and what they give to the code inside them. The HTML is
//! that of Shopify's documentation, with the names and numbers of the sample store.

use serde_json::json;

use super::store::sample::sample_store;
use super::tests::{engine, files, strict};
use super::unknown_tests::reference_list;
use super::{Rendered, Shared};

/// Renders each text on its own on the page of the collection `all-products`, which has
/// four products.
fn render_each(texts: &[&str]) -> Vec<Rendered> {
    let names: Vec<String> = (0..texts.len()).map(|i| format!("sections/{i}")).collect();
    let mut shared = Shared {
        data: sample_store(&reference_list()).unwrap(),
        shopify_filters: reference_list().filter_names(),
        ..files(&[])
    };
    let mut questions = Vec::new();
    for (name, text) in names.iter().zip(texts) {
        shared
            .files
            .insert(format!("{name}.liquid"), text.to_string());
        let mut question = strict(name, json!({}));
        for (kind, handle) in [
            ("collection", "all-products"),
            ("product", "linen-shirt"),
            ("article", "journal/washing-linen"),
        ] {
            let object = shared.data.object(kind, handle).unwrap();
            question.globals.insert(kind.to_string(), object);
        }
        let request = json!({ "path": "/collections/all-products" });
        question.globals.insert("request".to_string(), request);
        questions.push(question);
    }
    let results = engine().render_all(&shared, &questions).unwrap();
    results.into_iter().map(Result::unwrap).collect()
}

/// Each text with what it has to print. `[unknown]` stands for any unknown value.
fn expect(cases: &[(&str, &str)]) {
    let texts: Vec<&str> = cases.iter().map(|(text, _)| *text).collect();
    for (rendered, (text, expected)) in render_each(&texts).iter().zip(cases) {
        let mut printed = String::new();
        let mut parts = rendered.text.split("[unknown: ");
        printed.push_str(parts.next().unwrap());
        for part in parts {
            printed.push_str("[unknown]");
            printed.push_str(part.split_once(']').unwrap().1);
        }
        assert_eq!(printed, *expected, "{text}: {}", rendered.text);
        assert_eq!(rendered.errors, [], "{text}");
    }
}

/// <https://shopify.dev/docs/api/liquid/tags/form>
#[test]
fn forms_have_the_documented_html() {
    expect(&[
        (
            "{% form 'cart', cart %}in{% endform %}",
            "<form method=\"post\" action=\"/cart\" id=\"cart_form\" accept-charset=\"UTF-8\" \
             class=\"shopify-cart-form\" enctype=\"multipart/form-data\">\
             <input type=\"hidden\" name=\"form_type\" value=\"cart\" />\
             <input type=\"hidden\" name=\"utf8\" value=\"✓\" />in</form>",
        ),
        (
            "{% form 'contact', id: 'mine', class: 'wide', data-x: '1', return_to: '/' %}{% endform %}",
            "<form method=\"post\" action=\"[unknown]\" id=\"mine\" \
             accept-charset=\"UTF-8\" class=\"wide\" data-x=\"1\">\
             <input type=\"hidden\" name=\"form_type\" value=\"contact\" />\
             <input type=\"hidden\" name=\"utf8\" value=\"✓\" />\
             <input type=\"hidden\" name=\"return_to\" value=\"/\" /></form>",
        ),
        (
            "{% form 'localization' %}{% endform %}",
            "<form method=\"post\" action=\"/localization\" id=\"localization_form\" \
             accept-charset=\"UTF-8\" class=\"shopify-localization-form\" \
             enctype=\"multipart/form-data\">\
             <input type=\"hidden\" name=\"form_type\" value=\"localization\" />\
             <input type=\"hidden\" name=\"utf8\" value=\"✓\" />\
             <input type=\"hidden\" name=\"_method\" value=\"put\" />\
             <input type=\"hidden\" name=\"return_to\" value=\"/collections/all-products\" /></form>",
        ),
        (
            "{% form 'recover_customer_password' %}{% endform %}",
            "<form method=\"post\" action=\"/account/recover\" accept-charset=\"UTF-8\">\
             <input type=\"hidden\" name=\"form_type\" value=\"recover_customer_password\" />\
             <input type=\"hidden\" name=\"utf8\" value=\"✓\" /></form>",
        ),
    ]);
}

#[test]
fn a_form_knows_what_it_is_about_and_that_nothing_was_sent() {
    expect(&[
        (
            "{% form 'contact' %}{% if form.errors or form.posted_successfully? %}no{% endif %}\
             {{ form.errors | default_errors }}|{{ form.email }}{% endform %}",
            "<form method=\"post\" action=\"/contact#contact_form\" id=\"contact_form\" \
             accept-charset=\"UTF-8\" class=\"contact-form\">\
             <input type=\"hidden\" name=\"form_type\" value=\"contact\" />\
             <input type=\"hidden\" name=\"utf8\" value=\"✓\" />|[unknown]</form>",
        ),
        // Neither the type nor what may stand in the tag is documented.
        (
            "{% form 'x' %}{{ form.errors }}{% endform %}",
            "[unknown][unknown]",
        ),
        ("{% form , %}in{% endform %}", "[unknown]in"),
    ]);

    let about = [
        (
            "{% form 'product' %}{% endform %}",
            "name=\"product-id\" value=\"[unknown",
        ),
        (
            "{% form 'new_comment', article %}{% endform %}",
            "/comments#comment_form\"",
        ),
        (
            "{% form 'customer_address', customer.new_address %}{% endform %}",
            "[unknown",
        ),
    ];
    let texts = about.map(|(text, _)| text);
    for (rendered, (text, part)) in render_each(&texts).iter().zip(about) {
        assert!(rendered.text.contains(part), "{text}: {}", rendered.text);
        assert_eq!(rendered.errors, [], "{text}");
    }
}

/// The number in the two IDs is the product's.
/// <https://shopify.dev/docs/api/liquid/tags/form#form-product>
#[test]
fn a_product_form_has_the_product_in_it() {
    let rendered = render_each(&[
        "{{ product.id }}",
        "{% form 'product', product, novalidate: true %}in{% endform %}",
    ]);
    let id = &rendered[0].text;
    assert!(id.parse::<u64>().is_ok(), "{id}");
    let expected = format!(
        "<form method=\"post\" action=\"/cart/add\" id=\"product_form_{id}\" \
         accept-charset=\"UTF-8\" class=\"shopify-product-form\" enctype=\"multipart/form-data\" \
         novalidate=\"[unknown: the attribute novalidate with true]\">\
         <input type=\"hidden\" name=\"form_type\" value=\"product\" />\
         <input type=\"hidden\" name=\"utf8\" value=\"✓\" />in\
         <input type=\"hidden\" name=\"product-id\" value=\"{id}\" /></form>"
    );
    assert_eq!(rendered[1].text, expected);
}

/// <https://shopify.dev/docs/api/liquid/tags/paginate>, with
/// <https://shopify.dev/docs/api/liquid/filters/default_pagination>
#[test]
fn a_list_has_the_items_of_the_first_page() {
    let path = "/collections/all-products?page";
    expect(&[
        (
            "{% paginate collection.products by 3 %}{{ collection.products.size }} \
             {{ paginate.items }} {{ paginate.pages }} {{ paginate.current_page }} \
             {{ paginate.page_size }} {{ paginate.page_param }} \
             {% if paginate.previous %}no{% endif %}{{ paginate.next.url }}{% endpaginate %} \
             {{ collection.products.size }}",
            &format!("3 8 3 1 3 page {path}=2 8"),
        ),
        (
            "{% paginate collection.products by 4 %}{{ paginate | default_pagination: next: 'On', \
             anchor: 'list' }}{% endpaginate %}",
            &format!(
                "<span class=\"page current\">1</span> \
                 <span class=\"page\"><a href=\"{path}=2#list\" title=\"\">2</a></span> \
                 <span class=\"next\"><a href=\"{path}=2#list\" title=\"\">On</a></span>"
            ),
        ),
        (
            "{% paginate collection.products by 4 %}{% for part in paginate.parts %}\
             {{ part.title }}{{ part.is_link }} {% endfor %}{% endpaginate %}",
            "1false 2true ",
        ),
        // Links to more pages than the examples have, or with a window, aren't documented.
        (
            "{% paginate collection.products by 1, window_size: 1 %}\
             {{ paginate | default_pagination }}{% endpaginate %}",
            "[unknown]",
        ),
        (
            "{% paginate collection.products by 50 %}{{ paginate.pages }}\
             {% if paginate.next %}no{% endif %}{% endpaginate %}",
            "1",
        ),
        (
            "{% paginate collections by 2 %}{% for one in collections %}{{ one.handle }} \
             {% endfor %}{% endpaginate %}{{ collections.size }}",
            "all-products coming-soon 4",
        ),
        (
            "{% paginate collection.tags by 2 %}{{ paginate.pages }}{% endpaginate %}",
            "[unknown]",
        ),
        (
            "{% paginate collection.products by 300 %}{{ paginate.pages }}{% endpaginate %}",
            "[unknown]",
        ),
    ]);
}

/// How long the list on the page is depends on the number, so nothing in it is known.
#[test]
fn a_list_with_an_unknown_page_size_is_unknown_inside_the_tag() {
    let sizes = ["by 300", "by '2'", "by product.metafields.a.b", "by", ""];
    for list in ["collection.products", "collections"] {
        for size in sizes {
            let text = format!(
                "{{% paginate {list} {size} %}}{{% for one in {list} %}}x{{% endfor %}}\
                 {{{{ {list} | size }}}}{{% endpaginate %}}{{{{ {list}.size }}}}"
            );
            let rendered = render_each(&[&text]).remove(0);
            assert_eq!(rendered.undecided_places.len(), 1, "{text}: {rendered:?}");
            assert_eq!(rendered.outputs.unknown, 1, "{text}: {rendered:?}");
            assert_eq!(rendered.outputs.known, 1, "{text}: {rendered:?}");
            assert_eq!(rendered.errors, [], "{text}");
        }
    }
}

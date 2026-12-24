//! Shopify's own tests of its type system, from `TypeSystem.spec.ts` at 2c67a54. Above
//! each test stands the title that it has there. 38 of the 44 are here.
//!
//! These have another result on purpose, and say why: "for %s settings", "uses the
//! widened fallback type for %s", "does not treat an enum as an array", "should support
//! path-contextual variable types", but only for `locale`, and "should support basic liquid
//! doc params type: ${docParamType}", but only for `string`. The tests of texts that are
//! written out in a `{% doc %}` expect a text: no check needs to know which texts are
//! allowed.
//!
//! Left out, 6:
//! - "makes each setting ID available once, and never the setting type value" and
//!   "makes content available as a string variable" list the names that an editor can
//!   offer, which gate doesn't do. The types of these names are in the other tests.
//! - "widens a default assignment without changing the documented enum" does the same.
//!   Its types are in `a_default_can_give_either_type`.
//! - "should convert metafield definitions into types", "should group metafield
//!   definitions by namespace" and "should have `metafield_x_array` return_type for
//!   array of references" look at the object map that Shopify's code builds, which gate
//!   doesn't. What those types are is tested in `metafields.rs`.
//!
//! "should support narrowing the type of blocks" is switched off in Shopify's file too.

use serde_json::Value;
use serde_json::json;

use crate::core::model::typing::test_themes::reads_in;
use crate::core::model::typing::test_themes::types_in;
use crate::core::objects::list::ObjectList;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::shopify::docset::complete;

const NO_SETTINGS: (&str, &str) = ("config/settings_schema.json", "[]");

/// The objects and filters that Shopify's tests use.
fn objects() -> ObjectList {
    let mut objects = vec![
        json!({
            "name": "all_products",
            "return_type": [{ "type": "array", "array_value": "product" }],
        }),
        json!({
            "name": "product",
            "access": { "global": true, "parents": [], "template": [] },
            "properties": [
                property("featured_image", "image"),
                {
                    "name": "images",
                    "return_type": [{ "type": "array", "array_value": "image" }],
                },
                property("title", "string"),
                property("metafields", "untyped"),
            ],
        }),
        json!({
            "name": "metafield",
            "properties": [property("type", "string"), property("value", "untyped")],
        }),
        json!({ "name": "settings" }),
        contextual_object(
            "section",
            &json!([
                property("settings", "untyped"),
                { "name": "blocks", "return_type": [{ "type": "array", "array_value": "block" }] },
            ]),
        ),
        contextual_object("block", &json!([property("settings", "untyped")])),
    ];
    for name in ["predictive_search", "comment", "recommendations", "app"] {
        objects.push(contextual_object(name, &json!([])));
    }
    let filters = vec![
        property("size", "number"),
        property("upcase", "string"),
        json!({
            "name": "split",
            "return_type": [{ "type": "array", "array_value": "string" }],
        }),
    ];
    ObjectList::without_corrections(complete(objects, filters)).unwrap()
}

fn property(name: &str, type_name: &str) -> Value {
    json!({ "name": name, "return_type": [{ "type": type_name, "name": "" }] })
}

fn contextual_object(name: &str, properties: &Value) -> Value {
    json!({
        "name": name,
        "access": { "global": false, "parents": [], "template": [] },
        "properties": properties,
    })
}

/// The type of whatever `.probe` is read from.
fn types(path: &str, code: &str) -> Vec<Type> {
    types_in(&[(path, code), NO_SETTINGS], &objects())
}

fn type_in_template(code: &str) -> Type {
    types("templates/index.liquid", code).remove(0)
}

fn unknown(reason: Reason) -> Type {
    Type::Unknown(reason)
}

/// The three kinds of values that are written out in Shopify's tests.
fn literals() -> [(&'static str, Type); 3] {
    [
        ("10", Type::Number),
        ("'string'", Type::Text),
        ("true", Type::Boolean),
    ]
}

/// "should return the type of assign markup nodes (basic test)" and
/// "should return the type of expressions", which here is the same question
#[test]
fn an_assigned_value_has_its_type() {
    for (value, expected) in literals() {
        let code = format!("{{% assign x = {value} %}}{{{{ x.probe }}}}");
        assert_eq!(type_in_template(&code), expected, "{value}");
    }
}

/// "should return the type of other variables"
#[test]
fn a_copy_has_the_type_of_the_original() {
    for (value, expected) in literals() {
        let code = format!("{{% assign x = {value} %}}{{% assign y = x %}}{{{{ y.probe }}}}");
        assert_eq!(type_in_template(&code), expected, "{value}");
    }
}

/// "should return the type of array variables"
#[test]
fn a_variable_can_be_a_list() {
    let found = type_in_template("{% assign x = all_products %}{{ x.probe }}");
    assert_eq!(found, Type::ListByHandle(Box::new(Type::object("product"))));
}

/// "should return the type of object properties"
#[test]
fn a_property_has_the_type_in_the_list() {
    let code = "{% assign x = all_products[0].featured_image %}{{ x.probe }}";
    assert_eq!(type_in_template(code), Type::object("image"));
}

/// "should return the type of filtered variables"
#[test]
fn a_filter_decides_the_type() {
    let code = "{% assign x = product | size %}{{ x.probe }}";
    assert_eq!(type_in_template(code), Type::Number);
}

/// "when using string builtin methods": "should return number for size" and
/// "should return string for ${method}"
#[test]
fn a_text_has_a_size_a_first_and_a_last() {
    for (code, expected) in [
        ("{{ product.title.size.probe }}", Type::Number),
        ("{{ product.title.first.probe }}", Type::Text),
        ("{{ product.title.last.probe }}", Type::Text),
    ] {
        assert_eq!(type_in_template(code), expected, "{code}");
    }
}

/// "when using array builtin methods": "should return number for size" and
/// "should return the value type of the array for ${method}"
#[test]
fn a_list_has_a_size_a_first_and_a_last() {
    for (code, expected) in [
        ("{{ product.images.size.probe }}", Type::Number),
        ("{{ product.images.first.probe }}", Type::object("image")),
        ("{{ product.images.last.probe }}", Type::object("image")),
    ] {
        assert_eq!(type_in_template(code), expected, "{code}");
    }
}

/// "should return the type of the default value literal"
#[test]
fn a_default_for_nothing_gives_the_type_of_the_default() {
    let code = "{% assign x = x | default: 10 %}{{ x.probe }}";
    assert_eq!(type_in_template(code), Type::Number);
}

/// "should return the type of the default value lookup"
#[test]
fn a_default_can_be_a_variable() {
    let code = "{% assign d = product.featured_image %}\
                {% assign x = unknown | default: d %}{{ x.probe }}";
    assert_eq!(type_in_template(code), Type::object("image"));
}

/// "should return the type of variables in for loop"
#[test]
fn a_loop_gives_the_items_of_the_list() {
    let code = "{% for item in all_products %}{{ item.probe }}{% endfor %}";
    assert_eq!(type_in_template(code), Type::object("product"));
}

/// "should patch the properties of settings when a schema is available"
#[test]
fn theme_settings_have_the_types_of_their_schema() {
    let schema = r#"[{ "name": "category", "settings": [
        { "id": "slide", "label": "Slide label", "type": "checkbox" },
        { "id": "my_font", "label": "my font", "type": "font_picker" }
    ] }]"#;
    let texts = [
        (
            "templates/index.liquid",
            "{{ settings.slide.probe }}{{ settings.my_font.probe }}",
        ),
        ("config/settings_schema.json", schema),
    ];
    let expected = [Type::Boolean, Type::object("font")];
    assert_eq!(types_in(&texts, &objects()), expected);
}

fn schema_with(setting_type: &str) -> String {
    format!(
        r#"{{% schema %}}{{ "name": "example", "settings": [
            {{ "id": "value", "label": "Value", "type": "{setting_type}" }}
        ] }}{{% endschema %}}"#
    )
}

/// "should support section settings in section files" and
/// "should support article_list section settings in section files"
#[test]
fn section_settings_have_the_types_of_the_schema() {
    for (setting_type, item) in [("product_list", "product"), ("article_list", "article")] {
        let code = format!(
            "{{{{ section.settings.value.probe }}}}{}",
            schema_with(setting_type)
        );
        let found = types("sections/my-section.liquid", &code);
        assert_eq!(found, [Type::list_of(Type::object(item))], "{setting_type}");
    }
}

/// "infers block.settings values for %s settings"
#[test]
fn each_type_of_setting_has_its_own_type_of_value() {
    let mut expected = vec![
        ("checkbox", Type::Boolean),
        ("number", Type::Number),
        ("range", Type::Number),
        ("font_picker", Type::object("font")),
        ("image_picker", Type::object("image")),
        ("link_list", Type::object("linklist")),
        // Changed: these three are texts in Shopify's code, but its documentation says
        // that addresses have a `type` and more, and that a palette has its colors.
        ("url", Type::object("url")),
        ("color_palette", unknown(Reason::SettingType)),
        ("video_url", unknown(Reason::SettingType)),
    ];
    for text in [
        "color_background",
        "html",
        "inline_richtext",
        "liquid",
        "radio",
        "richtext",
        "select",
        "text",
        "text_alignment",
        "textarea",
    ] {
        expected.push((text, Type::Text));
    }
    for object in [
        "article",
        "blog",
        "collection",
        "color",
        "color_scheme",
        "page",
        "product",
        "video",
    ] {
        expected.push((object, Type::object(object)));
    }
    for (list, item) in [
        ("collection_list", "collection"),
        ("product_list", "product"),
        ("article_list", "article"),
    ] {
        expected.push((list, Type::list_of(Type::object(item))));
    }
    assert_eq!(expected.len(), 30);

    for (setting_type, expected) in expected {
        let code = format!(
            "{{{{ block.settings.value.probe }}}}{}",
            schema_with(setting_type)
        );
        let found = types("blocks/my-block.liquid", &code);
        assert_eq!(found, [expected], "{setting_type}");
    }
}

const ARTICLE_CARD: &str = r#"
    {% doc %}
      @param {object} image - Card image
      @param {string} heading - Card heading
    {% enddoc %}
    <div style="background: {{ background_color.probe }}">
      {{ image.probe }}
      {{ heading.probe }}
      {{ block.settings.background_color.probe }}
      {{ block.settings.image.probe }}
      {{ block.settings.heading.probe }}
    </div>
    {% schema %}
    {
      "name": "Article card",
      "settings": [
        { "type": "color_background", "id": "background_color", "label": "Background" },
        { "type": "image_picker", "id": "image", "label": "Image" },
        { "type": "text", "id": "heading", "label": "Heading" }
      ]
    }
    {% endschema %}
"#;

/// "infers the same schema type for %s and its block.settings alias" and
/// "uses the schema type over a same-named LiquidDoc parameter"
#[test]
fn a_block_has_its_settings_as_variables_too() {
    let in_order = [Type::Text, Type::object("image"), Type::Text];
    let found = types("blocks/article-card.liquid", ARTICLE_CARD);
    assert_eq!(found, [in_order.clone(), in_order].concat());
}

/// "infers the schema type before the assignment and the assigned type after it" and
/// "infers the schema type over a same-named LiquidDoc parameter until the assignment"
#[test]
fn a_block_can_assign_to_the_name_of_a_setting() {
    let code = r#"
        {% doc %}
          @param {number} image - Card image
        {% enddoc %}
        {{ background_color.probe }}
        {{ image.probe }}
        {% assign background_color = 1 %}
        {% assign image = 'hero.png' %}
        {{ background_color.probe }}
        {{ image.probe }}
        {% schema %}
        {
          "name": "Article card",
          "settings": [
            { "type": "color_background", "id": "background_color", "label": "Background" },
            { "type": "image_picker", "id": "image", "label": "Image" }
          ]
        }
        {% endschema %}
    "#;
    let found = types("blocks/article-card.liquid", code);
    let before = [Type::Text, Type::object("image")];
    let after = [Type::Number, Type::Text];
    assert_eq!(found, [before, after].concat());
}

/// "does not expose schema setting IDs as variables in %s"
#[test]
fn only_blocks_have_their_settings_as_variables() {
    for (path, reason) in [
        ("sections/article-card.liquid", Reason::Undeclared),
        ("snippets/article-card.liquid", Reason::MaybePassed),
    ] {
        let background_color = &types(path, ARTICLE_CARD)[0];
        assert_eq!(*background_color, unknown(reason), "{path}");
    }
}

/// "infers %s as a string without a schema or LiquidDoc"
#[test]
fn content_of_a_block_is_a_text() {
    let code = "{{ content.probe }}{{ block.content.probe }}";
    let found = types("blocks/card.liquid", code);
    assert_eq!(found, [Type::Text, Type::Text]);
}

/// "infers the assigned type after content is reassigned"
#[test]
fn a_block_can_assign_to_content() {
    let code = "{{ content.probe }}{% assign content = 1 %}{{ content.probe }}";
    let found = types("blocks/card.liquid", code);
    assert_eq!(found, [Type::Text, Type::Number]);
}

/// "keeps the string type over %s named content"
#[test]
fn content_stays_a_text_whatever_is_declared() {
    for code in [
        r#"{{ content.probe }}{{ block.content.probe }}{% schema %}{ "settings": [
            { "type": "number", "id": "content", "label": "Content" }
        ] }{% endschema %}"#,
        "{% doc %}@param {number} content - Body{% enddoc %}\
         {{ content.probe }}{{ block.content.probe }}",
    ] {
        let found = types("blocks/card.liquid", code);
        assert_eq!(found, [Type::Text, Type::Text], "{code}");
    }
}

/// "does not expose content as a variable in %s", without the paths of files that
/// Shopify doesn't use, such as `shop/myblocks/card.liquid`
#[test]
fn only_blocks_have_content() {
    for (path, reason) in [
        ("sections/card.liquid", Reason::Undeclared),
        ("snippets/card.liquid", Reason::MaybePassed),
    ] {
        let found = types(path, "{{ content.probe }}");
        assert_eq!(found, [unknown(reason)], "{path}");
    }
}

/// "does not add content to the section block object in %s", without the same paths
#[test]
fn blocks_of_a_section_have_no_content() {
    let code = "{% for block in section.blocks %}{{ block.content }}{% endfor %}";
    let reads = reads_in(&[("sections/main.liquid", code)], &objects());
    assert_eq!(reads[1].owner, Type::object("block"));
    assert_eq!(reads[1].property, Property::Missing);
}

/// "should support path-contextual variable types"
#[test]
fn some_variables_exist_only_in_some_files() {
    for (name, path) in [
        ("section", "sections/my-section.liquid"),
        ("comment", "sections/main-article.liquid"),
        ("block", "blocks/my-block.liquid"),
        ("predictive_search", "sections/predictive-search.liquid"),
        ("recommendations", "sections/recommendations.liquid"),
        ("app", "blocks/recommendations.liquid"),
        ("app", "snippets/recommendations.liquid"),
        ("locale", "layout/checkout.liquid"),
    ] {
        let code = format!("{{{{ {name}.probe }}}}");
        // Shopify's test has a name of its own for the type of `locale`. In the list
        // that both use, it's a text.
        let expected = match name {
            "locale" => Type::Text,
            _ => Type::object(name),
        };
        assert_eq!(types(path, &code), [expected], "{name} in {path}");
        let elsewhere = types("layout/theme.liquid", &code);
        assert_eq!(elsewhere, [unknown(Reason::NotInThisFile)], "{name}");
    }
}

/// "should support basic liquid doc params type: ${docParamType}",
/// "should support complex liquid doc params type: product" and
/// "should support array liquid doc params type: product[]"
#[test]
fn a_parameter_has_the_type_in_the_doc() {
    for (written, expected) in [
        // A text in Shopify's test. `first_type.rs` says why that isn't certain.
        ("string", unknown(Reason::TextParameter)),
        ("string[]", Type::list_of(unknown(Reason::TextParameter))),
        ("number", Type::Number),
        ("boolean", Type::Boolean),
        ("object", unknown(Reason::ParameterType)),
        ("'heading'", Type::Text),
        ("'heading' | 'small'", Type::Text),
        ("'Heading' | \"Small\"", Type::Text),
        ("'heading' |", unknown(Reason::ParameterType)),
        ("'heading' | number", unknown(Reason::ParameterType)),
        ("invalid", unknown(Reason::ParameterType)),
        ("product", Type::object("product")),
        ("product[]", Type::list_of(Type::object("product"))),
    ] {
        let code = format!(
            "{{% doc %}}\n  @param {{{written}}} data - some data\n{{% enddoc %}}\n\
             {{{{ data.probe }}}}"
        );
        let found = types("snippets/example.liquid", &code);
        assert_eq!(found, [expected], "{written}");
    }
}

/// The type of `.probe`'s owner in a snippet with the parameter `variant`, which can
/// only be one of two texts.
fn type_with_variant(code: &str) -> Type {
    let doc = "{% doc %}\n  @param {'heading' | \"small\"} [variant]\n{% enddoc %}\n";
    types("snippets/example.liquid", &format!("{doc}{code}")).remove(0)
}

/// "preserves members through chained assignments", "replaces the enum when the variable
/// is reassigned" and "keeps the earlier enum type of a copy after reassigning the original"
#[test]
fn a_parameter_can_be_copied_and_assigned() {
    for (code, expected) in [
        (
            "{% assign style = variant %}{% assign copy = style %}{{ copy.probe }}",
            Type::Text,
        ),
        ("{% assign variant = 1 %}{{ variant.probe }}", Type::Number),
        (
            "{% assign copy = variant %}{% assign variant = 1 %}{{ copy.probe }}",
            Type::Text,
        ),
    ] {
        assert_eq!(type_with_variant(code), expected, "{code}");
    }
}

/// "uses string semantics for the %s property"
#[test]
fn a_parameter_with_fixed_texts_has_the_properties_of_a_text() {
    let missing = unknown(Reason::AfterMissingProperty);
    for (property, expected) in [
        ("size", Type::Number),
        ("first", Type::Text),
        ("last", Type::Text),
        ("missing", missing),
    ] {
        let found = type_with_variant(&format!("{{{{ variant.{property}.probe }}}}"));
        assert_eq!(found, expected, "{property}");
    }
}

/// "uses the return type of the %s filter"
#[test]
fn a_filter_decides_the_type_of_a_parameter() {
    for (filter, expected) in [
        ("size", Type::Number),
        ("upcase", Type::Text),
        ("split: \",\"", Type::list_of(Type::Text)),
        ("unknown_filter", unknown(Reason::NoTypeInList)),
    ] {
        let code = format!("{{% assign x = variant | {filter} %}}{{{{ x.probe }}}}");
        assert_eq!(type_with_variant(&code), expected, "{filter}");
    }
}

/// "uses the widened fallback type for %s"
#[test]
fn a_default_can_give_either_type() {
    for (value, expected) in [
        ("variant | default: 'small'", Type::Text),
        // Changed: Shopify's code only has the number, though the text comes first.
        (
            "variant | default: 1",
            Type::OneOf(vec![Type::Text, Type::Number]),
        ),
        ("'other' | default: variant", Type::Text),
    ] {
        let code = format!("{{% assign x = {value} %}}{{{{ x.probe }}}}");
        assert_eq!(type_with_variant(&code), expected, "{value}");
    }
}

/// "does not treat an enum as an array when resolving a loop variable"
#[test]
fn a_loop_over_a_text_gives_the_text() {
    let code = "{% for item in variant %}{{ item.probe }}{% endfor %}";
    // Changed: Shopify's code says it isn't known. Liquid takes a text for one item.
    assert_eq!(type_with_variant(code), Type::Text);
}

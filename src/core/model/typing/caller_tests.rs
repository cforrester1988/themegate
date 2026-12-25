//! What a snippet gets from the files that render it.

use std::slice;

use crate::core::model::theme::files_of;
use crate::core::model::typing::test_themes::reads_of_files;
use crate::core::model::typing::test_themes::reference_objects;
use crate::core::model::typing::test_themes::types_in;
use crate::core::objects::list::ObjectList;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::SettingsOf;
use crate::core::objects::types::Type;

const PRODUCT: &str = "{% render 'a', x: product %}";
const COLLECTION: &str = "{% render 'a', x: collection %}";
const UNCLEAR: Type = Type::Unknown(Reason::UnclearArgument);
const FROM_OTHER_FILE: Type = Type::Unknown(Reason::FromOtherFile);

fn object(name: &str) -> Type {
    Type::object(name)
}

fn either(one: &str, other: &str) -> Type {
    Type::OneOf(vec![object(one), object(other)])
}

/// What each `.probe` in `snippet` is read from, when a section has `caller`.
fn types_with(snippet: &str, caller: &str) -> Vec<Type> {
    let texts = [
        ("snippets/a.liquid", snippet),
        ("sections/main.liquid", caller),
    ];
    types_in(&texts, &reference_objects())
}

/// What `x` is in the snippet `a`.
fn compare(cases: Vec<(&str, Type)>) {
    for (caller, expected) in cases {
        assert_eq!(types_with("{{ x.probe }}", caller), [expected], "{caller}");
    }
}

#[test]
fn every_way_to_pass_a_value() {
    let variant = object("variant");
    compare(vec![
        (PRODUCT, object("product")),
        ("{% liquid\n render 'a', x: product\n%}", object("product")),
        ("{% render 'a' with product as x %}", object("product")),
        (
            "{% render 'a' for product.variants as x %}",
            variant.clone(),
        ),
        (
            "{% for v in product.variants %}{% render 'a', x: v %}{% endfor %}",
            variant.clone(),
        ),
        (
            "{% render 'a', x: product.variants %}",
            Type::list_of(variant),
        ),
        ("{% render 'a', x: 'text' %}", Type::Text),
        (
            "{% assign p = product %}{% render 'a', x: p %}",
            object("product"),
        ),
        // Unlike a loop, it passes on what isn't a list.
        ("{% render 'a' for product.price as x %}", Type::Number),
        ("{% render 'a' for product.title as x %}", Type::Text),
        (
            "{% render 'a', x: settings %}",
            Type::Settings(SettingsOf::Theme),
        ),
        ("{% include 'a', x: product %}", object("product")),
        ("{% include 'a' with product as x %}", object("product")),
        (
            "{% include 'a' with product.media as x %}",
            Type::OneOf(vec![object("media"), Type::list_of(object("media"))]),
        ),
        // Both set it.
        (
            "{% render 'a' with product as x, x: collection %}",
            either("collection", "product"),
        ),
        // The caller changes its own variable, not the one in the snippet.
        (
            "{% assign p = product %}{% render 'a', x: p %}{% assign p = 1 %}",
            object("product"),
        ),
        (
            "{% for m in product.media %}{% render 'a', x: p %}{% assign p = product %}{% endfor %}",
            object("product"),
        ),
    ]);
    let without_as = "{{ a.probe }}";
    let caller = "{% render 'a' with product %}";
    assert_eq!(types_with(without_as, caller), [object("product")]);
    let caller = "{% render 'a' for product.media %}";
    assert_eq!(types_with(without_as, caller), [object("media")]);
}

#[test]
fn every_caller_counts() {
    let both = |second: &str| [PRODUCT, second].concat();
    let unread = Type::Unknown(Reason::UnreadCode);
    for (second, expected) in [
        (PRODUCT, object("product")),
        (COLLECTION, either("collection", "product")),
        // `nil` isn't a type of its own.
        ("{% render 'a' %}", object("product")),
        ("{% render 'a', x: nil %}", object("product")),
        ("{% render 'a', x: not_set %}", object("product")),
        ("{% render 'a', x: product[key] %}", UNCLEAR),
        // This reason does help somebody who reads the snippet.
        (
            "{% render 'a', x: product.metafields.custom.fit %}",
            Type::Unknown(Reason::DefinitionNotRead),
        ),
        // It can be any snippet, but it says which names it passes.
        ("{% include name, x: collection %}", FROM_OTHER_FILE),
        ("{% include name, y: collection %}", object("product")),
        // Shopify's parser can't read these.
        ("{% render 'a', x: = collection %}", unread.clone()),
        ("{% zzz y: collection %}", object("product")),
        ("{% zzz x: collection %}", unread),
        // An app's block isn't a snippet.
        ("{% render block %}", object("product")),
        ("{% render block, x: collection %}", object("product")),
        // It isn't run.
        (
            "{% comment %}{% render 'a', x: collection %}{% endcomment %}",
            object("product"),
        ),
        (
            "{% raw %}{% render 'a', x: collection %}{% endraw %}",
            object("product"),
        ),
    ] {
        compare(vec![(&both(second), expected)]);
    }
    compare(vec![
        ("", Type::Unknown(Reason::MaybePassed)),
        ("{% render 'a' %}", Type::Unknown(Reason::MaybePassed)),
        ("{% render 'a', x: nil %}", FROM_OTHER_FILE),
        (
            "{% render 'b', x: product %}",
            Type::Unknown(Reason::MaybePassed),
        ),
        // Names mean something else in there, but a text is a text.
        (
            "{% snippet s %}{% render 'a', x: product %}{% endsnippet %}",
            UNCLEAR,
        ),
        (
            "{% snippet s %}{% render 'a', x: 's' %}{% endsnippet %}",
            Type::Text,
        ),
    ]);
}

#[test]
fn a_name_that_no_caller_passes_holds_nothing() {
    let maybe_passed = Type::Unknown(Reason::MaybePassed);
    let snippet = "{% if x %}{% assign y = shop %}{% endif %}{{ y.probe }}";
    for (caller, expected) in [
        (PRODUCT, object("shop")),
        ("{% render 'a' %}", object("shop")),
        ("", maybe_passed.clone()),
        ("{% render 'a', y: product %}", either("product", "shop")),
        (
            "{% render 'a' %}{% zzz y: product %}",
            Type::Unknown(Reason::UnreadCode),
        ),
        ("{% zzz y: product %}", Type::Unknown(Reason::UnreadCode)),
    ] {
        assert_eq!(types_with(snippet, caller), [expected], "{caller}");
    }
    let only_read = "{{ y.probe }}{% assign z = y %}{{ z.probe }}";
    assert_eq!(
        types_with(only_read, PRODUCT),
        [maybe_passed.clone(), maybe_passed]
    );
}

#[test]
fn callers_of_every_kind() {
    let objects = reference_objects();
    for (path, expected) in [
        ("layout/theme.liquid", object("shop")),
        ("templates/page.liquid", object("shop")),
        ("blocks/b.liquid", object("shop")),
        // Nothing renders this one, but its code still counts.
        ("snippets/b.liquid", object("shop")),
        ("assets/b.css.liquid", Type::Unknown(Reason::MaybePassed)),
    ] {
        let texts = [
            ("snippets/a.liquid", "{{ x.probe }}"),
            (path, "{% render 'a', x: shop %}"),
        ];
        let texts = if path.starts_with("assets") {
            &texts[..1]
        } else {
            &texts[..]
        };
        assert_eq!(types_in(texts, &objects), [expected], "{path}");
    }
    // A theme block isn't a snippet, also when one has its name, and the page builder can pass
    // it more.
    let texts = [
        ("blocks/a.liquid", "{{ x.probe }}"),
        (
            "sections/main.liquid",
            "{% content_for 'block', type: 'a', id: 'b', x: product %}{% render 'a', x: shop %}",
        ),
    ];
    assert_eq!(types_in(&texts, &objects), [FROM_OTHER_FILE]);
    // It can pass itself, with what's inside its tag.
    let texts = [
        ("snippets/a.liquid", "{{ x.content.probe }}"),
        ("blocks/b.liquid", "{% render 'a', x: block %}"),
    ];
    assert_eq!(types_in(&texts, &objects), [Type::Text]);
}

#[test]
fn a_name_of_shopify_is_still_there_when_a_caller_leaves_it_out() {
    let snippet = "{{ product.probe }}";
    let passed = "{% render 'a', product: collection %}";
    assert_eq!(types_with(snippet, passed), [object("collection")]);
    let caller = format!("{passed}{{% render 'a' %}}");
    assert_eq!(
        types_with(snippet, &caller),
        [either("collection", "product")]
    );
}

#[test]
fn forloop_is_only_passed_by_render_for() {
    let snippet = "{{ forloop.probe }}";
    let elsewhere = Type::Unknown(Reason::NotInThisFile);
    let render = |code: &str| types_with(snippet, code).remove(0);
    assert_eq!(
        render("{% render 'a' for product.media as x %}"),
        object("forloop")
    );
    let in_loop = "{% for x in product.media %}{% render 'a', x: x %}{% endfor %}";
    assert_eq!(render(in_loop), elsewhere);
}

#[test]
fn a_declared_type_wins_unless_it_leaves_something_open() {
    let text = Type::Text;
    let caller = "{% render 'a', x: collection %}";
    for (declared, expected) in [
        ("{product} ", object("product")),
        ("{number} ", Type::Number),
        ("{object} ", object("collection")),
        ("", object("collection")),
        // Shopify's own themes pass a color as a `string`.
        ("{string} ", object("collection")),
        (
            "{string[]} ",
            Type::list_of(Type::Unknown(Reason::TextParameter)),
        ),
        (
            "{metaobject} ",
            Type::UnclearMetaobject(Reason::UnknownMetaobjectType),
        ),
    ] {
        let snippet = format!("{{% doc %}}\n @param {declared}x\n{{% enddoc %}}{{{{ x.probe }}}}");
        assert_eq!(types_with(&snippet, caller), [expected], "{declared}");
    }
    let snippet = "{% doc %}\n @param {metaobject} x\n @param {object[]} y\n @param {string} z\n\
                   {% enddoc %}{{ x.probe }}{{ y.first.probe }}{{ z.probe }}";
    let caller = "{% render 'a', x: metaobjects.author.jane, y: product.media, z: 's' %}";
    let author = Type::Metaobject("author".to_string());
    assert_eq!(
        types_with(snippet, caller),
        [author, object("media"), text.clone()]
    );
    // Without a caller it's as it was.
    let declared = "{% doc %}\n @param x\n{% enddoc %}{{ x.probe }}";
    let unknown = Type::Unknown(Reason::ParameterType);
    assert_eq!(types_with(declared, ""), slice::from_ref(&unknown));
    for caller in ["{% render 'a' %}", "{% render 'a', x: nil %}"] {
        assert_eq!(types_with(declared, caller), slice::from_ref(&unknown));
    }
}

#[test]
fn a_snippet_can_change_or_replace_what_it_gets() {
    for (snippet, expected) in [
        ("{% assign x = shop %}{{ x.probe }}", object("shop")),
        (
            "{% assign y = x | default: shop %}{{ y.probe }}",
            either("product", "shop"),
        ),
        (
            "{% for x in shop.brand %}{% endfor %}{{ x.probe }}",
            object("product"),
        ),
        // Liquid finds the parameter first, and a file that leaves it out gets the counter.
        (
            "{% increment x %}{{ x.probe }}",
            Type::OneOf(vec![object("product"), Type::Number]),
        ),
        (
            "{% if a %}{% assign x = shop %}{% endif %}{{ x.probe }}",
            either("product", "shop"),
        ),
    ] {
        assert_eq!(types_with(snippet, PRODUCT), [expected], "{snippet}");
    }
    // With `include` both files share their names.
    let snippet = "{% assign x = shop %}{{ x.probe }}";
    let caller = "{% assign x = 1 %}{% include 'a', x: product %}";
    assert_eq!(types_with(snippet, caller), [FROM_OTHER_FILE]);
}

#[test]
fn an_included_snippet_also_sees_what_its_caller_got() {
    let objects = reference_objects();
    let texts = [
        ("snippets/b.liquid", "{{ x.probe }}{{ forloop.probe }}"),
        ("snippets/a.liquid", "{% include 'b' %}"),
        (
            "sections/main.liquid",
            "{% render 'a' for product.media as x %}",
        ),
    ];
    assert_eq!(
        types_in(&texts, &objects),
        [object("media"), object("forloop")]
    );
    let isolated = [
        texts[0],
        ("snippets/a.liquid", "{% render 'b' %}"),
        texts[2],
    ];
    let types = types_in(&isolated, &objects);
    assert_eq!(types[0], Type::Unknown(Reason::MaybePassed));

    // Another file passes a product too, but nobody can read what this one does to `x`.
    let unread = [
        texts[0],
        ("snippets/a.liquid", "{% include 'b', z: = 1 %}"),
        (
            "sections/main.liquid",
            "{% render 'a', x: shop %}{% render 'b', x: product %}",
        ),
    ];
    let types = types_in(&unread, &objects);
    assert_eq!(types[0], Type::Unknown(Reason::UnreadCode));

    // A template can have set `x` before the layout runs, whatever the layout passes.
    let in_layout = [
        texts[0],
        ("layout/theme.liquid", "{% include 'b', x: product %}"),
        ("templates/page.liquid", "{% assign x = shop %}"),
    ];
    let types = types_in(&in_layout, &objects);
    assert_eq!(types[0], Type::Unknown(Reason::MaybeSetInTemplate));
}

/// `include` shares every name, so what it doesn't name counts too. Beside each caller here,
/// another one passes a text.
#[test]
fn an_include_passes_whatever_its_file_has_under_the_name() {
    let elsewhere = Type::Unknown(Reason::NotInThisFile);
    let text_or = |other: &str| Type::OneOf(vec![Type::Text, object(other)]);
    let in_form = |code: &str| format!("{{% form 'contact' %}}{code}{{% endform %}}");
    let block = "{% schema %}{\"settings\": [\
                 {\"id\": \"form\", \"type\": \"product\"}]}{% endschema %}";
    for (path, caller, expected) in [
        (
            "sections/b.liquid",
            in_form("{% include 'a' %}"),
            text_or("form"),
        ),
        // Shopify gives it, and it isn't known to whom.
        (
            "sections/b.liquid",
            in_form("{% render 'a' %}"),
            elsewhere.clone(),
        ),
        (
            "sections/b.liquid",
            in_form("{% include kind %}"),
            elsewhere,
        ),
        (
            "blocks/b.liquid",
            format!("{{% include 'a' %}}{block}"),
            text_or("product"),
        ),
        (
            "blocks/b.liquid",
            format!("{{% include kind %}}{block}"),
            Type::Unknown(Reason::UnreadCode),
        ),
        // What it gets itself.
        (
            "snippets/b.liquid",
            "{% doc %}\n @param {product} form\n{% enddoc %}{% include 'a' %}".to_string(),
            text_or("product"),
        ),
        // In there, nobody knows what the name is.
        (
            "sections/b.liquid",
            "{% snippet s %}{% include 'a' %}{% endsnippet %}".to_string(),
            UNCLEAR,
        ),
    ] {
        let texts = [
            ("snippets/a.liquid", "{{ form.probe }}"),
            ("sections/main.liquid", "{% render 'a', form: 'contact' %}"),
            (path, caller.as_str()),
        ];
        let types = types_in(&texts, &reference_objects());
        assert_eq!(types, [expected], "{path}: {caller}");
    }
}

/// What a block has comes before Shopify's own objects, also when nobody else passes it, and
/// through a second snippet.
#[test]
fn an_included_snippet_sees_what_only_the_block_has() {
    let setting = "{% schema %}{\"settings\": [\
                   {\"id\": \"product\", \"type\": \"collection\"}]}{% endschema %}";
    let passes = "{% content_for 'block', type: 'b', id: 'x', product: collection %}";
    for (snippet, after_include, section, expected) in [
        ("{{ product.probe }}", setting, "", object("collection")),
        ("{{ content.probe }}", "", "", Type::Text),
        ("{{ product.probe }}", "", passes, UNCLEAR),
        // Any name can be one of its settings.
        (
            "{{ product.probe }}",
            "{% schema %}{ broken {% endschema %}",
            "",
            FROM_OTHER_FILE,
        ),
    ] {
        for (block, other_snippet) in [
            ("{% include 'a' %}", ""),
            ("{% include 'c' %}", "{% include 'a' %}"),
        ] {
            let block = format!("{block}{after_include}");
            let texts = [
                ("snippets/a.liquid", snippet),
                ("snippets/c.liquid", other_snippet),
                ("blocks/b.liquid", &block),
                ("sections/main.liquid", section),
            ];
            let types = types_in(&texts, &reference_objects());
            assert_eq!(types, slice::from_ref(&expected), "{block}{section}");
        }
    }
}

/// Such a call can leave out what the others pass, and then the snippet has Shopify's own.
#[test]
fn a_call_that_cannot_be_followed_counts_too() {
    let snippet = "{{ product.probe }}";
    let passed = "{% render 'a', product: collection %}";
    let both = either("collection", "product");
    for (call, expected) in [
        ("{% include kind %}", both.clone()),
        ("{% render 'a', y: = 1 %}", both.clone()),
        ("{% if %}{% render 'a' %}", both.clone()),
        ("{%render'a'%}", both),
        // That's an app's block, and Liquid only takes a written name for a snippet.
        ("{% render block, product: shop %}", object("collection")),
        ("{% zzz y: 1 %}", object("collection")),
    ] {
        let texts = [
            ("snippets/a.liquid", snippet),
            ("sections/main.liquid", passed),
            ("sections/other.liquid", call),
        ];
        assert_eq!(types_in(&texts, &reference_objects()), [expected], "{call}");
    }
    let unread = Type::Unknown(Reason::UnreadCode);
    // Any name can be one of the block's settings.
    for include in [
        "{% endif %}{% include 'a' %}",
        "{% include 'a', y: = 1 %}",
        "{% include kind %}",
    ] {
        let block = format!("{include}{{% schema %}}{{ broken {{% endschema %}}");
        let texts = [
            ("snippets/a.liquid", snippet),
            ("sections/main.liquid", passed),
            ("blocks/b.liquid", &block),
        ];
        let types = types_in(&texts, &reference_objects());
        assert_eq!(types, slice::from_ref(&unread), "{include}");
    }
    // The name after `with` is that of the snippet, whichever it is.
    let caller = "{% include kind with shop %}{% render 'a', a: product %}";
    assert_eq!(types_with("{{ a.probe }}", caller), [unread]);
}

/// `{% include 'media' %}` works like `{% include 'media' with media %}`, and that's set after
/// the other arguments.
#[test]
fn an_included_snippet_gets_the_variable_with_its_own_name() {
    let form = "{% form 'cart' %}{% include 'form' %}{% endform %}";
    let list = "{% render 'b', media: product.media, other: product.media %}";
    let list_or_item = Type::OneOf(vec![object("media"), Type::list_of(object("media"))]);
    for (name, snippet, caller, expected) in [
        ("form", "", form, object("form")),
        ("media", "{% include 'media' %}", list, list_or_item),
        (
            "media",
            "{% include 'media' with other as x %}",
            list,
            Type::list_of(object("media")),
        ),
        (
            "media",
            "{% include 'media', media: product %}",
            "{% render 'b', media: shop %}",
            object("shop"),
        ),
        (
            "media",
            "{% include 'media' with other, media: product %}",
            "{% render 'b', other: shop %}",
            object("shop"),
        ),
        (
            "media",
            "{% include 'media', media: product %}",
            "{% render 'b' %}",
            FROM_OTHER_FILE,
        ),
        // In there, nobody knows what `media` is.
        (
            "media",
            "",
            "{% snippet s %}{% include 'media', media: 's' %}{% endsnippet %}",
            UNCLEAR,
        ),
    ] {
        let path = format!("snippets/{name}.liquid");
        let probe = format!("{{{{ {name}.probe }}}}");
        let texts = [
            (path.as_str(), probe.as_str()),
            ("snippets/b.liquid", snippet),
            ("sections/main.liquid", caller),
        ];
        assert_eq!(
            types_in(&texts, &reference_objects()),
            [expected],
            "{snippet}{caller}"
        );
    }
}

/// What each `.probe` is read from, with the path of its file, sorted by that.
fn types_in_order(texts: &[(&str, &str)], objects: &ObjectList) -> Vec<(String, Type)> {
    let (files, settings) = files_of(texts);
    let mut types = Vec::new();
    for (reads, (path, _)) in reads_of_files(&files, settings, objects).iter().zip(texts) {
        for read in reads {
            if read.key.name.as_deref() == Some("probe") {
                types.push((path.to_string(), read.owner.clone()));
            }
        }
    }
    types.sort_by(|one, other| one.0.cmp(&other.0));
    types
}

/// The answer mustn't depend on which file comes first.
#[test]
fn snippets_that_render_each_other_end_the_same_in_any_order() {
    let objects = reference_objects();
    let growing = "{{ x[k] }}{{ x.probe }}{% assign k = k | append: 's' %}\
                   {% render 'a', x: x, k: k %}";
    let numbers: Vec<String> = (0..60).map(|number| number.to_string()).collect();
    let many_texts = format!(
        "{{% assign list = '{}' | split: ',' %}}\
         {{% for x in list %}}{{% render 'b', x: x %}}{{% endfor %}}",
        numbers.join(",")
    );
    for (files, expected) in [
        // A tree, such as a menu.
        (
            vec![
                ("sections/main.liquid", PRODUCT),
                (
                    "snippets/a.liquid",
                    "{{ x.probe }}{% render 'b', x: x, y: shop %}",
                ),
                (
                    "snippets/b.liquid",
                    "{{ x.probe }}{{ y.probe }}{% render 'a', x: y %}",
                ),
            ],
            vec![
                either("product", "shop"),
                either("product", "shop"),
                object("shop"),
            ],
        ),
        // Each gets a type of its own, and the other's.
        (
            vec![
                ("snippets/a.liquid", "{{ x.probe }}{% render 'b', x: x %}"),
                ("snippets/b.liquid", "{{ x.probe }}{% render 'a', x: x %}"),
                ("snippets/y.liquid", PRODUCT),
                ("snippets/z.liquid", "{% render 'b', x: shop %}"),
            ],
            vec![either("product", "shop"), either("product", "shop")],
        ),
        // The same with two reasons why the text isn't known.
        (
            vec![
                ("snippets/a.liquid", "{{ x.probe }}{% render 'b', x: x %}"),
                ("snippets/b.liquid", "{{ x.probe }}{% render 'a', x: x %}"),
                ("snippets/y.liquid", "{% render 'a', x: product.title %}"),
                ("snippets/z.liquid", &many_texts),
            ],
            vec![Type::Text, Type::Text],
        ),
        // Nobody else renders these two, so nobody knows what `x` is, or `y` made from it.
        (
            vec![
                ("sections/main.liquid", ""),
                (
                    "snippets/a.liquid",
                    "{{ x.probe }}{{ y.probe }}{% render 'b', x: x %}",
                ),
                (
                    "snippets/b.liquid",
                    "{% assign y = x | default: shop %}{% render 'a', x: x, y: y %}",
                ),
            ],
            vec![FROM_OTHER_FILE, UNCLEAR],
        ),
        // One that isn't known makes the whole circle unknown.
        (
            vec![
                ("sections/main.liquid", PRODUCT),
                ("snippets/a.liquid", "{{ x.probe }}{% render 'b', x: x %}"),
                (
                    "snippets/b.liquid",
                    "{{ x.probe }}{% render 'a', x: x[key] %}",
                ),
            ],
            vec![UNCLEAR, UNCLEAR],
        ),
        // The key gets longer every time.
        (
            vec![
                (
                    "sections/main.liquid",
                    "{% render 'a', x: product, k: 's' %}",
                ),
                ("snippets/a.liquid", growing),
            ],
            vec![object("product")],
        ),
    ] {
        let mut order = files.clone();
        for _ in 0..files.len() {
            order.rotate_left(1);
            let types: Vec<Type> = types_in_order(&order, &objects)
                .into_iter()
                .map(|one| one.1)
                .collect();
            assert_eq!(types, expected, "{order:?}");
            let reversed: Vec<(&str, &str)> = order.iter().rev().copied().collect();
            assert_eq!(
                types_in_order(&reversed, &objects),
                types_in_order(&order, &objects)
            );
        }
    }
}

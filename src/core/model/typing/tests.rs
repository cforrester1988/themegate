//! What type tracking does beyond Shopify's own tests, with Shopify's real object list.

use std::slice;
use std::thread;

use crate::core::model::setting_reads::Undecided;
use crate::core::model::theme::read_liquid_files;
use crate::core::model::theme::read_settings_schema;
use crate::core::model::typing::test_themes::reads_in;
use crate::core::model::typing::test_themes::reads_of_files;
use crate::core::model::typing::test_themes::reference_folder;
use crate::core::model::typing::test_themes::reference_objects;
use crate::core::model::typing::test_themes::types_in;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;

fn one_of(objects: &[&str]) -> Type {
    Type::OneOf(objects.iter().map(|name| Type::object(name)).collect())
}

/// Each code has one or more `.probe`, and the expected types are what those are read from.
fn compare(path: &str, cases: Vec<(&str, Vec<Type>)>) {
    let objects = reference_objects();
    for (code, expected) in cases {
        let texts = [(path, code), ("config/settings_schema.json", "[]")];
        assert_eq!(types_in(&texts, &objects), expected, "{code}");
    }
}

#[test]
fn each_kind_of_unknown_has_its_own_answer() {
    let objects = reference_objects();
    for (code, expected) in [
        ("{{ card.title }}", Property::Unknown(Reason::Undeclared)),
        (
            "{{ product[key] }}",
            Property::Unknown(Reason::ComputedName),
        ),
        (
            "{{ cart.attributes }}",
            Property::Exists(Type::Unknown(Reason::NoTypeInList)),
        ),
        ("{{ product.titel }}", Property::Missing),
        ("{{ product.price.amount }}", Property::Missing),
        ("{{ product.tags.length }}", Property::Missing),
        // In all of these the owner is known, and the property can still exist.
        (
            "{{ cart.attributes.note }}",
            Property::Unknown(Reason::NoTypeInList),
        ),
        (
            "{{ product.metafields.custom.x }}",
            Property::Unknown(Reason::DefinitionNotRead),
        ),
        (
            "{{ metaobjects.author }}",
            Property::Exists(Type::EntriesOf(Box::new(Type::Metaobject(
                "author".to_string(),
            )))),
        ),
        (
            "{{ cart.items.first.properties.message }}",
            Property::Unknown(Reason::NoTypeInList),
        ),
    ] {
        let reads = reads_in(&[("sections/main.liquid", code)], &objects);
        assert_eq!(reads.last().unwrap().property, expected, "{code}");
    }
}

#[test]
fn an_assignment_counts_from_where_it_stands() {
    let undeclared = Type::Unknown(Reason::Undeclared);
    compare(
        "sections/main.liquid",
        vec![
            (
                "{{ x.probe }}{% assign x = cart %}{{ x.probe }}\
                 {% capture x %}{{ x.probe }}{% endcapture %}{{ x.probe }}",
                vec![
                    undeclared.clone(),
                    Type::object("cart"),
                    Type::object("cart"),
                    Type::Text,
                ],
            ),
            (
                "{% liquid\n assign x = 1\n assign y = x\n assign x = shop\n%}\
                 <p class=\"{{ y.probe }}\">{{ x.probe }}</p>",
                vec![Type::Number, Type::object("shop")],
            ),
            (
                "{% increment x %}{{ x.probe }}{% increment cart %}{{ cart.probe }}",
                vec![Type::Number, Type::Number],
            ),
        ],
    );
}

#[test]
fn a_variable_of_a_tag_ends_with_the_tag() {
    let undeclared = Type::Unknown(Reason::Undeclared);
    let not_here = Type::Unknown(Reason::NotInThisFile);
    compare(
        "sections/main.liquid",
        vec![
            (
                "{% for item in cart.items %}{{ item.probe }}{{ forloop.probe }}{% endfor %}\
                 {{ item.probe }}{{ forloop.probe }}",
                vec![
                    Type::object("line_item"),
                    Type::object("forloop"),
                    undeclared,
                    not_here.clone(),
                ],
            ),
            (
                "{% tablerow n in (1..3) %}{{ n.probe }}{{ tablerowloop.probe }}{% endtablerow %}",
                vec![Type::Number, Type::object("tablerowloop")],
            ),
            // Liquid keeps the two apart: in the loop, `x` is the item all the time.
            (
                "{% assign x = shop %}{% for x in cart.items %}{% assign x = 1 %}\
                 {{ x.probe }}{% endfor %}{{ x.probe }}",
                vec![
                    Type::object("line_item"),
                    Type::OneOf(vec![Type::object("shop"), Type::Number]),
                ],
            ),
            (
                "{% paginate collection.products by 5 %}{{ paginate.probe }}{% endpaginate %}\
                 {% form 'contact' %}{{ form.probe }}{% endform %}{{ form.probe }}",
                vec![Type::object("paginate"), Type::object("form"), not_here],
            ),
        ],
    );
}

#[test]
fn every_type_that_a_branch_can_give_is_kept() {
    let either = one_of(&["product", "collection"]);
    compare(
        "layout/theme.liquid",
        vec![
            (
                "{% if a %}{% assign x = product %}{{ x.probe }}\
                 {% else %}{% assign x = collection %}{% endif %}{{ x.probe }}",
                vec![Type::object("product"), either.clone()],
            ),
            // Neither may run, and then it's still what it was.
            (
                "{% assign x = shop %}{% case a %}{% when 1 %}{% assign x = product %}\
                 {% when 2 %}{% assign x = collection %}{% endcase %}{{ x.probe }}",
                vec![one_of(&["shop", "product", "collection"])],
            ),
            // The variable `product` is Shopify's until something else is assigned.
            (
                "{% unless a %}{% assign product = collection %}{% endunless %}{{ product.probe }}",
                vec![either],
            ),
            // Nothing and a product: whatever is read, it's from a product.
            (
                "{% assign x = nil %}{% if a %}{% assign x = product %}{% endif %}{{ x.probe }}",
                vec![Type::object("product")],
            ),
        ],
    );
}

#[test]
fn a_file_that_renders_a_snippet_can_pass_what_it_does_not_set() {
    let code = "{% unless x %}{% assign x = shop %}{% endunless %}{{ x.probe }}\
                {% assign x = shop %}{{ x.probe }}";
    let shop = Type::object("shop");
    let expected = vec![Type::Unknown(Reason::MaybePassed), shop.clone()];
    compare("snippets/card.liquid", vec![(code, expected)]);
    // Nothing reaches these from outside.
    for path in [
        "sections/main.liquid",
        "templates/page.liquid",
        "layout/theme.liquid",
    ] {
        compare(path, vec![(code, vec![shop.clone(), shop.clone()])]);
    }
}

#[test]
fn a_layout_can_find_a_name_as_a_template_left_it() {
    let objects = reference_objects();
    let layout = "{% if a %}{% assign x = cart %}{% endif %}{{ x.probe }}{{ product.probe }}\
                  {% assign x = cart %}{{ x.probe }}";
    let unknown = Type::Unknown(Reason::MaybeSetInTemplate);
    let [cart, product] = ["cart", "product"].map(Type::object);
    let neither = [cart.clone(), product.clone(), cart.clone()];
    let only_product = [cart.clone(), unknown.clone(), cart.clone()];
    let only_x = [unknown.clone(), product.clone(), cart.clone()];
    // `cart` too, so assigning it says nothing.
    let every_name = [unknown.clone(), unknown.clone(), unknown.clone()];
    for (template, expected) in [
        ("{% assign y = 1 %}{{ x }}", &neither),
        (
            "{% assign product = product.selected_variant %}",
            &only_product,
        ),
        (
            "{% if b %}{% capture x %}a{% endcapture %}{% endif %}",
            &only_x,
        ),
        ("{% for i in b %}{% increment x %}{% endfor %}", &only_x),
        (
            "{% form 'contact' %}{% decrement x %}{% endform %}",
            &only_x,
        ),
        ("{% capture y %}{% assign x = 1 %}{% endcapture %}", &only_x),
        ("{% capture 'x' %}a{% endcapture %}", &only_x),
        ("{% layout 'x' %}{% assign x = 1 %}", &only_x),
        (
            "{% if b %}{% layout none %}{% endif %}{% assign x = 1 %}",
            &only_x,
        ),
        // A mistake in the HTML doesn't hide what the Liquid does.
        ("<div>{% assign x = 1 %}</p>", &only_x),
        ("{% layout none %}{% assign x = 1 %}", &neither),
        // These names end with their tag, or stay in another file.
        ("{% for x in b %}{{ x }}{% endfor %}", &neither),
        ("{% tablerow x in b %}{{ x }}{% endtablerow %}", &neither),
        ("{% render 'sets', x: 1 %}", &neither),
        ("{% include 'sets' %}", &only_product),
        ("{% include 'more' %}", &only_product),
        // Nobody knows what these set.
        ("{% include name %}", &every_name),
        ("{% assign y = 1 %}{% endif %}", &every_name),
    ] {
        let texts = [
            ("layout/theme.liquid", layout),
            ("templates/page.liquid", template),
            ("snippets/more.liquid", "{% include 'sets' %}"),
            ("snippets/sets.liquid", "{% assign product = 1 %}"),
        ];
        assert_eq!(types_in(&texts, &objects), expected, "{template}");
    }
    // An assigned name comes before a counter with the same name.
    let texts = [
        ("layout/theme.liquid", "{% increment x %}{{ x.probe }}"),
        ("templates/page.liquid", "{% assign x = shop %}"),
    ];
    assert_eq!(types_in(&texts, &objects), slice::from_ref(&unknown));
    // What a layout includes finds the same names, and what it renders doesn't.
    for (tag, expected) in [("include", unknown), ("render", product)] {
        let layout = format!("{{% {tag} 'head' %}}");
        let texts = [
            ("snippets/head.liquid", "{{ product.probe }}"),
            ("layout/theme.liquid", &layout),
            ("templates/page.liquid", "{% assign product = 1 %}"),
        ];
        assert_eq!(types_in(&texts, &objects), [expected], "{tag}");
    }
}

#[test]
fn a_property_is_missing_only_when_no_possible_type_has_it() {
    let code = "{% if a %}{% assign x = product %}{% else %}{% assign x = collection %}{% endif %}\
                {{ x.vendor }}{{ x.products }}{{ x.titel }}";
    let reads = reads_in(&[("layout/theme.liquid", code)], &reference_objects());
    let found: Vec<Property> = reads.into_iter().map(|read| read.property).collect();
    let products = Type::list_of(Type::object("product"));
    let expected = [
        Property::Exists(Type::Text),
        Property::Exists(products),
        Property::Missing,
    ];
    assert_eq!(found, expected);
}

#[test]
fn what_a_loop_assigns_can_be_read_the_next_time_round() {
    let maybe_item = vec![Type::OneOf(vec![Type::Text, Type::object("line_item")]); 2];
    compare(
        "sections/main.liquid",
        vec![
            (
                "{% assign last = '' %}{% for item in cart.items %}{{ last.probe }}\
                 {% assign last = item %}{% endfor %}{{ last.probe }}",
                maybe_item.clone(),
            ),
            // The text after `break` doesn't count for the round that ends there.
            (
                "{% assign found = '' %}{% for item in cart.items %}{{ found.probe }}\
                 {% if a %}{% assign found = item %}{% break %}{% endif %}\
                 {% assign found = '' %}{% endfor %}{{ found.probe }}",
                maybe_item,
            ),
            (
                "{% for item in cart.items %}{% assign x = item %}\
                 {% else %}{% assign x = 1 %}{% endfor %}{{ x.probe }}",
                vec![Type::OneOf(vec![Type::object("line_item"), Type::Number])],
            ),
        ],
    );
}

#[test]
fn a_collection_can_be_read_by_its_handle() {
    compare(
        "layout/theme.liquid",
        vec![(
            "{{ collections.sale.probe }}{{ collections['sale'].products.first.probe }}\
             {{ collections[name].probe }}{{ linklists.footer.links.probe }}",
            vec![
                Type::object("collection"),
                Type::object("product"),
                Type::object("collection"),
                Type::list_of(Type::object("link")),
            ],
        )],
    );
}

#[test]
fn a_filter_that_only_selects_or_reorders_keeps_the_items() {
    let images = Type::list_of(Type::object("image"));
    let not_in_list = Type::Unknown(Reason::NoTypeInList);
    let mut cases = Vec::new();
    for filter in [
        "where: 'alt', 'x'",
        "reject: 'alt', 'x'",
        "sort: 'alt'",
        "sort_natural: 'alt'",
        "reverse",
        "uniq",
        "compact",
        "slice: 0, 2",
        "sort | reverse",
    ] {
        let code = format!("{{% assign x = product.images | {filter} %}}{{{{ x.probe }}}}");
        cases.push((code, images.clone()));
    }
    for (value, expected) in [
        ("product.images | first", Type::object("image")),
        ("product.images | last", Type::object("image")),
        ("product.images | find: 'alt', 'x'", Type::object("image")),
        // These make other items.
        (
            "product.images | map: 'alt'",
            Type::list_of(not_in_list.clone()),
        ),
        (
            "product.images | concat: product.tags",
            Type::list_of(not_in_list.clone()),
        ),
        // The items can't be read by their handle any more.
        (
            "collections | where: 'title', 'x'",
            Type::list_of(Type::object("collection")),
        ),
        ("product.title | first", not_in_list.clone()),
        ("section.x | reverse", Type::list_of(not_in_list)),
    ] {
        cases.push((
            format!("{{% assign x = {value} %}}{{{{ x.probe }}}}"),
            expected,
        ));
    }
    for (code, expected) in cases {
        compare("sections/main.liquid", vec![(&code, vec![expected])]);
    }
}

#[test]
fn slice_keeps_a_list_a_list() {
    compare(
        "layout/theme.liquid",
        vec![(
            "{% assign x = product.images | slice: 0, 2 %}{{ x.probe }}\
             {% assign y = product.title | slice: 0, 2 %}{{ y.probe }}",
            vec![Type::list_of(Type::object("image")), Type::Text],
        )],
    );
}

#[test]
fn a_name_from_another_file_is_unknown_until_it_is_assigned() {
    let objects = reference_objects();
    let from_other_file = Type::Unknown(Reason::FromOtherFile);
    let snippet =
        "{{ product.probe }}{{ cart.probe }}{% assign product = shop %}{{ product.probe }}";
    let after_assign = Type::object("shop");
    let unread_code = Type::Unknown(Reason::UnreadCode);
    for (other_file, expected) in [
        (
            "{% render 'card' %}",
            [
                Type::object("product"),
                Type::object("cart"),
                after_assign.clone(),
            ],
        ),
        (
            "{% render 'card', product: collection %}",
            [
                Type::object("collection"),
                Type::object("cart"),
                after_assign.clone(),
            ],
        ),
        // Shopify's parser can't read this one, which passes something too.
        (
            "{% render 'card', product: = collection %}",
            [
                unread_code.clone(),
                Type::object("cart"),
                after_assign.clone(),
            ],
        ),
        // Both files share all names, and `include` can stand anywhere.
        (
            "{% assign product = 1 %}{% include 'card' %}",
            [
                from_other_file.clone(),
                Type::object("cart"),
                from_other_file.clone(),
            ],
        ),
    ] {
        let texts = [
            ("snippets/card.liquid", snippet),
            ("sections/main.liquid", other_file),
        ];
        assert_eq!(types_in(&texts, &objects), expected, "{other_file}");
    }

    // The same when the code that can't be read is in the file itself.
    compare(
        "layout/theme.liquid",
        vec![(
            "{% assign x = cart %}{% assign x = = 1 %}{{ x.probe }}{{ cart.probe }}",
            vec![unread_code, Type::object("cart")],
        )],
    );
}

#[test]
fn names_in_an_inline_snippet_are_unknown() {
    compare(
        "sections/main.liquid",
        vec![(
            "{% snippet card %}{% assign x = cart %}{{ x.probe }}{% endsnippet %}{{ x.probe }}",
            vec![
                Type::Unknown(Reason::InlineSnippet),
                Type::Unknown(Reason::Undeclared),
            ],
        )],
    );
}

#[test]
fn a_file_with_a_syntax_error_has_no_types() {
    compare(
        "sections/main.liquid",
        vec![(
            "<div {{ cart.probe }}></p>",
            vec![Type::Unknown(Reason::SyntaxError)],
        )],
    );
}

#[test]
fn block_settings_belong_to_the_block_of_the_file() {
    let schema = r#"{% schema %}{ "blocks": [
        { "type": "a", "name": "A", "settings": [{ "id": "item", "type": "product" }] },
        { "type": "b", "name": "B", "settings": [{ "id": "item", "type": "text" }] }
    ] }{% endschema %}"#;
    let in_loop = "{% for block in section.blocks %}{{ block.settings.item.probe }}{% endfor %}";
    let code = format!("{in_loop}{schema}");
    let either = Type::OneOf(vec![Type::object("product"), Type::Text]);
    let other_file = Type::Unknown(Reason::Setting(Undecided::OtherFile.text()));
    compare("sections/main.liquid", vec![(&code, vec![either])]);
    // There, the blocks are those of a section in another file.
    compare(
        "blocks/main.liquid",
        vec![(&code, vec![other_file.clone()])],
    );
    let in_snippet = "{{ section.settings.x.probe }}{{ block.settings.x.probe }}";
    let both = vec![other_file.clone(), other_file];
    compare("snippets/main.liquid", vec![(in_snippet, both)]);
}

#[test]
fn a_static_block_can_have_another_type_for_the_same_setting() {
    let code = r#"{% content_for 'block', type: 'x', id: 'x' %}
        {% for block in section.blocks %}{{ block.settings.item.probe }}{% endfor %}
        {% schema %}{ "blocks": [
            { "type": "a", "name": "A", "settings": [{ "id": "item", "type": "product" }] }
        ] }{% endschema %}"#;
    let unknown = Type::Unknown(Reason::Setting(Undecided::StaticBlocks.text()));
    compare("sections/main.liquid", vec![(code, vec![unknown])]);
}

/// The deepest that Shopify's parser goes, and loops that change a name at every level.
#[test]
fn deep_code_is_followed_to_the_end() {
    // Tests have a small stack, and this build needs far more of it than a release.
    let thread = thread::Builder::new().stack_size(64 << 20);
    let test = thread.spawn(follow_deep_code).unwrap();
    test.join().unwrap();
}

fn follow_deep_code() {
    let deep = |open: &str, close: &str, count: usize| {
        format!(
            "{}{{{{ cart.probe }}}}{}",
            open.repeat(count),
            close.repeat(count)
        )
    };
    let cart = vec![Type::object("cart")];
    let conditions = deep("{% if a %}", "{% endif %}", 1000);
    let elements = deep("<div>", "</div>", 1000);
    let loops = deep(
        "{% for a in b %}{% assign b = c %}{% assign c = d %}{% assign d = cart.items %}",
        "{% endfor %}",
        30,
    );
    compare(
        "layout/theme.liquid",
        vec![
            (&conditions, cart.clone()),
            (&elements, cart.clone()),
            (&loops, cart),
        ],
    );
}

#[test]
fn an_object_that_only_other_files_have_stays_unknown() {
    let not_here = Type::Unknown(Reason::NotInThisFile);
    compare(
        "snippets/results.liquid",
        vec![
            (
                "{% if a %}{% assign r = predictive_search.resources.articles %}\
                 {% else %}{% assign r = collection.products %}{% endif %}\
                 {% for x in r %}{{ x.probe }}{% endfor %}",
                vec![not_here.clone()],
            ),
            // `{% render 'results' for products as item %}` gives it one.
            (
                "{% assign x = cart %}{% if a %}{% assign x = forloop %}{% endif %}{{ x.probe }}",
                vec![not_here],
            ),
        ],
    );
}

#[test]
fn a_block_as_a_parameter_is_not_the_block_of_the_file() {
    let schema = r#"{% schema %}{ "settings": [{ "id": "item", "type": "text" }] }{% endschema %}"#;
    let other = Type::Unknown(Reason::FromOtherFile);
    for name in ["block", "section"] {
        let code = format!(
            "{{% doc %}}\n  @param {{{name}}} parent\n  @param {{{name}[]}} all\n{{% enddoc %}}\
             {{{{ parent.settings.gap.probe }}}}{{{{ all.first.settings.gap.probe }}}}{schema}"
        );
        let expected = vec![other.clone(), other.clone()];
        compare("blocks/main.liquid", vec![(&code, expected)]);
    }
}

/// Every loop resets a name for the one inside it, so each level doubles the rounds.
#[test]
fn too_many_loops_in_each_other_make_names_unknown() {
    let nested = |depth: usize| {
        let mut code = "{{ cart.probe }}".to_string();
        for level in 0..depth {
            code = format!(
                "{{% assign x{level} = '' %}}{{% for item in cart.items %}}{code}\
                 {{% assign x{level} = item %}}{{% endfor %}}"
            );
        }
        code
    };
    let (few, many) = (nested(5), nested(40));
    compare(
        "layout/theme.liquid",
        vec![
            (&few, vec![Type::object("cart")]),
            (&many, vec![Type::Unknown(Reason::TooManyRounds)]),
        ],
    );
}

/// Far below this, something is broken. It counts settings too.
#[test]
fn most_reads_in_the_reference_themes_are_decided() {
    let objects = reference_objects();
    for theme in ["horizon", "dawn"] {
        let folder = reference_folder().join(theme);
        let files = read_liquid_files(&folder).ok().unwrap();
        let settings = read_settings_schema(&folder);
        let (mut decided, mut total) = (0, 0);
        for read in reads_of_files(&files, settings, &objects).concat() {
            let is_unknown = matches!(read.property, Property::Unknown(_));
            // An item of a list isn't a property, and nothing has none to read.
            let is_property = !read.key.is_number && read.owner != Type::Nothing;
            if is_property && (is_unknown || read.key.name.is_some()) {
                total += 1;
                decided += usize::from(!is_unknown);
            }
        }
        let percent = decided * 100 / total;
        assert!(percent >= 60, "{theme}: {percent}% of {total} reads");
    }
}

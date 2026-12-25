//! Judges property reads for `UnknownProperty` and `UnknownObjectProperty`. Each read
//! belongs to one of the two, by what the property is read from.

use crate::check::computed_key::judge_read;
use crate::check::from_callers::verdict_from_callers;
use crate::check::own_check::Looked;
use crate::check::own_check::Verdict;
use crate::check::similar_name::closest_spelling;
use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::settings::Settings;
use crate::core::model::theme::ThemeModel;
use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::objects::list::ObjectList;
use crate::core::objects::list::Property;
use crate::core::objects::types::Type;

/// What the properties are read from.
#[derive(Clone, Copy, PartialEq)]
pub enum Owners {
    /// Texts, numbers, booleans, lists and the objects below. Also whatever isn't known.
    WellKnown,
    /// Something that is, or can be, any other object.
    OtherObjects,
}

/// Every theme uses these, so a gap in Shopify's list would have been noticed.
const WELL_KNOWN_OBJECTS: [&str; 3] = ["section", "block", "forloop"];

pub fn look_at_reads(theme: &ThemeModel, owners: Owners) -> Vec<Looked> {
    let mut looked = Vec::new();
    let Some(types) = &theme.types else {
        return looked;
    };
    for placed in &types.reads {
        let place = &placed.place;
        let verdict = judge_read(&placed.read, |read| {
            let is_ours = is_counted(read) && owners_of(&read.owner) == owners;
            is_ours.then(|| verdict_on(read, &place.path, &types.objects, &theme.settings))
        });
        if let Some(verdict) = verdict {
            looked.push(Looked {
                place: place.clone(),
                verdict: verdict_from_callers(verdict, placed.from_callers.as_ref()),
            });
        }
    }
    looked
}

/// Whether a property is read, and not something else that looks like one.
fn is_counted(read: &PropertyRead) -> bool {
    // `UndefinedSetting` counts what is read from settings, `UndefinedMetafield` which
    // metafield is read, and `UndefinedMetaobject` which metaobject and which field of it.
    let has_own_check = possible_types(&read.owner).iter().any(|one| {
        matches!(
            one,
            Type::Settings(_)
                | Type::Metafields(_)
                | Type::MetafieldNamespace { .. }
                | Type::Metaobjects
                | Type::ClosestMetaobjects
                | Type::EntriesOf(_)
                | Type::Metaobject(_)
                | Type::UnclearMetaobject(_)
        )
    });
    // `MetafieldValue` reports `product.metafields.custom.photo.width`.
    let lacks_value = !read.only_on_value_of.is_empty();
    // There's nothing to read from `nil`.
    !is_item_of_list(read) && !has_own_check && !lacks_value && read.owner != Type::Nothing
}

/// Such as `images[0]` or `images[index]`.
fn is_item_of_list(read: &PropertyRead) -> bool {
    let is_variable = read.key.name.is_none();
    // It isn't known which property `product[key]` is. For a list the key doesn't matter,
    // because every item has the same type.
    let is_known = !matches!(read.property, Property::Unknown(_));
    read.key.is_number || (is_variable && is_known)
}

fn owners_of(owner: &Type) -> Owners {
    let is_other_object = |one: &Type| match one {
        Type::Object(name) => !WELL_KNOWN_OBJECTS.contains(&name.as_str()),
        Type::Metafield { .. } => true,
        _ => false,
    };
    if possible_types(owner).iter().any(is_other_object) {
        Owners::OtherObjects
    } else {
        Owners::WellKnown
    }
}

/// The types in a `OneOf`, or else the owner alone.
pub fn possible_types(owner: &Type) -> Vec<Type> {
    owner.possible().to_vec()
}

fn verdict_on(
    read: &PropertyRead,
    path: &str,
    objects: &ObjectList,
    settings: &Settings,
) -> Verdict {
    match (&read.property, &read.key.name) {
        (Property::Unknown(reason), _) => Verdict::Unchecked(reason.text()),
        (Property::Missing, Some(name)) => {
            let owner = describe(&read.owner);
            let misplaced = setting_hint(name, &read.owner, path, settings);
            Verdict::Mistake {
                message: format!("The property `{name}` doesn't exist on {owner}."),
                hint: misplaced.or_else(|| hint(name, read, objects)),
            }
        }
        _ => Verdict::Fine,
    }
}

/// Such as `the object \`product\` or a list`.
fn describe(owner: &Type) -> String {
    let mut descriptions: Vec<String> = Vec::new();
    for one in possible_types(owner) {
        let description = match one {
            Type::Object(name) => format!("the object `{name}`"),
            Type::Metafield { .. } => "the object `metafield`".to_string(),
            Type::Text => "a text".to_string(),
            Type::Number => "a number".to_string(),
            Type::Boolean => "a boolean".to_string(),
            Type::List(_) => "a list".to_string(),
            // No property is missing from any other type, or the read isn't counted.
            _ => "this value".to_string(),
        };
        // Two lists of different things are both just a list.
        if !descriptions.contains(&description) {
            descriptions.push(description);
        }
    }
    descriptions.join(" or ")
}

/// For `section.width` when the section has a setting called `width`.
fn setting_hint(name: &str, owner: &Type, path: &str, settings: &Settings) -> Option<String> {
    let Type::Object(object) = owner else {
        return None;
    };
    let has = |scope: Scope| {
        let settings = settings.defined_in(&scope).map(Defined::settings);
        settings.is_some_and(|settings| settings.iter().any(|setting| setting.id == name))
    };
    // A file has only the scopes of its own kind, and a snippet has none.
    let is_setting = match object.as_str() {
        "section" => has(Scope::Section(path.to_string())),
        // In a section it isn't known which type of block it is.
        "block" => settings.every_block_has(path, name) || has(Scope::ThemeBlock(path.to_string())),
        _ => false,
    };
    // Without the variable, because a block can have another name in a loop.
    is_setting.then(|| format!("`{name}` is a setting: read it with `.settings.{name}`."))
}

fn hint(name: &str, read: &PropertyRead, objects: &ObjectList) -> Option<String> {
    let types = possible_types(&read.owner);
    let mut names = Vec::new();
    for one in &types {
        match one {
            Type::Object(object) => names.extend(objects.property_names(object)),
            Type::Metafield { .. } => names.extend(objects.property_names("metafield")),
            Type::Text | Type::List(_) => names.extend(["first", "last", "size"]),
            _ => {}
        }
    }
    read.leave_out_other_texts(&mut names);
    if let Some(similar) = closest_spelling(name, &names) {
        return Some(format!("Did you mean `{similar}`?"));
    }
    if types.iter().all(|one| *one == Type::Text) {
        return Some("A text only has `first`, `last` and `size`.".to_string());
    }
    if types.iter().all(|one| matches!(one, Type::List(_))) {
        let hint = "A list only has `first`, `last` and `size`. Its items can have more.";
        return Some(hint.to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::HashSet;

    use super::Owners::OtherObjects;
    use super::Owners::WellKnown;
    use super::look_at_reads;
    use crate::check::own_check::Verdict;
    use crate::core::model::definitions::Definitions;
    use crate::core::model::definitions::definitions_of;
    use crate::core::model::theme::ThemeModel;
    use crate::core::model::theme::extension_of;
    use crate::core::model::theme::read_theme;
    use crate::core::model::theme::theme_with_definitions;
    use crate::core::model::theme::typed_theme_of;
    use crate::core::model::typing::test_themes::reference_folder;
    use crate::core::model::typing::test_themes::reference_objects;
    use crate::core::model::typing::theme_types::TypeSources;
    use crate::core::objects::reason::Reason;

    const TEXT_HINT: &str = "A text only has `first`, `last` and `size`.";
    const LIST_HINT: &str = "A list only has `first`, `last` and `size`. Its items can have more.";
    /// Gives `x` a product in one case and a collection in the other.
    const EITHER: &str = "{% if a %}{% assign x = product %}{% else %}\
                          {% assign x = collection %}{% endif %}";

    /// Each mistake with its hint, first those of `UnknownProperty`.
    fn mistakes_of(theme: &ThemeModel) -> [Vec<(String, String)>; 2] {
        [WellKnown, OtherObjects].map(|owners| {
            let mut mistakes = Vec::new();
            for looked in look_at_reads(theme, owners) {
                if let Verdict::Mistake { message, hint } = looked.verdict {
                    mistakes.push((message, hint.unwrap_or_default()));
                }
            }
            mistakes
        })
    }

    fn mistakes_in(path: &str, code: &str) -> [Vec<(String, String)>; 2] {
        mistakes_of(&typed_theme_of(&[(path, code)]))
    }

    /// The code has one property that doesn't exist, and `owner` is where it's missing.
    fn mistake(property: &str, owner: &str, hint: &str) -> Vec<(String, String)> {
        let message = format!("The property `{property}` doesn't exist on {owner}.");
        vec![(message, hint.to_string())]
    }

    #[test]
    fn a_property_that_an_object_does_not_have() {
        for (code, property, hint) in [
            (
                "{{ product.title }}{{ product.titel }}",
                "titel",
                "Did you mean `title`?",
            ),
            (
                "{% for item in cart.items %}{{ item.product.vendr }}{% endfor %}",
                "vendr",
                "Did you mean `vendor`?",
            ),
            ("{{ product['zzz'] }}", "zzz", ""),
            // Only the first one is wrong. What comes after it isn't known.
            ("{{ product.titel.size }}", "titel", "Did you mean `title`?"),
        ] {
            let expected = mistake(property, "the object `product`", hint);
            assert_eq!(
                mistakes_in("sections/a.liquid", code),
                [vec![], expected],
                "{code}"
            );
        }
    }

    #[test]
    fn an_extension_reports_only_what_does_not_depend_on_the_theme() {
        let schema = r#"{% schema %}{ "settings": [{ "type": "text", "id": "own" },
            { "type": "text", "id": "collection" }] }{% endschema %}"#;
        let unknown = "{{ settings.logo.x }}{{ section.settings.logo.x }}{{ app.metafields.a.b.value.x }}\
                       {{ block.id }}{{ block.shopify_attributes }}{{ section.id }}\
                       {{ collection.products }}{{ content.x }}{{ metaobject.x }}";
        let wrong = "{{ block.settings.own.width }}{{ product.titel }}";
        let block = format!("{unknown}{wrong}{schema}");

        assert_eq!(
            mistakes_of(&extension_of(&[("blocks/a.liquid", &block)])),
            [
                mistake("width", "a text", TEXT_HINT),
                mistake("titel", "the object `product`", "Did you mean `title`?"),
            ]
        );
    }

    #[test]
    fn a_property_of_something_simpler() {
        for (code, property, owner, hint) in [
            ("{{ product.title.width }}", "width", "a text", TEXT_HINT),
            ("{{ product.price.amount }}", "amount", "a number", ""),
            ("{{ product.available.x }}", "x", "a boolean", ""),
            ("{{ product.images.src }}", "src", "a list", LIST_HINT),
            (
                "{{ product.images.sise }}",
                "sise",
                "a list",
                "Did you mean `size`?",
            ),
            // Liquid has no `empty?` for these, only `== empty`.
            (
                "{% if section.blocks.empty? %}{% endif %}",
                "empty?",
                "a list",
                LIST_HINT,
            ),
            (
                "{% if product.title.empty? %}{% endif %}",
                "empty?",
                "a text",
                TEXT_HINT,
            ),
            // A list of one of two things.
            (
                "{% for m in product.media %}{{ m.sources.url }}{% endfor %}",
                "url",
                "a list",
                LIST_HINT,
            ),
            (
                "{% for i in (1..2) %}{{ forloop.even }}{% endfor %}",
                "even",
                "the object `forloop`",
                "",
            ),
        ] {
            let expected = mistake(property, owner, hint);
            assert_eq!(
                mistakes_in("sections/a.liquid", code),
                [expected, vec![]],
                "{code}"
            );
        }
        let allowed = "{{ product.title.size }}{{ product.title.first }}{{ product.title.last }}\
                       {{ product.images.size }}{{ product.images.first }}{{ product.images.last }}";
        assert_eq!(mistakes_in("sections/a.liquid", allowed), [[], []]);
    }

    #[test]
    fn a_setting_without_settings_before_it() {
        let schema = r#"{% schema %}{ "settings": [{ "type": "text", "id": "width" }],
            "blocks": [{ "type": "a", "name": "A", "settings": [{ "type": "text", "id": "heading" }] }]
        }{% endschema %}"#;
        for (path, object, name, hint) in [
            (
                "sections/a.liquid",
                "section",
                "width",
                "`width` is a setting: read it with `.settings.width`.",
            ),
            ("sections/a.liquid", "section", "heading", ""),
            (
                "blocks/a.liquid",
                "block",
                "width",
                "`width` is a setting: read it with `.settings.width`.",
            ),
            ("snippets/a.liquid", "section", "width", ""),
        ] {
            let code = format!("{{{{ {object}.{name} }}}}{schema}");
            let expected = mistake(name, &format!("the object `{object}`"), hint);
            assert_eq!(
                mistakes_in(path, &code),
                [expected, vec![]],
                "{path}: {code}"
            );
        }
        let code =
            format!("{{% for b in section.blocks %}}{{{{ b.heading }}}}{{% endfor %}}{schema}");
        let hint = "`heading` is a setting: read it with `.settings.heading`.";
        let expected = mistake("heading", "the object `block`", hint);
        assert_eq!(mistakes_in("sections/a.liquid", &code), [expected, vec![]]);

        // The block may be the other one, which has no heading.
        let two_types = code.replace(
            r#""blocks": ["#,
            r#""blocks": [{ "type": "b", "name": "B" }, "#,
        );
        let expected = mistake("heading", "the object `block`", "");
        let found = mistakes_in("sections/a.liquid", &two_types);
        assert_eq!(found, [expected, vec![]]);
    }

    #[test]
    fn one_of_several_types_is_enough() {
        // Only products have a vendor, and only collections have a sort order.
        let fine = format!("{EITHER}{{{{ x.vendor }}}}{{{{ x.sort_by }}}}");
        assert_eq!(mistakes_in("sections/a.liquid", &fine), [[], []]);

        let code = format!("{EITHER}{{{{ x.titel }}}}");
        let owner = "the object `product` or the object `collection`";
        let expected = mistake("titel", owner, "Did you mean `title`?");
        assert_eq!(mistakes_in("sections/a.liquid", &code), [vec![], expected]);

        let or_unknown = "{% if a %}{% assign x = product %}{% else %}\
                          {% assign x = shop.metafields.a.b %}{% endif %}{{ x.titel }}";
        assert_eq!(mistakes_in("sections/a.liquid", or_unknown), [[], []]);
    }

    #[test]
    fn a_key_in_brackets_that_can_be_several_texts() {
        let keys = "{% assign keys = 'title,vendr' | split: ',' %}{% for key in keys %}";
        let with_key = |property: &str, owner: &str, hint: &str| {
            let (message, hint) = mistake(property, owner, hint).remove(0);
            let key = format!("The key in the brackets can be `{property}`.");
            vec![(format!("{message} {key}"), hint)]
        };
        let vendr = with_key("vendr", "the object `product`", "Did you mean `vendor`?");
        // The hint doesn't name the other text, which the code has on purpose.
        let with_both = "{% assign keys = 'vendor,vendr' | split: ',' %}\
                         {% for key in keys %}{{ product[key] }}{% endfor %}";
        let without_hint = vec![(vendr[0].0.clone(), String::new())];
        let found = mistakes_in("sections/a.liquid", with_both);
        assert_eq!(found, [vec![], without_hint]);
        for (read, expected) in [
            ("{{ product[key] }}", [vec![], vendr]),
            // `width` is read from a text.
            (
                "{% if key == 'title' %}{{ product[key].width }}{% endif %}",
                [mistake("width", "a text", TEXT_HINT), vec![]],
            ),
            // It gives nothing, but Shopify doesn't say so.
            ("{{ product.images[key] }}", [vec![], vec![]]),
        ] {
            let code = format!("{keys}{read}{{% endfor %}}");
            assert_eq!(mistakes_in("sections/a.liquid", &code), expected, "{read}");
        }
    }

    #[test]
    fn beyond_the_value_of_a_metafield() {
        let definitions = r#"{
            "version": 1, "source": null, "reduced": false,
            "read": { "metafields": ["product"], "metaobjects": false },
            "metafields": { "product": { "custom": {
                "text": { "type": "single_line_text_field" },
                "other": { "type": "product_reference" },
                "author": { "type": "metaobject_reference", "metaobjects": ["author"] },
                "authors": { "type": "list.metaobject_reference", "metaobjects": ["author"] }
            } } },
            "metaobjects": { "author": { "name": { "type": "single_line_text_field" } } }
        }"#;
        for (code, expected) in [
            (
                "text.value.width",
                [mistake("width", "a text", TEXT_HINT), vec![]],
            ),
            (
                "other.value.titel",
                [
                    vec![],
                    mistake("titel", "the object `product`", "Did you mean `title`?"),
                ],
            ),
            (
                "text.vlaue",
                [
                    vec![],
                    mistake("vlaue", "the object `metafield`", "Did you mean `value`?"),
                ],
            ),
            (
                "author.value.name.value.width",
                [mistake("width", "a text", TEXT_HINT), vec![]],
            ),
            (
                "author.value.system.handel",
                [
                    vec![],
                    mistake(
                        "handel",
                        "the object `metaobject_system`",
                        "Did you mean `handle`?",
                    ),
                ],
            ),
            // `UndefinedMetaobject` reports this one.
            ("author.value.nme.value", [vec![], vec![]]),
            // A list of references isn't a plain list.
            (
                "authors.value.count.width",
                [mistake("width", "a number", ""), vec![]],
            ),
            ("authors.value.size.width", [vec![], vec![]]),
            ("authors.value.name", [vec![], vec![]]),
            // `UndefinedMetafield` reports this one.
            ("txt.value.width", [vec![], vec![]]),
            // The number of entries.
            (
                "text }}{{ metaobjects.author.values_count.width",
                [mistake("width", "a number", ""), vec![]],
            ),
        ] {
            let code = format!("{{{{ product.metafields.custom.{code} }}}}");
            let theme = theme_with_definitions(
                &[("sections/a.liquid", &code)],
                definitions_of(&[("definitions.json", definitions)]),
            );
            assert_eq!(mistakes_of(&theme), expected, "{code}");
        }
    }

    #[test]
    fn what_may_exist_is_not_reported() {
        let code = "{% doc %}\n  @param {string} tint\n  @param {string[]} tints\n{% enddoc %}\
                    {{ tint.rgb }}{% for c in tints %}{{ c.rgb }}{% endfor %}\
                    {{ product.empty? }}{{ section.empty? }}{{ section.index? }}{{ product.gift_card }}\
                    {% assign link = link | default: false %}{{ link.object }}\
                    {% unless menu %}{% assign menu = 1 %}{% endunless %}{{ menu.links }}\
                    {% for i in (1..2) %}{{ forloop.name }}{% endfor %}\
                    {% for tag in current_tags %}{{ tag.total_count }}{% endfor %}\
                    {% form 'localization' %}{{ form.current_locale }}{% endform %}";
        assert_eq!(mistakes_in("snippets/a.liquid", code), [[], []]);
    }

    /// Every report there was looked up by hand, and none was surely a mistake. A new one
    /// is most likely a gap in Shopify's list, for `corrections.json`.
    #[test]
    fn nothing_is_reported_in_the_reference_themes() {
        for theme in ["horizon", "dawn", "skeleton", "bootshop"] {
            let folder = reference_folder().join(theme);
            let sources = TypeSources {
                objects: reference_objects(),
                definitions: Definitions::default(),
            };
            let model = read_theme(&folder, &HashSet::new(), Some(sources));
            assert_eq!(mistakes_of(&model.ok().unwrap()), [[], []], "{theme}");
        }
    }

    #[test]
    fn each_read_is_counted_by_one_check_at_most() {
        // `UndefinedSetting` counts these, also when it isn't clear whose settings they are.
        let settings = "{{ settings.a }}{{ section.settings.b }}\
                        {% assign s = section.settings %}\
                        {% if a %}{% assign s = block.settings %}{% endif %}{{ s.missing }}";
        // `nil` has no properties, and an item of a list isn't one.
        let not_counted = "{% assign x = nil %}{{ x.titel }}{{ card[0] }}";
        // `UndefinedMetaobject` counts the types and fields here, and nobody the handle. That
        // `closest` has a `metaobject` is counted.
        let metaobjects = "{{ metaobjects.author.jane.name }}{{ metaobject.name }}\
                           {{ closest.metaobject.author.name }}";
        // `card` could be anything.
        let well_known = "{{ product.title.size }}{{ card.title.size }}{{ card[key] }}";
        // `UndefinedMetafield` counts which metafield it is.
        let other_objects = "{{ product.titel }}{{ product.images[index] }}{{ product[key] }}\
                             {{ product.metafields.custom[key] }}";
        let theme = typed_theme_of(&[(
            "blocks/a.liquid",
            &format!("{settings}{not_counted}{metaobjects}{well_known}{other_objects}"),
        )]);

        let count = |owners| {
            let mut checked = 0;
            let mut unchecked: BTreeMap<&str, usize> = BTreeMap::new();
            for looked in look_at_reads(&theme, owners) {
                match looked.verdict {
                    Verdict::Fine | Verdict::Mistake { .. } => checked += 1,
                    Verdict::Unchecked(reason) => *unchecked.entry(reason).or_default() += 1,
                }
            }
            (checked, unchecked)
        };
        let from_card = (Reason::MaybePassed.text(), 3);
        // `.settings` itself is read three times, and then there's `size`.
        assert_eq!(count(WellKnown), (4, [from_card].into()));
        // `closest.metaobject`, `product.title`, `titel`, `images` and `metafields`.
        let computed = (Reason::ComputedName.text(), 1);
        assert_eq!(count(OtherObjects), (5, [computed].into()));
    }
}

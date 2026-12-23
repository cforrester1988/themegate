//! `UnknownProperty` reports a property that the thing it's read from doesn't have, such
//! as `product.titel`. Liquid gives no error for it and prints nothing.

use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::similar_name::similar_name;
use crate::core::model::theme::ThemeModel;
use crate::core::model::typing::follow::PropertyRead;
use crate::core::objects::list::ObjectList;
use crate::core::objects::list::Property;
use crate::core::objects::types::Type;
use crate::core::report::Severity;

pub const CHECK: OwnCheck = OwnCheck {
    name: "UnknownProperty",
    severity: Severity::Warning,
    is_on_by_default: false,
    uses_types: true,
    looks_at: "property reads",
    run,
};

fn run(theme: &ThemeModel) -> Vec<Looked> {
    let mut looked = Vec::new();
    let Some(types) = &theme.types else {
        return looked;
    };
    for placed in &types.reads {
        if let Some(verdict) = verdict_on(&placed.read, &types.objects) {
            looked.push(Looked {
                place: placed.place.clone(),
                verdict,
            });
        }
    }
    looked
}

/// Nothing for what isn't a property, or belongs to another check.
fn verdict_on(read: &PropertyRead, objects: &ObjectList) -> Option<Verdict> {
    let owner = &read.owner;
    // `UndefinedSetting` looks at the settings themselves, and there's nothing to read
    // from `nil`.
    if read.key.is_number || matches!(owner, Type::Settings(_) | Type::Nothing) {
        return None;
    }
    match (&read.property, &read.key.name) {
        (Property::Unknown(reason), _) => Some(Verdict::Unchecked(reason.text())),
        // `images[index]` is an item of the list.
        (_, None) => None,
        (Property::Exists(_), Some(_)) => Some(Verdict::Fine),
        (Property::Missing, Some(name)) => Some(Verdict::Mistake {
            message: format!(
                "The property `{name}` doesn't exist on {}.",
                describe(owner)
            ),
            hint: hint(name, owner, objects),
        }),
    }
}

fn describe(owner: &Type) -> String {
    match owner {
        Type::Text => "a text".to_string(),
        Type::Number => "a number".to_string(),
        Type::Boolean => "a boolean".to_string(),
        Type::List(_) | Type::ListByHandle(_) => "a list".to_string(),
        Type::Object(name) => format!("the object `{name}`"),
        Type::Settings(_) => "settings".to_string(),
        Type::OneOf(types) => {
            let types: Vec<String> = types.iter().map(describe).collect();
            types.join(" or ")
        }
        // Nothing is missing from these two.
        Type::Nothing | Type::Unknown(_) => "an unknown value".to_string(),
    }
}

fn hint(name: &str, owner: &Type, objects: &ObjectList) -> Option<String> {
    if let Some(similar) = similar_name(name, &property_names(owner, objects)) {
        return Some(format!("Did you mean `{similar}`?"));
    }
    match owner {
        Type::Text => Some("A text only has `first`, `last` and `size`.".to_string()),
        Type::List(_) => {
            Some("A list only has `first`, `last` and `size`. Its items can have more.".to_string())
        }
        _ => None,
    }
}

/// The names that can be meant instead.
fn property_names<'a>(owner: &Type, objects: &'a ObjectList) -> Vec<&'a str> {
    match owner {
        Type::Text | Type::List(_) => vec!["first", "last", "size"],
        Type::Object(object) => objects.property_names(object),
        Type::OneOf(types) => {
            let names = types.iter().map(|one| property_names(one, objects));
            names.collect::<Vec<_>>().concat()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::HashSet;

    use super::run;
    use crate::check::own_check::Verdict;
    use crate::core::model::theme::read_theme;
    use crate::core::model::theme::typed_theme_of;
    use crate::core::model::typing::test_themes::reference_folder;
    use crate::core::model::typing::test_themes::reference_objects;
    use crate::core::objects::reason::Reason;

    const TEXT_HINT: Option<&str> = Some("A text only has `first`, `last` and `size`.");
    const LIST_HINT: Option<&str> =
        Some("A list only has `first`, `last` and `size`. Its items can have more.");

    /// What the check says about the code of a section. Every other read is fine.
    fn mistakes_in(code: &str) -> Vec<(String, Option<String>)> {
        let mut mistakes = Vec::new();
        for looked in run(&typed_theme_of(&[("sections/a.liquid", code)])) {
            if let Verdict::Mistake { message, hint } = looked.verdict {
                mistakes.push((message, hint));
            }
        }
        mistakes
    }

    fn assert_mistake(code: &str, message: &str, hint: Option<&str>) {
        let expected = (message.to_string(), hint.map(str::to_string));
        assert_eq!(mistakes_in(code), [expected], "{code}");
    }

    #[test]
    fn a_property_that_an_object_does_not_have() {
        assert_mistake(
            "{{ product.title }}{{ product.titel }}",
            "The property `titel` doesn't exist on the object `product`.",
            Some("Did you mean `title`?"),
        );
        assert_mistake(
            "{% for item in cart.items %}{{ item.product.vendr }}{% endfor %}",
            "The property `vendr` doesn't exist on the object `product`.",
            Some("Did you mean `vendor`?"),
        );
        assert_mistake(
            "{{ product['zzz'] }}",
            "The property `zzz` doesn't exist on the object `product`.",
            None,
        );
        // Only the first one is wrong. What comes after it isn't known.
        assert_mistake(
            "{{ product.titel.size }}",
            "The property `titel` doesn't exist on the object `product`.",
            Some("Did you mean `title`?"),
        );
    }

    #[test]
    fn a_property_of_something_that_is_not_an_object() {
        for (code, message, hint) in [
            (
                "{{ product.title.width }}",
                "The property `width` doesn't exist on a text.",
                TEXT_HINT,
            ),
            (
                "{{ product.price.amount }}",
                "The property `amount` doesn't exist on a number.",
                None,
            ),
            (
                "{{ product.available.x }}",
                "The property `x` doesn't exist on a boolean.",
                None,
            ),
            (
                "{{ product.images.src }}",
                "The property `src` doesn't exist on a list.",
                LIST_HINT,
            ),
            (
                "{{ product.images.sise }}",
                "The property `sise` doesn't exist on a list.",
                Some("Did you mean `size`?"),
            ),
        ] {
            assert_mistake(code, message, hint);
        }
        let allowed = "{{ product.title.size }}{{ product.title.first }}{{ product.title.last }}\
                       {{ product.images.size }}{{ product.images.first }}{{ product.images.last }}";
        assert_eq!(mistakes_in(allowed), []);
    }

    #[test]
    fn one_of_several_types_is_enough() {
        let either = "{% if a %}{% assign x = product %}{% else %}{% assign x = collection %}\
                      {% endif %}";
        // Only products have a vendor, and only collections have a sort order.
        let fine = format!("{either}{{{{ x.vendor }}}}{{{{ x.sort_by }}}}");
        assert_eq!(mistakes_in(&fine), []);
        assert_mistake(
            &format!("{either}{{{{ x.titel }}}}"),
            "The property `titel` doesn't exist on the object `product` or the object `collection`.",
            Some("Did you mean `title`?"),
        );
        let or_unknown = "{% if a %}{% assign x = product %}{% else %}{% assign x = shop.metafields.a.b %}\
                          {% endif %}{{ x.titel }}";
        assert_eq!(mistakes_in(or_unknown), []);
    }

    /// A color prints as a text, so that's what Shopify's own themes call it.
    #[test]
    fn a_text_parameter_can_be_a_color() {
        let code = "{% doc %}\n  @param {string} tint\n{% enddoc %}\
                    {{ tint.rgb }}{{ tint.size }}{{ tint.width }}";
        assert_mistake(
            code,
            "The property `width` doesn't exist on a text or the object `color`.",
            None,
        );
    }

    /// Every report there was looked up by hand, and none was surely a mistake. A new one
    /// is most likely a gap in Shopify's list, for `corrections.json`.
    #[test]
    fn nothing_is_reported_in_the_reference_themes() {
        for theme in ["horizon", "dawn", "skeleton", "bootshop"] {
            let folder = reference_folder().join(theme);
            let model = read_theme(&folder, &HashSet::new(), Some(reference_objects()));
            let mut mistakes = Vec::new();
            for looked in run(&model.ok().unwrap()) {
                if let Verdict::Mistake { message, .. } = looked.verdict {
                    let line = looked.place.start.line;
                    mistakes.push(format!("{}:{line}: {message}", looked.place.path));
                }
            }
            assert_eq!(mistakes, Vec::<String>::new(), "{theme}");
        }
    }

    #[test]
    fn what_is_not_known_is_counted_and_not_reported() {
        // Checked: `title`, `titel`, `images` twice, `width`, `metafields` and `settings`.
        // Settings belong to another check, an item isn't a property, and `nil` has none.
        let code = "{{ product.title }}{{ product.titel }}{{ product.images[0].width }}\
                    {{ product[key] }}{{ product.images[index] }}\
                    {{ card.title.size }}{{ card[key] }}{{ card[0] }}\
                    {{ product.metafields.custom[key] }}\
                    {{ settings.a }}{{ section.settings.b }}\
                    {% assign x = nil %}{{ x.titel }}";
        let mut checked = 0;
        let mut unchecked: BTreeMap<&str, usize> = BTreeMap::new();
        for looked in run(&typed_theme_of(&[("sections/a.liquid", code)])) {
            match looked.verdict {
                Verdict::Fine | Verdict::Mistake { .. } => checked += 1,
                Verdict::Unchecked(reason) => *unchecked.entry(reason).or_default() += 1,
            }
        }
        assert_eq!(checked, 7);
        let expected = [
            (Reason::Undeclared.text(), 3),
            (Reason::ComputedName.text(), 1),
            (Reason::StoreDefinition.text(), 2),
        ];
        assert_eq!(unchecked, expected.into());
    }
}

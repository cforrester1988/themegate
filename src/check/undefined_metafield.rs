//! `UndefinedMetafield` reports a metafield that the project's definitions files don't have,
//! such as `product.metafields.custom.lead_tme`. Liquid gives no error for it and prints
//! nothing.

use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::property_reads::possible_types;
use crate::check::similar_name::closest_spelling;
use crate::core::model::definitions::Definitions;
use crate::core::model::definitions::SHOPIFY_FILE;
use crate::core::model::theme::ThemeModel;
use crate::core::model::typing::follow::PropertyRead;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::report::Severity;

pub const CHECK: OwnCheck = OwnCheck {
    name: "UndefinedMetafield",
    severity: Severity::Warning,
    is_on_by_default: false,
    uses_types: true,
    looks_at: "metafield reads",
    run: |theme, settings| run(theme, &settings.ignored_namespaces),
};

pub const UNREAD_JSON: &str = "the JSON can't be read";
/// What to do when the code is right and the file is old.
pub const IMPORT_AGAIN: &str = "If the store has it, save and import the definitions again.";

/// A metafield as the code names it. `kind` is the kind of object it's read from.
struct Metafield {
    kind: String,
    namespace: String,
    key: String,
}

fn run(theme: &ThemeModel, ignored_namespaces: &[String]) -> Vec<Looked> {
    let mut looked = Vec::new();
    let Some(types) = &theme.types else {
        return looked;
    };
    for placed in types.reads.iter().chain(&types.reads_in_json) {
        if let Some(verdict) = verdict_on(&placed.read, ignored_namespaces, &types.definitions) {
            looked.push(Looked {
                place: placed.place.clone(),
                verdict,
            });
        }
    }
    for json in &types.unread_json {
        if json.may_read_metafields {
            looked.push(Looked {
                place: json.place.clone(),
                verdict: Verdict::Unchecked(UNREAD_JSON),
            });
        }
    }
    looked
}

/// Nothing when the read says nothing about which metafield it is. Of
/// `product.metafields.custom.size.value` only `size` does.
fn verdict_on(
    read: &PropertyRead,
    ignored_namespaces: &[String],
    definitions: &Definitions,
) -> Option<Verdict> {
    let metafields = metafields_of(read);
    if metafields.is_empty() {
        return why_unclear(read).map(Verdict::Unchecked);
    }
    if metafields
        .iter()
        .any(|metafield| ignored_namespaces.contains(&metafield.namespace))
    {
        return Some(Verdict::Unchecked("`ignoreNamespaces` has the namespace"));
    }
    Some(match read.property {
        Property::Unknown(Reason::NoDefinition) => Verdict::Mistake {
            message: message(&metafields, definitions),
            hint: Some(hint(&metafields, definitions)),
        },
        Property::Unknown(reason) => Verdict::Unchecked(reason.text()),
        Property::Exists(_) | Property::Missing => Verdict::Fine,
    })
}

/// The metafield that is read, once for each kind of object it can be read from.
fn metafields_of(read: &PropertyRead) -> Vec<Metafield> {
    let mut metafields = Vec::new();
    for owner in possible_types(&read.owner) {
        if let Type::MetafieldNamespace { kind, namespace } = owner {
            metafields.push(Metafield {
                kind,
                namespace,
                key: read.key.name.clone().unwrap_or_default(),
            });
        }
    }
    metafields
}

/// Why nobody can tell which metafield the code reads, when it seems to read one.
fn why_unclear(read: &PropertyRead) -> Option<&'static str> {
    let reason = match &read.property {
        Property::Exists(found) if read.is_last && is_or_can_be_namespace(found) => {
            return Some("the code reads a whole namespace, not one metafield");
        }
        Property::Unknown(reason) => reason.text(),
        _ => return None,
    };
    // `card.metafields`, when it isn't known what a card is.
    let is_from_unknown_object = read.key.name.as_deref() == Some("metafields");
    // `product.metafields[name]`
    let has_computed_namespace = possible_types(&read.owner)
        .iter()
        .any(|owner| matches!(owner, Type::Metafields(_)));
    (is_from_unknown_object || has_computed_namespace).then_some(reason)
}

fn is_or_can_be_namespace(found: &Type) -> bool {
    possible_types(found)
        .iter()
        .any(|one| matches!(one, Type::MetafieldNamespace { .. }))
}

fn message(metafields: &[Metafield], definitions: &Definitions) -> String {
    let mut names = Vec::new();
    let mut files = Vec::new();
    for Metafield {
        kind,
        namespace,
        key,
    } in metafields
    {
        names.push(format!("`{kind}.metafields.{namespace}.{key}`"));
        for file in definitions.files_covering(kind, namespace) {
            if !files.contains(&file) {
                files.push(file);
            }
        }
    }
    format!(
        "The metafield {} isn't defined in {}.",
        names.join(" or "),
        files.join(" or ")
    )
}

/// The likely name, and what to do when the code is right and the file is old.
fn hint(metafields: &[Metafield], definitions: &Definitions) -> String {
    let is_shopifys_file = metafields.iter().any(|metafield| {
        let files = definitions.files_covering(&metafield.kind, &metafield.namespace);
        files.iter().any(|file| file.ends_with(SHOPIFY_FILE))
    });
    let refresh = if is_shopifys_file {
        "If the store has it, run `shopify theme metafields pull` again."
    } else {
        IMPORT_AGAIN
    };
    let likely = metafields
        .iter()
        .find_map(|metafield| likely_name(metafield, definitions));
    match likely {
        Some(likely) => format!("{likely} {refresh}"),
        None => refresh.to_string(),
    }
}

fn likely_name(missing: &Metafield, definitions: &Definitions) -> Option<String> {
    let mut keys = Vec::new();
    let mut namespaces = Vec::new();
    let mut other_kinds = Vec::new();
    for (kind, namespace, key) in definitions.metafield_names() {
        let is_same_kind = kind == missing.kind;
        let is_same_namespace = namespace == missing.namespace;
        let is_same_key = key == missing.key;
        if is_same_namespace && is_same_key {
            other_kinds.push(kind);
        } else if is_same_kind && is_same_namespace {
            keys.push(key);
        } else if is_same_kind && is_same_key {
            namespaces.push(namespace);
        }
    }
    if let Some(kind) = other_kinds.first() {
        return Some(format!("It's defined for `{kind}`."));
    }
    let similar = closest_spelling(&missing.key, &keys)
        .or_else(|| closest_spelling(&missing.namespace, &namespaces));
    similar.map(|name| format!("Did you mean `{name}`?"))
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::check::own_check::Verdict;
    use crate::core::model::definitions::Definitions;
    use crate::core::model::definitions::definitions_of;
    use crate::core::model::theme::theme_with_definitions;

    const STORE: &str = r#"{
        "version": 1, "source": "example.myshopify.com", "reduced": false,
        "read": {
            "metafields": ["product", "variant"], "namespaces": ["my-app"], "metaobjects": true
        },
        "metafields": {
            "product": {
                "custom": {
                    "lead_time": { "type": "number_integer" },
                    "author": { "type": "metaobject_reference", "metaobjects": ["author"] }
                },
                "my-app": { "badge": { "type": "boolean" } }
            },
            "variant": { "custom": { "pack_size": { "type": "number_integer" } } }
        },
        "metaobjects": { "author": { "name": { "type": "single_line_text_field" } } }
    }"#;
    const REFRESH: &str = "If the store has it, save and import the definitions again.";

    fn store() -> Definitions {
        definitions_of(&[("store.json", STORE)])
    }

    /// Each verdict in one text: `fine`, a message with its hint, or why it isn't checked.
    fn verdicts(path: &str, text: &str, definitions: Definitions) -> Vec<String> {
        let theme = theme_with_definitions(&[(path, text)], definitions);
        let looked = run(&theme, &["reviews".to_string()]);
        looked
            .into_iter()
            .map(|looked| match looked.verdict {
                Verdict::Fine => "fine".to_string(),
                Verdict::Mistake { message, hint } => format!("{message} {}", hint.unwrap()),
                Verdict::Unchecked(reason) => reason.to_string(),
            })
            .collect()
    }

    /// For code with one mistake in it.
    fn missing(name: &str, hint: &str) -> Vec<String> {
        let file = "store.json (from example.myshopify.com)";
        vec![format!(
            "The metafield {name} isn't defined in {file}. {hint}{REFRESH}"
        )]
    }

    #[test]
    fn a_metafield_without_a_definition() {
        for (code, name, hint) in [
            (
                "{{ product.metafields.custom.lead_tme }}",
                "`product.metafields.custom.lead_tme`",
                "Did you mean `lead_time`? ",
            ),
            (
                "{{ product.metafields.custm.lead_time.value }}",
                "`product.metafields.custm.lead_time`",
                "Did you mean `custom`? ",
            ),
            (
                "{{ product.metafields.custom.pack_size }}",
                "`product.metafields.custom.pack_size`",
                "It's defined for `variant`. ",
            ),
            (
                "{{ product.metafields['my-app']['bagde'] }}",
                "`product.metafields.my-app.bagde`",
                "Did you mean `badge`? ",
            ),
            (
                "{% for line in cart.items %}{{ line.variant.metafields.custom.zzz | default: 1 }}\
                 {% endfor %}",
                "`variant.metafields.custom.zzz`",
                "",
            ),
        ] {
            // An assigned value is read once.
            let found = verdicts("sections/a.liquid", code, store());
            assert_eq!(found, missing(name, hint), "{code}");
        }
    }

    #[test]
    fn one_kind_of_owner_with_the_metafield_is_enough() {
        let either = "{% if a %}{% assign o = product %}{% else %}\
                      {% assign o = product.selected_variant %}{% endif %}";
        let found = verdicts(
            "sections/a.liquid",
            &format!(
                "{either}{{{{ o.metafields.custom.lead_time }}}}{{{{ o.metafields.custom.pack_size }}}}"
            ),
            store(),
        );
        assert_eq!(found, ["fine", "fine"]);
        let code = format!("{either}{{{{ o.metafields.custom.zzz }}}}");
        let names = "`product.metafields.custom.zzz` or `variant.metafields.custom.zzz`";
        assert_eq!(
            verdicts("sections/a.liquid", &code, store()),
            missing(names, "")
        );
    }

    #[test]
    fn what_cannot_be_decided_is_counted_with_a_reason() {
        let not_covered = "no definitions file covers these metafields";
        let computed = "the property's name is only known when the page is built";
        for (code, reason) in [
            ("{{ customer.metafields.custom.x }}", not_covered),
            // An app's own data has no definitions, so no file can cover it.
            ("{{ app.metafields.my-app.x }}", not_covered),
            ("{{ product.metafields.custom[key] }}", computed),
            ("{{ product.metafields[space].x.value }}", computed),
            (
                "{{ product.metafields.app--1--shoes.x }}",
                "an app can hide its definitions, and no file covers them",
            ),
            (
                "{{ product.metafields['$app:shoes'].chart.value }}",
                "an app can hide its definitions, and no file covers them",
            ),
            (
                "{% for field in product.metafields.custm %}{{ field | last }}{% endfor %}",
                "the code reads a whole namespace, not one metafield",
            ),
            (
                "{{ product.metafields.reviews.rating.value.rating }}",
                "`ignoreNamespaces` has the namespace",
            ),
            (
                "{{ product.metafields.custom.size }}",
                "`size`, `first` and `last` also work without a metafield of that name",
            ),
            (
                "{{ card.metafields.custom.x }}",
                "nothing here gives the name a value, but another file may",
            ),
        ] {
            assert_eq!(
                verdicts("blocks/a.liquid", code, store()),
                [reason],
                "{code}"
            );
        }
        let code = "{{ product.metafields.custom.lead_time }}";
        let without_files = verdicts("blocks/a.liquid", code, Definitions::default());
        assert_eq!(without_files, [not_covered]);

        let other_type = STORE.replace("number_integer", "number_decimal");
        let files = [("a.json", STORE), ("b.json", other_type.as_str())];
        let disagreeing = verdicts("blocks/a.liquid", code, definitions_of(&files));
        assert_eq!(disagreeing, ["definitions files give it two types"]);
    }

    #[test]
    fn a_name_missing_from_a_reduced_file_may_only_need_a_refresh() {
        let reduced = STORE.replace("\"reduced\": false", "\"reduced\": true");
        let found = verdicts(
            "sections/a.liquid",
            "{{ product.metafields.custom.zzz }}",
            definitions_of(&[("used.json", &reduced), ("store.json", STORE)]),
        );
        let message = "The metafield `product.metafields.custom.zzz` isn't defined in used.json \
                       (from example.myshopify.com; it holds only the names that some code used \
                       when it was made) or store.json (from example.myshopify.com).";
        assert_eq!(found, [format!("{message} {REFRESH}")]);
    }

    #[test]
    fn a_setting_that_the_theme_editor_connected() {
        let template = r#"/* Written by Shopify */
        { "sections": { "main": { "type": "a", "name": "{{ product.metafields.not.rendered }}",
            "blocks": { "b": { "type": "text", "settings": {
                "one": "{{ closest.product.metafields.custom.lead_time.value }}",
                "two": "{{ product.metafields.custom.lead_tme.value }}",
                "three": "<p title=\"é\">{{ product.metafields['reviews'].rating.value }}<\/p>",
                "four": ["{{ section.settings.product.metafields.custom.x.value }}"]
            } } }
        } }, "order": ["main"] }"#;
        for path in ["templates/product.json", "sections/header-group.json"] {
            let found = verdicts(path, template, store());
            let expected = [
                "fine",
                &missing(
                    "`product.metafields.custom.lead_tme`",
                    "Did you mean `lead_time`? ",
                )[0],
                "`ignoreNamespaces` has the namespace",
                "Shopify gives the name only to some files and tags",
            ];
            assert_eq!(found, expected, "{path}");
        }

        let theme = theme_with_definitions(&[("templates/product.json", template)], store());
        let marked = run(&theme, &[]).into_iter().map(|looked| {
            let code = looked.place.code;
            code.first_line()[code.marked()].to_string()
        });
        let marked: Vec<String> = marked.collect();
        // The whole value where the JSON writes it in another way than Liquid sees it.
        let whole = r#""<p title=\"é\">{{ product.metafields['reviews'].rating.value }}<\/p>""#;
        assert_eq!(marked, ["lead_time", "lead_tme", whole, "metafields"]);

        let broken = template.replace("\"order\"", "order\"");
        let found = verdicts("templates/product.json", &broken, store());
        assert_eq!(found, ["the JSON can't be read"]);
        // The check on metaobjects counts this one.
        let other = r#"{ "sections": "{{ closest.metaobject.author.x }}" "#;
        assert!(verdicts("templates/product.json", other, store()).is_empty());
    }
}

//! `UndefinedMetaobject` reports a type of metaobject that the project's definitions files
//! don't have, and a field that its type doesn't have, such as `author.biograpy`. Liquid
//! gives no error for either and prints nothing.

use crate::check::computed_key::judge_read;
use crate::check::from_callers::verdict_from_callers;
use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::property_reads::possible_types;
use crate::check::similar_name::closest_spelling;
use crate::check::undefined_metafield::IMPORT_AGAIN;
use crate::check::undefined_metafield::UNREAD_JSON;
use crate::core::model::theme::ThemeModel;
use crate::core::model::typing::metaobjects::why_type_is_unknown;
use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::model::typing::theme_types::ThemeTypes;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::report::Severity;

pub const CHECK: OwnCheck = OwnCheck {
    name: "UndefinedMetaobject",
    severity: Severity::Warning,
    is_on_by_default: false,
    uses_types: true,
    looks_at: "metaobject types and fields",
    run: |theme, _| run(theme),
};

fn run(theme: &ThemeModel) -> Vec<Looked> {
    let mut looked = Vec::new();
    let Some(types) = &theme.types else {
        return looked;
    };
    for placed in types.reads.iter().chain(&types.reads_in_json) {
        if let Some(verdict) = judge_read(&placed.read, |read| verdict_on(read, types)) {
            looked.push(Looked {
                place: placed.place.clone(),
                verdict: verdict_from_callers(verdict, placed.from_callers.as_ref()),
            });
        }
    }
    for named in &types.named_metaobjects {
        looked.push(Looked {
            place: named.place.clone(),
            verdict: verdict_on_type(&named.name, &[], types),
        });
    }
    for json in &types.unread_json {
        if json.may_read_metaobjects {
            looked.push(Looked {
                place: json.place.clone(),
                verdict: Verdict::Unchecked(UNREAD_JSON),
            });
        }
    }
    looked
}

/// Nothing when the read names neither a type nor a field. Of
/// `metaobjects.author.jane.name.value` only `author` and `name` do.
fn verdict_on(read: &PropertyRead, types: &ThemeTypes) -> Option<Verdict> {
    let owners = possible_types(&read.owner);
    let names_a_type = owners
        .iter()
        .any(|owner| matches!(owner, Type::Metaobjects | Type::ClosestMetaobjects));
    if names_a_type {
        return Some(match &read.key.name {
            Some(name) => verdict_on_type(name, &read.texts_of_key, types),
            None => Verdict::Unchecked(Reason::ComputedName.text()),
        });
    }
    let names_a_field = owners
        .iter()
        .any(|owner| matches!(owner, Type::Metaobject(_) | Type::UnclearMetaobject(_)));
    if names_a_field {
        return Some(verdict_on_field(read, &owners, types));
    }
    // What's left is a handle, which isn't for a definition to say, or something like
    // `metaobjects.author.size`, which nobody can tell.
    let is_from_entries = owners
        .iter()
        .any(|owner| matches!(owner, Type::EntriesOf(_)));
    match read.property {
        Property::Unknown(reason) if is_from_entries => Some(Verdict::Unchecked(reason.text())),
        _ => None,
    }
}

fn verdict_on_field(read: &PropertyRead, owners: &[Type], types: &ThemeTypes) -> Verdict {
    let mut metaobjects = Vec::new();
    for owner in owners {
        if let Type::Metaobject(metaobject) = owner {
            metaobjects.push(metaobject.clone());
        }
    }
    match (&read.property, &read.key.name) {
        (Property::Unknown(Reason::NoMetaobjectField), Some(field)) => Verdict::Mistake {
            message: message_on_field(field, &metaobjects, types),
            hint: Some(hint_on_field(field, read, &metaobjects, types)),
        },
        (Property::Unknown(reason), _) => Verdict::Unchecked(reason.text()),
        (Property::Exists(_) | Property::Missing, _) => Verdict::Fine,
    }
}

/// A hint doesn't name one of the `other_texts` that the key can be.
fn verdict_on_type(metaobject: &str, other_texts: &[String], types: &ThemeTypes) -> Verdict {
    let definitions = &types.definitions;
    match why_type_is_unknown(metaobject, definitions) {
        None => Verdict::Fine,
        Some(Reason::NoMetaobjectType) => {
            let files = definitions.files_covering_metaobject(metaobject);
            let fields = definitions.metaobject_fields();
            let mut names: Vec<&str> = fields.iter().map(|(name, _)| *name).collect();
            names.retain(|name| !other_texts.iter().any(|text| text == name));
            let similar = closest_spelling(metaobject, &names);
            Verdict::Mistake {
                message: format!(
                    "The metaobject type `{metaobject}` isn't defined in {}.",
                    files.join(" or ")
                ),
                hint: Some(with_likely_name(similar)),
            }
        }
        Some(reason) => Verdict::Unchecked(reason.text()),
    }
}

fn message_on_field(field: &str, metaobjects: &[String], types: &ThemeTypes) -> String {
    let mut files = Vec::new();
    for metaobject in metaobjects {
        for file in types.definitions.files_covering_metaobject(metaobject) {
            if !files.contains(&file) {
                files.push(file);
            }
        }
    }
    format!(
        "The field `{field}` of the metaobject `{}` isn't defined in {}.",
        metaobjects.join("` or `"),
        files.join(" or ")
    )
}

fn hint_on_field(
    field: &str,
    read: &PropertyRead,
    metaobjects: &[String],
    types: &ThemeTypes,
) -> String {
    let in_system = types.objects.property_names("metaobject_system");
    if in_system.contains(&field) {
        return format!("Shopify has it under `system`: read it with `.system.{field}`.");
    }
    let mut names = Vec::new();
    for (metaobject, name) in types.definitions.metaobject_fields() {
        if metaobjects.iter().any(|one| one == metaobject) {
            names.push(name);
        }
    }
    read.leave_out_other_texts(&mut names);
    with_likely_name(closest_spelling(field, &names))
}

fn with_likely_name(similar: Option<String>) -> String {
    match similar {
        Some(name) => format!("Did you mean `{name}`? {IMPORT_AGAIN}"),
        None => IMPORT_AGAIN.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::check::own_check::Verdict;
    use crate::check::undefined_metafield::IMPORT_AGAIN;
    use crate::core::model::definitions::Definitions;
    use crate::core::model::definitions::definitions_of;
    use crate::core::model::theme::theme_with_definitions;

    const STORE: &str = r#"{
        "version": 1, "source": "example.myshopify.com", "reduced": false,
        "read": { "metafields": ["product"], "metaobjects": true },
        "metafields": { "product": { "custom": {
            "author": { "type": "metaobject_reference", "metaobjects": ["author"] },
            "authors": { "type": "list.metaobject_reference", "metaobjects": ["author"] },
            "either": { "type": "mixed_reference", "metaobjects": ["author", "publisher"] },
            "both": { "type": "list.mixed_reference", "metaobjects": ["author", "publisher"] },
            "standard": { "type": "mixed_reference", "metaobjects": ["author", "shopify--size"] },
            "anything": { "type": "mixed_reference" }
        } } },
        "metaobjects": {
            "author": {
                "biography": { "type": "multi_line_text_field" },
                "publisher": { "type": "metaobject_reference", "metaobjects": ["publisher"] },
                "friends": { "type": "list.metaobject_reference", "metaobjects": ["author"] }
            },
            "publisher": { "city": { "type": "single_line_text_field" } },
            "app--1--seal": { "stamp": { "type": "single_line_text_field" } }
        }
    }"#;
    const FILE: &str = "store.json (from example.myshopify.com)";

    fn store() -> Definitions {
        definitions_of(&[("store.json", STORE)])
    }

    /// Each verdict in one text: `fine`, a message with its hint, or why it isn't checked.
    fn verdicts(files: &[(&str, &str)], definitions: Definitions) -> Vec<String> {
        let theme = theme_with_definitions(files, definitions);
        let verdicts = run(&theme).into_iter().map(|looked| match looked.verdict {
            Verdict::Fine => "fine".to_string(),
            Verdict::Mistake { message, hint } => format!("{message} {}", hint.unwrap()),
            Verdict::Unchecked(reason) => reason.to_string(),
        });
        verdicts.collect()
    }

    fn verdicts_in(code: &str) -> Vec<String> {
        verdicts(&[("snippets/a.liquid", code)], store())
    }

    fn missing_field(field: &str, metaobject: &str, hint: &str) -> String {
        format!(
            "The field `{field}` of the metaobject {metaobject} isn't defined in {FILE}. \
             {hint}{IMPORT_AGAIN}"
        )
    }

    fn missing_type(name: &str, hint: &str) -> String {
        format!("The metaobject type `{name}` isn't defined in {FILE}. {hint}{IMPORT_AGAIN}")
    }

    /// `FIELD` stands for the field, which has to be right once and wrong once.
    #[test]
    fn a_field_is_checked_however_the_code_got_the_entry() {
        let schema = r#"{% schema %}{ "settings": [
            { "type": "metaobject", "id": "writer", "metaobject_type": "author" },
            { "type": "metaobject_list", "id": "writers", "metaobject_type": "author" }
        ] }{% endschema %}"#;
        for (code, fine_before) in [
            ("{{ metaobjects.author.jane.FIELD }}", 1),
            ("{{ metaobjects.author[handle].FIELD.value }}", 1),
            ("{{ metaobjects['author']['jane']['FIELD'].value }}", 1),
            ("{{ shop.metaobjects.author.jane.FIELD }}", 1),
            (
                "{% for a in metaobjects.author.values %}{{ a.FIELD.value }}{% endfor %}",
                1,
            ),
            (
                "{% paginate metaobjects.author.values by 9 %}\
                 {% for a in metaobjects.author.values %}{{ a.FIELD }}{% endfor %}{% endpaginate %}",
                2,
            ),
            (
                "{% assign a = metaobjects.author.values.first %}{{ a.FIELD }}",
                1,
            ),
            ("{{ product.metafields.custom.author.value.FIELD }}", 0),
            (
                "{% for a in product.metafields.custom.authors.value %}{{ a.FIELD }}{% endfor %}",
                0,
            ),
            (
                "{{ product.metafields.custom.authors.value.first.FIELD }}",
                0,
            ),
            ("{{ product.metafields.custom.authors.value[0].FIELD }}", 0),
            (
                "{% for a in product.metafields.custom.author.value.friends.value %}\
                 {{ a.FIELD }}{% endfor %}",
                1,
            ),
            ("{{ section.settings.writer.FIELD.value }}", 0),
            (
                "{% for a in section.settings.writers %}{{ a.FIELD }}{% endfor %}",
                0,
            ),
        ] {
            // The settings themselves name two types.
            let with_schema = format!("{code}{schema}");
            let found = |field: &str| {
                let code = with_schema.replace("FIELD", field);
                verdicts(&[("sections/a.liquid", &code)], store())
            };
            let fine = vec!["fine".to_string(); fine_before];
            let types = vec!["fine".to_string(); 2];
            let right = [&fine[..], &["fine".to_string()], &types].concat();
            assert_eq!(found("biography"), right, "{code}");
            let mistake = missing_field("biograpy", "`author`", "Did you mean `biography`? ");
            let wrong = [&fine[..], &[mistake], &types].concat();
            assert_eq!(found("biograpy"), wrong, "{code}");
        }
    }

    #[test]
    fn a_field_that_is_a_reference_leads_to_the_fields_of_its_target() {
        let from_author = "{{ metaobjects.author.jane.publisher.value";
        let right = verdicts_in(&format!("{from_author}.city.value }}}}"));
        assert_eq!(right, ["fine", "fine", "fine"]);
        let wrong = verdicts_in(&format!("{from_author}.biography.value }}}}"));
        let mistake = missing_field("biography", "`publisher`", "");
        assert_eq!(wrong, ["fine", "fine", &mistake]);
    }

    #[test]
    fn a_type_that_is_not_defined_is_reported_where_it_is_named() {
        let mistake = missing_type("autor", "Did you mean `author`? ");
        let after_it = "the metaobject's type isn't defined";
        for (code, after) in [
            ("{{ metaobjects.autor }}", vec![]),
            ("{{ metaobjects['autor'].values_count }}", vec![]),
            (
                "{% for a in metaobjects.autor.values %}{{ a.biograpy }}{% endfor %}",
                vec![after_it],
            ),
        ] {
            let expected = [&[mistake.as_str()], &after[..]].concat();
            assert_eq!(verdicts_in(code), expected, "{code}");
        }
        // An entry with this handle, whatever the store has.
        assert_eq!(verdicts_in("{{ metaobjects.author.zzz }}"), ["fine"]);
    }

    #[test]
    fn system_is_always_there() {
        for entry in [
            "metaobjects.author.jane",
            "metaobjects.shopify--size.big",
            "product.metafields.custom.anything.value",
        ] {
            let code = format!("{{{{ {entry}.system.handle }}}}");
            assert_eq!(verdicts_in(&code).last().unwrap(), "fine", "{code}");
        }
        assert_eq!(
            verdicts_in("{{ metaobjects.author.jane.handle }}"),
            [
                "fine",
                &format!(
                    "The field `handle` of the metaobject `author` isn't defined in {FILE}. \
                     Shopify has it under `system`: read it with `.system.handle`."
                )
            ]
        );
    }

    #[test]
    fn one_type_with_the_field_is_enough_for_a_mixed_reference() {
        for (code, expected) in [
            ("either.value.biography", "fine".to_string()),
            ("either.value.city", "fine".to_string()),
            (
                "either.value.name",
                missing_field("name", "`author` or `publisher`", ""),
            ),
            ("both.value.first.city", "fine".to_string()),
            (
                "both.value.first.name",
                missing_field("name", "`author` or `publisher`", ""),
            ),
            // The other type can have it.
            (
                "standard.value.name",
                "Shopify can leave out definitions of its own, and no file has this one"
                    .to_string(),
            ),
            (
                "anything.value.name",
                "nothing says which type of metaobject it is".to_string(),
            ),
        ] {
            let code = format!("{{{{ product.metafields.custom.{code} }}}}");
            assert_eq!(verdicts_in(&code), [expected], "{code}");
        }
    }

    #[test]
    fn what_cannot_be_decided_is_counted_with_a_reason() {
        let computed = "the property's name is only known when the page is built";
        let undocumented = "Shopify doesn't document whether the property exists";
        let hidden = "an app can hide its definitions, and no file covers them";
        let standard = "Shopify can leave out definitions of its own, and no file has this one";
        for (code, expected) in [
            (
                "{{ metaobjects[type][handle].name }}",
                vec![computed, computed],
            ),
            (
                "{% for a in metaobjects[type].values %}{{ a.name }}{% endfor %}",
                vec![computed, computed],
            ),
            (
                "{{ closest.metaobject[type].name }}",
                vec![computed, computed],
            ),
            // Shopify only documents the loop over its `values`.
            (
                "{% for a in metaobjects.author %}{{ a.biograpy }}{% endfor %}",
                vec!["fine", undocumented],
            ),
            ("{{ metaobjects.author.jane[key] }}", vec!["fine", computed]),
            (
                "{{ metaobjects.app--1--shoe.a.name }}",
                vec![hidden, hidden],
            ),
            (
                "{{ metaobjects['$app:shoe'].a.name }}",
                vec![hidden, hidden],
            ),
            (
                "{{ metaobjects.shopify--size.a.name }}",
                vec![standard, standard],
            ),
            (
                "{{ metaobjects.product_review.a.name }}",
                vec![standard, standard],
            ),
            ("{{ metaobjects.author.size }}", vec!["fine", undocumented]),
        ] {
            assert_eq!(verdicts_in(code), expected, "{code}");
        }
        // A file that has the type of an app has all of its fields.
        let code = "{{ metaobjects.app--1--seal.a.stam }}";
        let mistake = missing_field("stam", "`app--1--seal`", "Did you mean `stamp`? ");
        assert_eq!(verdicts_in(code), ["fine", &mistake]);

        let code = "{{ metaobjects.author.jane.biography }}{{ metaobjects.other.x }}";
        let files = [("snippets/a.liquid", code)];
        let not_covered = "no definitions file covers this type of metaobject";
        let without_files = verdicts(&files, Definitions::default());
        assert_eq!(without_files, [not_covered; 3]);
        let unread = STORE.replace("\"metaobjects\": true", "\"metaobjects\": false");
        let found = verdicts(&files, definitions_of(&[("store.json", &unread)]));
        assert_eq!(found, ["fine", "fine", not_covered]);

        let other = STORE.replace("multi_line_text_field", "json");
        let disagreeing = definitions_of(&[("a.json", STORE), ("b.json", &other)]);
        let found = verdicts(&files[..], disagreeing);
        assert_eq!(found[1], "definitions files give it two types");
    }

    #[test]
    fn a_type_and_a_field_can_be_a_key_in_brackets() {
        let with_keys = |keys: &str, read: &str| {
            let code = format!(
                "{{% assign keys = '{keys}' | split: ',' %}}{{% for key in keys %}}{read}{{% endfor %}}"
            );
            verdicts_in(&code)
        };
        let and_key = |message: String, key: &str| {
            let place = "store.json (from example.myshopify.com). ";
            let key = format!("{place}The key in the brackets can be `{key}`. ");
            message.replace(place, &key)
        };
        let mistake = and_key(missing_type("autor", "Did you mean `author`? "), "autor");
        assert_eq!(
            with_keys("publisher,autor", "{{ metaobjects[key] }}"),
            [mistake]
        );
        // The hint doesn't name the other text, which the code has on purpose.
        let mistake = and_key(missing_type("autor", ""), "autor");
        assert_eq!(
            with_keys("author,autor", "{{ metaobjects[key] }}"),
            [mistake]
        );

        let read = "{{ metaobjects.author.jane[key].value }}";
        assert_eq!(with_keys("biography,friends", read), ["fine"; 2]);
        let mistake = missing_field("biograpy", "`author`", "Did you mean `biography`? ");
        let mistake = and_key(mistake, "biograpy");
        assert_eq!(with_keys("friends,biograpy", read), ["fine", &mistake]);
        let mistake = and_key(missing_field("biograpy", "`author`", ""), "biograpy");
        assert_eq!(with_keys("biography,biograpy", read), ["fine", &mistake]);

        // Of two types, one with the field is enough.
        let read = "{{ metaobjects[key].jane.city }}";
        assert_eq!(with_keys("author,publisher", read), ["fine"; 2]);
    }

    #[test]
    fn a_name_missing_from_a_reduced_file_may_only_need_a_refresh() {
        let reduced = STORE.replace("\"reduced\": false", "\"reduced\": true");
        let found = verdicts(
            &[(
                "snippets/a.liquid",
                "{{ metaobjects.author.jane.zzz }}{{ metaobjects.zzz }}",
            )],
            definitions_of(&[("used.json", &reduced)]),
        );
        let file = "used.json (from example.myshopify.com; it holds only the names that some \
                    code used when it was made)";
        let field = format!(
            "The field `zzz` of the metaobject `author` isn't defined in {file}. {IMPORT_AGAIN}"
        );
        let its_type = format!("The metaobject type `zzz` isn't defined in {file}. {IMPORT_AGAIN}");
        assert_eq!(found, ["fine", &field, &its_type]);
    }

    #[test]
    fn the_type_of_a_setting() {
        let mistake = missing_type("autor", "Did you mean `author`? ");
        let settings = r#""settings": [
            { "type": "metaobject", "id": "a", "metaobject_type": "author" },
            { "type": "metaobject", "id": "b", "metaobject_type": "autor" },
            { "type": "metaobject_list", "id": "c", "metaobject_type": "autor" },
            { "type": "metaobject", "id": "d", "metaobject_type": "shopify--size" },
            { "type": "text", "id": "e", "metaobject_type": "autor" }
        ]"#;
        let in_schema = format!("{{% schema %}}{{ {settings} }}{{% endschema %}}");
        let in_a_block = format!(
            "{{% schema %}}{{ \"blocks\": [{{ \"type\": \"x\", \"name\": \"X\", {settings} }}] \
             }}{{% endschema %}}"
        );
        let of_the_theme = format!("[{{ \"name\": \"X\", {settings} }}]");
        for (path, text) in [
            ("sections/a.liquid", &in_schema),
            ("sections/a.liquid", &in_a_block),
            ("blocks/a.liquid", &in_schema),
            ("config/settings_schema.json", &of_the_theme),
        ] {
            let theme = theme_with_definitions(&[(path, text)], store());
            let mut marked = Vec::new();
            let mut found = Vec::new();
            for looked in run(&theme) {
                let code = looked.place.code;
                marked.push(code.first_line()[code.marked()].to_string());
                found.push(match looked.verdict {
                    Verdict::Mistake { message, hint } => format!("{message} {}", hint.unwrap()),
                    Verdict::Fine => "fine".to_string(),
                    Verdict::Unchecked(_) => "unchecked".to_string(),
                });
            }
            assert_eq!(found, ["fine", &mistake, &mistake, "unchecked"], "{path}");
            assert_eq!(marked, ["author", "autor", "autor", "shopify--size"]);
        }

        // What's read from such a setting isn't reported again.
        let code = format!("{{{{ section.settings.b.zzz }}}}{in_schema}");
        let found = verdicts(&[("sections/a.liquid", &code)], store());
        assert_eq!(found[0], "the metaobject's type isn't defined");
    }

    /// What the section `a` reads from `metaobject`, with these other files.
    fn verdict_in_section(schema: &str, files: &[(&str, &str)]) -> String {
        let section = format!("{{{{ metaobject.city }}}}{{% schema %}}{schema}{{% endschema %}}");
        let files = [&[("sections/a.liquid", section.as_str())], files].concat();
        verdicts(&files, store()).remove(0)
    }

    #[test]
    fn a_metaobject_template_has_the_type_in_its_name() {
        let mistake = missing_field("city", "`author`", "");
        for path in [
            "templates/metaobject/author.liquid",
            "templates/metaobject/author.wide.liquid",
        ] {
            let found = verdicts(&[(path, "{{ metaobject.city.value }}")], store());
            assert_eq!(found, [mistake.as_str(), "fine"], "{path}");
        }
        let in_json = r#"{ "sections": { "x": { "type": "x", "settings": {
            "one": "{{ metaobject.city.value }}",
            "two": "{{ closest.metaobject.author.city.value }}",
            "three": "{{ closest.metaobject['autor'].city.value }}"
        } } }, "order": ["x"] }"#;
        let found = verdicts(
            &[("templates/metaobject/author.wide.json", in_json)],
            store(),
        );
        let expected = [
            mistake.as_str(),
            "fine",
            &mistake,
            &missing_type("autor", "Did you mean `author`? "),
            "the metaobject's type isn't defined",
            "fine",
        ];
        assert_eq!(found, expected);

        // Nothing else would tell that the template has no use any more.
        let found = verdicts(
            &[("templates/metaobject/autor.json", r#"{ "sections": {} }"#)],
            store(),
        );
        assert_eq!(found, [missing_type("autor", "Did you mean `author`? ")]);
        let elsewhere = "which type the page's metaobject has is only known in its template and \
                         sections";
        for path in ["snippets/a.liquid", "templates/page.liquid"] {
            let found = verdicts(&[(path, "{{ metaobject.city }}")], store());
            assert_eq!(found, [elsewhere], "{path}");
        }
    }

    #[test]
    fn a_section_has_the_type_of_the_only_templates_it_is_on() {
        let uses_a = r#"/* Written by Shopify */ { "sections": { "m": { "type": "a" } } }"#;
        let author = ("templates/metaobject/author.json", uses_a);
        let publisher = ("templates/metaobject/publisher.liquid", "{% section 'a' %}");
        // Its `m` is the one of the template it belongs to.
        let one_market = (
            "templates/metaobject/author.context.ca.json",
            r#"{ "parent": "author.json", "sections": { "m": { "settings": {} } } }"#,
        );
        let mistake = missing_field("city", "`author`", "");
        for files in [
            &[author][..],
            &[
                author,
                one_market,
                ("templates/metaobject/author.wide.json", uses_a),
            ],
            &[("templates/metaobject/author.liquid", "{% section 'a' %}")],
        ] {
            assert_eq!(verdict_in_section("{}", files), mistake, "{files:?}");
        }
        assert_eq!(verdict_in_section("{}", &[publisher]), "fine");

        let elsewhere = "the section isn't only on templates of one type of metaobject";
        let presets = r#"{ "presets": [{ "name": "A" }] }"#;
        let unread = "code that can't be read may use the section";
        for (schema, files, reason) in [
            ("{}", vec![author, publisher], elsewhere),
            (
                "{}",
                vec![author, ("templates/page.json", uses_a)],
                elsewhere,
            ),
            (
                "{}",
                vec![author, ("sections/footer-group.json", uses_a)],
                elsewhere,
            ),
            (
                "{}",
                vec![author, ("layout/theme.liquid", "{% section 'a' %}")],
                elsewhere,
            ),
            // A Liquid template is the only one for a metaobject here.
            (
                "{}",
                vec![
                    ("templates/metaobject/author.liquid", "{% section 'a' %}"),
                    ("templates/page.json", uses_a),
                ],
                elsewhere,
            ),
            ("{}", vec![("templates/page.json", uses_a)], elsewhere),
            (
                "{}",
                vec![("templates/metaobject/author.json", r#"{ "sections": {} }"#)],
                "no template uses the section",
            ),
            (
                presets,
                vec![author],
                "the section has presets, so it can be added to a template of another type",
            ),
            (
                "{}",
                vec![author, ("templates/page.json", r#"{ "sections": "#)],
                unread,
            ),
            // Shopify's parser gives up on this template, so its tags aren't known.
            (
                "{}",
                vec![author, (publisher.0, "{% section 'a' %}{% endif %}")],
                unread,
            ),
            // And here on one tag.
            (
                "{}",
                vec![author, (publisher.0, "{% section 'a', %}")],
                unread,
            ),
            ("{ \"settings\"", vec![author], "the schema can't be read"),
        ] {
            assert_eq!(verdict_in_section(schema, &files), reason, "{files:?}");
        }
        assert_eq!(
            verdict_in_section(r#"{ "presets": [] }"#, &[author]),
            mistake
        );
    }

    #[test]
    fn broken_json_is_counted_when_it_mentions_a_metaobject() {
        let broken = r#"{ "sections": { "a": "{{ closest.metaobject.author.x }}" "#;
        for (text, expected) in [
            (broken, &["the JSON can't be read"][..]),
            (r#"{ "sections": "{{ product.metafields.a.b }}" "#, &[]),
        ] {
            let found = verdicts(&[("templates/page.json", text)], store());
            assert_eq!(found, expected, "{text}");
        }
    }

    /// Someone changes the definitions in the store, imports them and runs gate again.
    #[test]
    fn a_changed_definition_reports_every_place_that_reads_it() {
        let section = r#"{{ metaobject.biography }}{{ section.settings.a.biography.value }}
            {{ section.settings.a.publisher.value.city }}
            {% schema %}{ "settings": [
                { "type": "metaobject", "id": "a", "metaobject_type": "author" }
            ] }{% endschema %}"#;
        let template = r#"{ "sections": { "m": { "type": "main", "settings": {
            "text": "{{ metaobject.biography.value }}" } } } }"#;
        let snippet = "{% for a in metaobjects.author.values %}{{ a.biography }}{% endfor %}\
                       {{ product.metafields.custom.author.value.biography }}";
        let files = [
            ("sections/main.liquid", section),
            ("templates/metaobject/author.json", template),
            ("snippets/a.liquid", snippet),
        ];
        let places = |old: &str, new: &str| {
            assert!(STORE.contains(old), "{old}");
            let changed = STORE.replace(old, new);
            let definitions = definitions_of(&[("store.json", &changed)]);
            let theme = theme_with_definitions(&files, definitions);
            let mut places = Vec::new();
            for looked in run(&theme) {
                if let Verdict::Mistake { .. } = looked.verdict {
                    let line = looked.place.start.line;
                    places.push(format!("{}:{line}", looked.place.path));
                }
            }
            places.sort();
            places
        };
        assert!(places("author", "author").is_empty());
        let without_field = [
            "sections/main.liquid:1",
            "sections/main.liquid:1",
            "snippets/a.liquid:1",
            "snippets/a.liquid:1",
            "templates/metaobject/author.json:2",
        ];
        assert_eq!(places("\"biography\"", "\"life\""), without_field);
        // The definition of the metafield follows the new name by itself.
        let without_type = [
            "sections/main.liquid:4",
            "snippets/a.liquid:1",
            "templates/metaobject/author.json:1",
        ];
        assert_eq!(places("\"author\"", "\"writer\""), without_type);
        // The field now points to entries of another type.
        assert_eq!(
            places("[\"publisher\"]", "[\"author\"]"),
            ["sections/main.liquid:2"]
        );
    }
}

//! Runs `gate check` on small themes to see how our own checks are set up,
//! silenced and counted, and that it's the same as for Shopify's rules.

mod common;

use common::gate_check;
use common::small_themes::{folder, theme};
use serde_json::Value;

/// Two mistakes in one line: one for our check and one for a rule of Shopify's.
const BOTH: &str = "{{ settings.missing | no_such_filter }}";

/// The places where a check found something, in the order of the output.
fn places(output: &str, check: &str) -> Vec<String> {
    output
        .lines()
        .filter(|line| line.contains(&format!("[{check}]: ")))
        .map(|line| line.splitn(3, ':').take(2).collect::<Vec<_>>().join(":"))
        .collect()
}

#[test]
fn a_mistake_is_shown_with_its_hint() {
    let files = [
        (
            "config/settings_schema.json",
            r#"[{ "settings": [{ "type": "text", "id": "title_size" }] }]"#,
        ),
        ("snippets/a.liquid", "<p>{{ settings.title }}</p>\n"),
        (
            "templates/page.liquid",
            "{% render 'a' %}{{ settings[name] }}",
        ),
    ];
    let run = gate_check("own-output", &theme("own-output", &files), &[]);

    let finding = "\
snippets/a.liquid:1:16: error[UndefinedSetting]: The theme setting `title` isn't defined in config/settings_schema.json.
  |
1 | <p>{{ settings.title }}</p>
  |                ^^^^^
  |
  = help: Did you mean `title_size`?
";
    assert!(run.stdout.contains(finding), "{}", run.stdout);
    let summary = "\nUndefinedSetting, settings reads: 1 checked, 1 not checked (50% checked)\n";
    assert!(run.stdout.ends_with(summary), "{}", run.stdout);
    assert_eq!(run.code, Some(1));
}

#[test]
fn the_config_turns_it_off_and_sets_its_severity() {
    for (config, severity, code) in [
        ("enabled: true", "error[", 1),
        ("severity: warning", "warning[", 0),
        ("severity: style", "info[", 0),
        ("severity: 1", "warning[", 0),
        // Shopify's rules are turned off by an empty value too.
        ("enabled:", "", 0),
        ("enabled: false", "", 0),
    ] {
        let config = format!("UndefinedSetting:\n  {config}\n");
        let files = [
            (".theme-check.yml", config.as_str()),
            ("templates/page.liquid", "{{ settings.missing }}"),
        ];
        let run = gate_check("own-config", &theme("own-config", &files), &[]);

        assert_eq!(run.code, Some(code), "{config}{}", run.stderr);
        if severity.is_empty() {
            assert!(!run.stdout.contains("UndefinedSetting"), "{}", run.stdout);
        } else {
            let finding = format!("{severity}UndefinedSetting]");
            assert!(run.stdout.contains(&finding), "{config}{}", run.stdout);
        }
    }
}

#[test]
fn only_the_block_in_the_themes_own_config_counts() {
    let files = [
        (".theme-check.yml", "extends: ./base.yml\n"),
        ("base.yml", "UndefinedSetting:\n  enabled: false\n"),
        ("templates/page.liquid", "{{ settings.missing }}"),
    ];
    let run = gate_check("own-extends", &theme("own-extends", &files), &[]);
    assert_eq!(places(&run.stdout, "UndefinedSetting").len(), 1);
}

#[test]
fn root_applies_to_our_checks() {
    let files = [
        (".theme-check.yml", "root: ./dist\n"),
        ("dist/config/settings_schema.json", "[]"),
        ("dist/layout/theme.liquid", "{{ settings.missing }}"),
        ("dist/templates/index.json", "{}"),
        // The theme around it has a mistake too, which isn't looked at.
        ("templates/page.liquid", "{{ settings.missing }}"),
    ];
    let run = gate_check("own-root", &theme("own-root", &files), &[]);
    assert_eq!(
        places(&run.stdout, "UndefinedSetting"),
        ["layout/theme.liquid:1"]
    );
}

/// Comments of every form, each followed by lines with both mistakes.
#[test]
fn comments_silence_the_same_places_as_for_shopifys_rules() {
    let names = "UndefinedSetting, UnknownFilter";
    let mut silenced = 0;
    let codes = [
        "{% # theme-check-disable NAMES %}\nBOTH\n{% # theme-check-enable NAMES %}\nBOTH",
        "{% comment %}theme-check-disable NAMES{% endcomment %}\nBOTH",
        "{%- # theme-check-disable -%}\nBOTH\n{%- # theme-check-enable -%}\nBOTH",
        "{% # theme-check-disable NAMES %}\nBOTH\n{% # theme-check-enable %}\nBOTH",
        "{% # theme-check-disable %}\nBOTH\n{% # theme-check-enable NAMES %}\nBOTH",
        "{% # theme-check-disable-next-line NAMES %}\nBOTH\nBOTH",
        "{% # theme-check-disable-next-line %}\nBOTH\nBOTH",
        "{% # theme-check-disable-next-line NAMES %}\n<a href=\"BOTH\"\n class=\"BOTH\">\nBOTH</a>",
        "{% # theme-check-disable-next-line NAMES %}\n{% if BARE %}\nBOTH\n{% endif %}\nBOTH",
        "<p>{% # theme-check-disable-next-line NAMES %}</p>\nBOTH\nBOTH",
        "{% if a %}\nBOTH\n{% # theme-check-disable NAMES %}\nBOTH\n{% endif %}\nBOTH",
        "{% liquid\n # theme-check-disable-next-line NAMES\n echo BARE\n echo BARE\n%}",
        "{% liquid\n # theme-check-disable NAMES\n echo BARE\n%}\nBOTH",
        "BOTH\n{% # theme-check-disable SomethingElse %}\nBOTH",
        "{% # theme-check-disable UndefinedSetting , UnknownFilter , Other %}\nBOTH",
        "{% # Theme-Check-Disable NAMES %}\nBOTH",
        "{% # theme-check-disable NAMES\n # because %}\nBOTH",
        "é🙂{% # theme-check-disable NAMES %}é🙂BOTH{% # theme-check-enable NAMES %}é🙂\nBOTH",
    ];
    for code in codes {
        let code = code
            .replace("NAMES", names)
            .replace("BOTH", BOTH)
            .replace("BARE", "settings.missing | no_such_filter");
        let files = [("templates/page.liquid", code.as_str())];
        let run = gate_check("own-comments", &theme("own-comments", &files), &[]);

        let ours = places(&run.stdout, "UndefinedSetting");
        assert_eq!(ours, places(&run.stdout, "UnknownFilter"), "{code}");
        silenced += code.matches("settings.missing").count() - ours.len();
    }
    // Otherwise the comparison would also pass if no comment did anything.
    assert!(silenced > 0);
}

#[test]
fn ignore_leaves_out_the_same_files_as_for_shopifys_rules() {
    let files = [
        ("templates/page.liquid", BOTH),
        ("templates/customers/login.liquid", BOTH),
        ("sections/a b.liquid", BOTH),
        ("snippets/é.liquid", BOTH),
        ("snippets/price.liquid", BOTH),
    ];
    // Each pattern with how many files it leaves over.
    for (pattern, left) in [
        ("templates/*", 3),
        ("/templates/*", 3),
        ("/templates/page.liquid", 4),
        ("page.liquid", 4),
        ("templates/**/*.liquid", 3),
        ("customers/*", 4),
        ("/customers/*", 5),
        ("sections/a b.liquid", 4),
        ("/sections/a b.liquid", 4),
        ("snippets/{é,price}.liquid", 3),
        ("!templates/*", 5),
        ("", 5),
    ] {
        let for_all = format!("ignore:\n  - '{pattern}'\n");
        let for_one = format!(
            "UndefinedSetting:\n  ignore:\n    - '{pattern}'\n\
             UnknownFilter:\n  ignore:\n    - '{pattern}'\n"
        );
        for config in [for_all, for_one] {
            let files = [&[(".theme-check.yml", config.as_str())], &files[..]].concat();
            let run = gate_check("own-ignore", &theme("own-ignore", &files), &[]);

            let ours = places(&run.stdout, "UndefinedSetting");
            assert_eq!(ours, places(&run.stdout, "UnknownFilter"), "{config}");
            assert_eq!(ours.len(), left, "{config}");
        }
    }
}

#[test]
fn a_wrong_value_in_the_config_ends_with_2() {
    for (config, reason) in [
        ("enabled: no", "`true` or `false`"),
        ("ignore: snippets/a.liquid", "a list of files"),
        ("severity: fatal", "Unsupported severity"),
    ] {
        let config = format!("UndefinedSetting:\n  {config}\n");
        let files = [(".theme-check.yml", config.as_str())];
        let run = gate_check("own-wrong", &theme("own-wrong", &files), &[]);

        assert!(run.stderr.contains(reason), "{}", run.stderr);
        assert_eq!(run.code, Some(2));
    }
}

/// Otherwise its caller would seem to pass nothing, and the read would be reported.
#[test]
fn an_ignored_file_still_counts_as_a_caller() {
    let files = [
        (".theme-check.yml", "ignore:\n  - templates/*\n"),
        ("templates/page.liquid", "{% render 'a', settings: shop %}"),
        ("snippets/a.liquid", "{{ settings.missing }}"),
    ];
    let run = gate_check("own-caller", &theme("own-caller", &files), &[]);
    assert_eq!(places(&run.stdout, "UndefinedSetting"), [""; 0]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}

#[test]
fn a_schema_that_cannot_be_read_ends_with_2() {
    const THEME: &str = "config/settings_schema.json";
    const SECTION: &str = "sections/a.liquid";
    let page = "{{ settings.a }}{{ settings.b }}{{ settings.c }}";
    // The page's three reads depend on the first file only.
    let nothing_checked = (0, "0 checked, 3 not checked");
    let page_checked = (3, "3 checked, 1 not checked");
    for (path, text, reason, (count, summary)) in [
        (THEME, "[{]", "line 1: ", nothing_checked),
        (THEME, "", "it's empty", nothing_checked),
        (THEME, "\u{feff}[]", "byte order mark", nothing_checked),
        (
            THEME,
            "[\n<<<<<<< HEAD\n]",
            "line 2: a merge conflict",
            nothing_checked,
        ),
        (
            SECTION,
            "{{ section.settings.a }}{% schema %}{ \"settings\": [ }{% endschema %}",
            "line 1: ",
            page_checked,
        ),
        (
            SECTION,
            "{{ section.settings.a }}{% schema %} {% endschema %}",
            "it's empty",
            page_checked,
        ),
    ] {
        let files = [(path, text), ("templates/page.liquid", page)];
        let run = gate_check("own-broken", &theme("own-broken", &files), &[]);

        assert_eq!(run.stderr.matches("Not finished: ").count(), 1, "{text}");
        assert!(run.stderr.contains(path), "{}", run.stderr);
        assert!(run.stderr.contains(reason), "{}", run.stderr);
        assert!(run.stdout.contains("This run isn't finished"), "{text}");
        assert_eq!(places(&run.stdout, "UndefinedSetting").len(), count);
        assert!(run.stdout.contains(summary), "{}", run.stdout);
        assert_eq!(run.code, Some(2), "{text}");
    }
}

/// Shopify's rule reports the syntax error, unless the config turns it off.
#[test]
fn a_syntax_error_that_no_finding_mentions_is_not_forgotten() {
    const RULE: &str = "LiquidHTMLSyntaxError";
    let read = "{% if section.settings.a %}{{ section.settings.b }}";
    let broken_schema = format!("{read}{{% schema %}}{{ \"settings\": [ }}{{% endschema %}}");
    let bad_html = format!("<p>{read}{{% endif %}}</div>{{% schema %}}{{}}{{% endschema %}}");
    for (setting, is_reported, code) in [
        ("enabled: true", true, 1),
        ("severity: warning", true, 0),
        ("enabled: false", false, 0),
        ("ignore: [sections/*]", false, 0),
    ] {
        let config = format!("{RULE}:\n  {setting}\nLiquidSyntaxError:\n  enabled: false\n");
        for (section, schema_is_broken) in [
            (&broken_schema, true),
            (&bad_html, false),
            (&read.to_string(), false),
        ] {
            let files = [
                (".theme-check.yml", config.as_str()),
                ("sections/s.liquid", section),
            ];
            let run = gate_check("own-syntax", &theme("own-syntax", &files), &[]);

            let is_unfinished = schema_is_broken && !is_reported;
            let expected = if is_unfinished { 2 } else { code };
            let context = format!("{config}{section}\n{}{}", run.stdout, run.stderr);
            assert_eq!(run.code, Some(expected), "{context}");
            assert_eq!(
                run.stdout.contains(&format!("[{RULE}]")),
                is_reported,
                "{context}"
            );
            let named = run.stdout.contains("unchecked: sections/s.liquid:1: ");
            assert_eq!(named, !is_reported, "{context}");
        }
    }
}

#[test]
fn a_missing_settings_schema_ends_with_2() {
    let files = [
        ("config/settings_data.json", "{}"),
        ("layout/theme.liquid", "{{ settings.a }}"),
        ("templates/index.json", "{}"),
    ];
    let run = gate_check("own-missing", &folder("own-missing", &files), &[]);
    assert!(run.stderr.contains("the file is missing"), "{}", run.stderr);
    assert!(run.stdout.contains("0 checked, 1 not checked"));
    assert_eq!(run.code, Some(2));
}

#[test]
fn a_broken_schema_where_shopify_uses_none_does_not_matter() {
    let schema = "{{ settings.a }}{% schema %}{{% endschema %}";
    let files = [("snippets/a.liquid", schema)];
    let run = gate_check("own-unused", &theme("own-unused", &files), &[]);
    assert!(!run.stderr.contains("Not finished"), "{}", run.stderr);
    assert!(run.stdout.contains("1 checked, 0 not checked"));
    assert_eq!(run.code, Some(1), "{}", run.stdout);
}

#[test]
fn a_broken_schema_in_an_ignored_file_does_not_matter() {
    let files = [
        (".theme-check.yml", "ignore:\n  - sections/a.liquid\n"),
        ("sections/a.liquid", "{% schema %}{{% endschema %}"),
    ];
    let run = gate_check(
        "own-broken-ignored",
        &theme("own-broken-ignored", &files),
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}

#[test]
fn a_tag_that_shopify_reports_nothing_about_is_named_beside_the_count() {
    let naming = "\nShopify's parser can't read this, which can leave settings reads unchecked: ";
    for (page, named) in [
        (
            "{% future settings %}\n{% future settings %}",
            "templates/page.liquid:1: {% future settings %} (and 1 more)\n",
        ),
        (
            "\n{%render'a',settings:product%}",
            "templates/page.liquid:2: {%render'a',settings:product%}\n",
        ),
        (
            "{% tablerow settings in a, %}{% endtablerow %}{% include 'a' %}",
            "templates/page.liquid:1: {% tablerow settings in a, %}\n",
        ),
        (
            "---\n{% render 'a', settings: product %}\n---",
            "templates/page.liquid:1: ---\n",
        ),
    ] {
        let files = [
            ("snippets/a.liquid", "{{ settings.missing }}"),
            ("templates/page.liquid", page),
        ];
        let run = gate_check("own-unnoticed", &theme("own-unnoticed", &files), &[]);
        assert!(!run.stdout.contains("[UndefinedSetting]"), "{page}");
        assert!(
            run.stdout.ends_with(&format!("{naming}{named}")),
            "{}",
            run.stdout
        );
    }

    // Shopify's rules report this one, and an inline snippet isn't broken.
    for page in [
        "{% render 'a', settings: product | default: 1 %}",
        "{% snippet n %}{% endsnippet %}{% render n, settings: product %}",
    ] {
        let files = [
            ("snippets/a.liquid", "{{ settings.missing }}"),
            ("templates/page.liquid", page),
        ];
        let run = gate_check("own-noticed", &theme("own-noticed", &files), &[]);
        assert!(run.stdout.contains("0 checked"), "{}", run.stdout);
        assert!(!run.stdout.contains(naming), "{}", run.stdout);
    }
}

/// `UndefinedSetting` and Shopify's rules say the rest.
#[test]
fn a_property_that_does_not_exist_is_reported_once() {
    let page = "\
{{ product.titel }}{{ product.title.width }}
{{ prodct.title }}{{ settings.missing }}
{{ product.title | no_such_filter }}
{% # theme-check-disable UnknownProperty, UnknownObjectProperty %}
{{ product.titel }}{{ product.title.width }}
";
    let config = "UnknownProperty:\n  enabled: true\nUnknownObjectProperty:\n  enabled: true\n";
    let files = [
        (".theme-check.yml", config),
        ("templates/page.liquid", page),
    ];
    let folder = theme("own-property", &files);
    let run = gate_check("own-property", &folder, &[]);
    let finding = "\
templates/page.liquid:1:12: warning[UnknownObjectProperty]: The property `titel` doesn't exist on the object `product`.
  |
1 | {{ product.titel }}{{ product.title.width }}
  |            ^^^^^
  |
  = help: Did you mean `title`?
";
    assert!(run.stdout.contains(finding), "{}", run.stdout);
    assert_eq!(places(&run.stdout, "UnknownObjectProperty").len(), 1);
    assert_eq!(places(&run.stdout, "UnknownProperty").len(), 1);
    assert_eq!(places(&run.stdout, "UndefinedObject").len(), 1);
    assert_eq!(places(&run.stdout, "UndefinedSetting").len(), 1);
    assert_eq!(places(&run.stdout, "UnknownFilter").len(), 1);
}

#[test]
fn how_much_was_checked_is_shown_only_when_the_check_is_on() {
    let page = "{{ product.title.size }}{{ product.title.width }}{{ card.title }}";
    for (setting, is_on) in [("enabled: true", true), ("enabled: false", false)] {
        let config = format!("UnknownProperty:\n  {setting}\n");
        let files = [
            (".theme-check.yml", config.as_str()),
            ("templates/page.liquid", page),
            ("snippets/a.liquid", "{{ card.title }}"),
        ];
        let folder = theme("own-share", &files);

        let text = gate_check("own-share", &folder, &[]).stdout;
        let share = "\nUnknownProperty, property reads: 2 checked, 2 not checked (50% checked)\n";
        assert_eq!(text.contains(share), is_on, "{text}");
        assert_eq!(text.contains("UnknownProperty"), is_on, "{text}");

        let json = gate_check("own-share", &folder, &["--format", "json"]).stdout;
        let json: Value = serde_json::from_str(&json).unwrap();
        let coverage = &json["unchecked"]["UnknownProperty"];
        let expected = is_on.then_some(2);
        assert_eq!(coverage["checked"].as_u64(), expected, "{json}");
        assert_eq!(coverage["count"].as_u64(), expected, "{json}");
    }
}

const METAFIELD_CHECKS: &str = "UndefinedMetafield:\n  enabled: true\nUnknownProperty:\n  \
                                enabled: true\nUnknownObjectProperty:\n  enabled: true\n";
/// What `shopify theme metafields pull` writes, with one text and one kind without any.
const SHOPIFYS_METAFIELDS: &str = r#"{ "collection": [], "product": [{
    "key": "lead_time", "namespace": "custom", "name": "Lead time", "description": null,
    "type": { "name": "single_line_text_field", "category": "TEXT" }
}] }"#;

#[test]
fn a_metafield_without_a_definition_is_reported_once() {
    let page = "\
{{ product.metafields.custom.lead_tme.value.width }}
{{ product.metafields.custom.lead_time.value.width }}
{{ collection.metafields.custom.x }}
";
    let files = [
        (".theme-check.yml", METAFIELD_CHECKS),
        (".shopify/metafields.json", SHOPIFYS_METAFIELDS),
        ("templates/page.liquid", page),
    ];
    let run = gate_check("own-metafield", &theme("own-metafield", &files), &[]);
    let finding = "\
templates/page.liquid:1:30: warning[UndefinedMetafield]: The metafield `product.metafields.custom.lead_tme` isn't defined in .shopify/metafields.json.
  |
1 | {{ product.metafields.custom.lead_tme.value.width }}
  |                              ^^^^^^^^
  |
  = help: Did you mean `lead_time`? If the store has it, run `shopify theme metafields pull` again.
";
    assert!(run.stdout.contains(finding), "{}", run.stdout);
    assert_eq!(places(&run.stdout, "UndefinedMetafield").len(), 1);
    let widths = places(&run.stdout, "UnknownProperty");
    assert_eq!(widths, ["templates/page.liquid:2"]);
    // An empty list can also mean that Shopify's CLI couldn't read them.
    let summary = "\nUndefinedMetafield, metafield reads: 2 checked, 1 not checked (66% checked)\n";
    assert!(run.stdout.contains(summary), "{}", run.stdout);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}

/// The key is put together from known texts, and one of them has no definition.
#[test]
fn a_key_in_brackets_is_reported_once_and_names_the_text() {
    let code = "\
{% assign sizes = 'regular,slim' | split: ',' %}
{% for size in sizes %}
  {% assign key = 'fit_' | append: size %}
  {{ product.metafields.custom[key].value }}
{% endfor %}";
    let definitions = CHOICES.replace("\"fit\"", "\"fit_slim\"");
    let config = "Definitions:\n  files: [defs.json]\nUndefinedMetafield:\n  enabled: true\n";
    let files = [
        (".theme-check.yml", config),
        ("defs.json", definitions.as_str()),
        ("sections/fit.liquid", code),
    ];
    let run = gate_check("own-key", &theme("own-key", &files), &[]);

    let finding = "\
sections/fit.liquid:4:32: warning[UndefinedMetafield]: The metafield `product.metafields.custom.fit_regular` isn't defined in defs.json. The key in the brackets can be `fit_regular`.
  |
4 |   {{ product.metafields.custom[key].value }}
  |                                ^^^
";
    assert!(run.stdout.contains(finding), "{}", run.stdout);
    let expected = ["sections/fit.liquid:4"];
    assert_eq!(places(&run.stdout, "UndefinedMetafield"), expected);
    let summary = "\nUndefinedMetafield, metafield reads: 1 checked, 0 not checked";
    assert!(run.stdout.contains(summary), "{}", run.stdout);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}

#[test]
fn definitions_that_cannot_be_used_end_with_2_only_when_a_check_needs_them() {
    let other_type = |file_type: &str| {
        format!(
            r#"{{ "version": 1, "source": null, "reduced": false,
                "read": {{ "metafields": ["product"], "metaobjects": false }},
                "metafields": {{ "product": {{ "custom": {{ "x": {{ "type": "{file_type}" }} }} }} }},
                "metaobjects": {{}} }}"#
        )
    };
    let (number, text) = (other_type("number_integer"), other_type("date"));
    let named = "Definitions:\n  files: [a.json, defs/b.json]\n";
    for (config, files, problem) in [
        ("", vec![], None),
        (
            "",
            vec![(".shopify/metafields.json", r#"{ "product": [] }"#)],
            None,
        ),
        (
            "",
            vec![(".shopify/metafields.json", r#"{ "product": ["#)],
            Some(".shopify/metafields.json can't be used"),
        ),
        (
            named,
            vec![("a.json", number.as_str())],
            Some(
                "defs/b.json can't be used, so what depends on them wasn't checked: the file is missing",
            ),
        ),
        (
            named,
            vec![("a.json", &number), ("defs/b.json", &text)],
            Some(
                "`product.metafields.custom.x` is `number_integer` in a.json but `date` in defs/b.json",
            ),
        ),
        // Shopify's own file doesn't count when others are named.
        (
            named,
            vec![
                (".shopify/metafields.json", "{"),
                ("a.json", &number),
                ("defs/b.json", &number),
            ],
            None,
        ),
    ] {
        for (checks, is_on) in [("", false), (METAFIELD_CHECKS, true)] {
            let config = format!("{config}{checks}");
            let page = "{{ product.metafields.custom.x }}";
            let files = [
                &[
                    (".theme-check.yml", config.as_str()),
                    ("templates/page.liquid", page),
                ],
                &files[..],
            ]
            .concat();
            let run = gate_check("own-definitions", &theme("own-definitions", &files), &[]);

            let expected = problem.filter(|_| is_on);
            let problems = run.stderr.matches("Not finished: ").count();
            assert_eq!(problems, usize::from(expected.is_some()), "{}", run.stderr);
            assert!(
                run.stderr.contains(expected.unwrap_or_default()),
                "{}",
                run.stderr
            );
            let code = if expected.is_some() { 2 } else { 0 };
            assert_eq!(run.code, Some(code), "{config}{}", run.stderr);
        }
    }
}

#[test]
fn a_wrong_definitions_block_ends_with_2() {
    for (config, name) in [
        ("Definitions:\n  files: a.json\n", "`files` of Definitions"),
        ("Definitions:\n  files: [1]\n", "`files` of Definitions"),
        ("Definitions:\n  file: [a.json]\n", "`files` of Definitions"),
        (
            "UndefinedMetafield:\n  ignoreNamespaces: reviews\n",
            "`ignoreNamespaces` of UndefinedMetafield",
        ),
    ] {
        let files = [(".theme-check.yml", config)];
        let run = gate_check("own-block", &theme("own-block", &files), &[]);
        assert!(run.stderr.contains(name), "{config}{}", run.stderr);
        assert_eq!(run.code, Some(2));
    }
}

/// The definitions are beside the config, and the theme itself is in another folder.
#[test]
fn a_metafield_in_a_json_template_below_root() {
    let template = r#"{ "sections": { "main": { "type": "main", "settings": {
        "size": "{{ product.metafields.custom.lead_tme.value }}" } } }, "order": ["main"] }"#;
    let definitions = r#"{
        "version": 1, "source": null, "reduced": false,
        "read": { "metafields": ["product"], "metaobjects": false },
        "metafields": { "product": { "custom": { "lead_time": { "type": "number_integer" } } } },
        "metaobjects": {}
    }"#;
    let config = "root: ./dist\nDefinitions:\n  files: [defs.json]\n\
                  UndefinedMetafield:\n  enabled: true\n";
    let files = [
        (".theme-check.yml", config),
        ("defs.json", definitions),
        ("dist/config/settings_schema.json", "[]"),
        ("dist/layout/theme.liquid", "{{ content_for_layout }}"),
        ("dist/templates/product.json", template),
    ];
    let run = gate_check("own-json", &folder("own-json", &files), &[]);
    assert_eq!(
        places(&run.stdout, "UndefinedMetafield"),
        ["templates/product.json:2"],
        "{}{}",
        run.stdout,
        run.stderr
    );
}

#[test]
fn a_json_file_that_cannot_be_opened_does_not_stop_the_checks() {
    let files = [
        (".theme-check.yml", METAFIELD_CHECKS),
        // So `old.json` is a folder.
        ("templates/old.json/a.txt", ""),
        ("templates/page.liquid", "{{ settings.missing }}"),
    ];
    let run = gate_check("own-unopened", &theme("own-unopened", &files), &[]);
    assert_eq!(places(&run.stdout, "UndefinedSetting").len(), 1);
    let summary = "\nUndefinedMetafield, metafield reads: 0 checked, 1 not checked";
    assert!(run.stdout.contains(summary), "{}", run.stdout);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
}

#[test]
fn files_that_disagree_on_a_metaobject_end_with_2() {
    let definitions = |field_type: &str| {
        format!(
            r#"{{ "version": 1, "source": null, "reduced": false,
                "read": {{ "metafields": [], "metaobjects": true }}, "metafields": {{}},
                "metaobjects": {{ "author": {{ "born": {{ "type": "{field_type}" }} }} }} }}"#
        )
    };
    let config = "Definitions:\n  files: [a.json, b.json]\n\
                  UndefinedMetaobject:\n  enabled: true\n";
    let files = [
        (".theme-check.yml", config),
        ("a.json", &definitions("date")),
        ("b.json", &definitions("number_integer")),
    ];
    let run = gate_check("own-metaobjects", &theme("own-metaobjects", &files), &[]);
    let problem = "`metaobjects.author: born` is `date` in a.json but `number_integer` in b.json";
    assert!(run.stderr.contains(problem), "{}", run.stderr);
    assert_eq!(run.code, Some(2));
}

const METAOBJECTS: &str = r#"{
    "version": 1, "source": null, "reduced": false,
    "read": { "metafields": ["product"], "metaobjects": true },
    "metafields": {},
    "metaobjects": { "author": { "biography": { "type": "multi_line_text_field" } } }
}"#;

/// The files that a run has to find by itself, with one mistake in each.
const METAOBJECT_THEME: [(&str, &str); 6] = [
    ("defs.json", METAOBJECTS),
    (
        "sections/bio.liquid",
        "{{ metaobject.biograpy.value.width }}\n{{ metaobject.biography.value.width }}",
    ),
    (
        "templates/metaobject/author.json",
        r#"{ "sections": { "main": { "type": "bio", "settings": {
            "text": "{{ metaobject.name.value }}" } } }, "order": ["main"] }"#,
    ),
    ("templates/metaobject/autor.liquid", "{{ metaobject.name }}"),
    (
        "blocks/writer.liquid",
        "{% schema %}\n{ \"name\": \"Writer\", \"settings\": [\n\
         { \"type\": \"metaobject\", \"id\": \"writer\", \"label\": \"W\", \"metaobject_type\": \"autor\" }\n\
         ] }\n{% endschema %}",
    ),
    // Another check's.
    ("templates/page.liquid", "{{ product.metafields.custom.x }}"),
];

#[test]
fn a_metaobject_mistake_is_reported_once_with_the_check_alone_and_with_the_others() {
    let alone = "UndefinedMetaobject:\n  enabled: true\n";
    for (checks, widths) in [
        (alone.to_string(), vec![]),
        (
            format!("{alone}{METAFIELD_CHECKS}"),
            vec!["sections/bio.liquid:2"],
        ),
    ] {
        let config = format!("Definitions:\n  files: [defs.json]\n{checks}");
        let files = [
            &[(".theme-check.yml", config.as_str())],
            &METAOBJECT_THEME[..],
        ]
        .concat();
        let run = gate_check("own-metaobject", &theme("own-metaobject", &files), &[]);

        let finding = "\
sections/bio.liquid:1:15: warning[UndefinedMetaobject]: The field `biograpy` of the metaobject `author` isn't defined in defs.json.
  |
1 | {{ metaobject.biograpy.value.width }}
  |               ^^^^^^^^
  |
  = help: Did you mean `biography`? If the store has it, save and import the definitions again.
";
        assert!(run.stdout.contains(finding), "{}", run.stdout);
        let expected = [
            "blocks/writer.liquid:3",
            "sections/bio.liquid:1",
            "templates/metaobject/author.json:2",
            "templates/metaobject/autor.liquid:1",
        ];
        assert_eq!(places(&run.stdout, "UndefinedMetaobject"), expected);
        assert_eq!(places(&run.stdout, "UnknownProperty"), widths);
        assert!(places(&run.stdout, "UnknownObjectProperty").is_empty());
        let summary = "\nUndefinedMetaobject, metaobject types and fields: 6 checked, \
                       1 not checked (85% checked)\n";
        assert!(run.stdout.contains(summary), "{}", run.stdout);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
    }
}

#[test]
fn metaobjects_are_only_looked_at_when_the_check_is_on() {
    let config = format!("Definitions:\n  files: [defs.json]\n{METAFIELD_CHECKS}");
    let files = [
        &[(".theme-check.yml", config.as_str())],
        &METAOBJECT_THEME[..],
    ]
    .concat();
    let run = gate_check(
        "own-metaobject-off",
        &theme("own-metaobject-off", &files),
        &[],
    );
    assert!(
        !run.stdout.contains("UndefinedMetaobject"),
        "{}",
        run.stdout
    );
}

#[test]
fn a_json_template_that_cannot_be_opened_leaves_the_type_of_sections_open() {
    let config = "Definitions:\n  files: [defs.json]\nUndefinedMetaobject:\n  enabled: true\n\
                  ignore: [templates/old.json]\n";
    let files = [
        &[
            (".theme-check.yml", config),
            // So `old.json` is a folder.
            ("templates/old.json/a.txt", ""),
        ],
        &METAOBJECT_THEME[..],
    ]
    .concat();
    let run = gate_check(
        "own-metaobject-old",
        &theme("own-metaobject-old", &files),
        &[],
    );
    // The section's reads are open now, and the others are still checked.
    let expected = [
        "blocks/writer.liquid:3",
        "templates/metaobject/author.json:2",
        "templates/metaobject/autor.liquid:1",
    ];
    assert_eq!(places(&run.stdout, "UndefinedMetaobject"), expected);
    let json = gate_check(
        "own-metaobject-old",
        &theme("own-metaobject-old", &files),
        &["--format", "json"],
    );
    let json: Value = serde_json::from_str(&json.stdout).unwrap();
    let reasons = &json["unchecked"]["UndefinedMetaobject"]["reasons"];
    assert_eq!(reasons["code that can't be read may use the section"], 2);
    // `ignore` leaves the file itself out of the count.
    assert!(reasons["the JSON can't be read"].is_null(), "{reasons}");
    assert_eq!(json["finished"], true, "{json}");
}

const CHOICES: &str = r#"{
    "version": 1, "source": null, "reduced": false,
    "read": { "metafields": ["product"], "metaobjects": true },
    "metafields": { "product": { "custom": {
        "fit": { "type": "single_line_text_field", "choices": ["regular", "slim"] },
        "photo": { "type": "color" },
        "sizes": { "type": "list.single_line_text_field" }
    } } },
    "metaobjects": {}
}"#;

/// One mistake on each line for `MetafieldValue`, and one for each of the others.
const FIT: &str = "\
{% if product.metafields.custom.fit.value == 'regulr' %}{% endif %}
{% for size in product.metafields.custom.sizes %}{{ size.width }}{% endfor %}
{{ product.metafields.custom.photo.red.width }}
{% if product.metafields.custom.fitt.value == 'slim' %}{% endif %}
{{ product.metafields.custom.photo.vlaue }}
{{ product.metafields.custom.fit.value.width }}";

#[test]
fn a_metafield_value_is_reported_once_with_the_check_alone_and_with_the_others() {
    let alone = "MetafieldValue:\n  enabled: true\n";
    let others = [
        "UndefinedMetafield",
        "UnknownObjectProperty",
        "UnknownProperty",
    ];
    for (checks, lines_of_others) in [
        (alone.to_string(), [vec![], vec![], vec![]]),
        (
            format!("{alone}{METAFIELD_CHECKS}"),
            [["fit.liquid:4"], ["fit.liquid:5"], ["fit.liquid:6"]].map(Vec::from),
        ),
    ] {
        let config = format!("Definitions:\n  files: [defs.json]\n{checks}");
        let files = [
            (".theme-check.yml", config.as_str()),
            ("defs.json", CHOICES),
            ("sections/fit.liquid", FIT),
        ];
        let run = gate_check("own-value", &theme("own-value", &files), &[]);

        let finding = "\
sections/fit.liquid:1:46: warning[MetafieldValue]: `regulr` isn't one of the choices of the metafield `product.metafields.custom.fit` in defs.json. They are `regular`, `slim`.
  |
1 | {% if product.metafields.custom.fit.value == 'regulr' %}{% endif %}
  |                                              ^^^^^^^^
  |
  = help: Did you mean `regular`? If the store has it, save and import the definitions again.
";
        assert!(run.stdout.contains(finding), "{}", run.stdout);
        let expected = [
            "sections/fit.liquid:1",
            "sections/fit.liquid:2",
            "sections/fit.liquid:3",
        ];
        assert_eq!(places(&run.stdout, "MetafieldValue"), expected);
        for (check, lines) in others.iter().zip(lines_of_others) {
            let lines: Vec<String> = lines
                .iter()
                .map(|line| format!("sections/{line}"))
                .collect();
            assert_eq!(places(&run.stdout, check), lines, "{check}: {}", run.stdout);
        }
        if checks != alone {
            // `red` is no longer counted here, and the `width` behind it is.
            for summary in [
                "known objects: 9 checked, 0 not",
                "property reads: 1 checked, 3 not",
            ] {
                assert!(run.stdout.contains(summary), "{}", run.stdout);
            }
        }
        let summary = "\nMetafieldValue, comparisons and loops with metafields: 3 checked, \
                       1 not checked (75% checked)\n";
        assert!(run.stdout.contains(summary), "{}", run.stdout);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
    }
}

#[test]
fn a_file_that_cannot_be_read_or_is_ignored_does_not_stop_the_check_on_values() {
    let config = "ignore: [snippets/old.liquid]\nDefinitions:\n  files: [defs.json]\n\
                  MetafieldValue:\n  enabled: true\n";
    let files = [
        (".theme-check.yml", config),
        ("defs.json", CHOICES),
        ("sections/fit.liquid", FIT),
        ("snippets/old.liquid", FIT),
        // The parser gives up on this one, so nothing in it is known.
        (
            "snippets/broken.liquid",
            "{% if product.metafields.custom.fit.value == 'x' %}",
        ),
        ("templates/product.json", "{ broken, metafields"),
        // So `old.json` is a folder.
        ("templates/old.json/a.txt", ""),
    ];
    let run = gate_check("own-value-old", &theme("own-value-old", &files), &[]);
    let expected = [
        "sections/fit.liquid:1",
        "sections/fit.liquid:2",
        "sections/fit.liquid:3",
    ];
    assert_eq!(
        places(&run.stdout, "MetafieldValue"),
        expected,
        "{}",
        run.stdout
    );
    let summary =
        "\nMetafieldValue, comparisons and loops with metafields: 3 checked, 2 not checked";
    assert!(run.stdout.contains(summary), "{}", run.stdout);
}

/// The snippet only says `fit`, so the hint tells where that comes from.
#[test]
fn a_value_is_followed_into_the_snippet_that_gets_it() {
    let snippet = "\
{% if fit == 'regulr' %}{{ other.title }}{% endif %}
{% assign text = fit | append: '' %}{% case text %}{% when 'slim' %}{% when 'wide' %}{% endcase %}
{% if large %}{% if fit == 'large' %}{% endif %}{% endif %}{% unless fit %}{% endunless %}{% if large %}{% if fit == true %}{% endif %}{% endif %}
{% for size in sizes %}{{ size.width }}{% endfor %}
{% if card.metafields.custom.fit.value == 'x' %}{% endif %}";
    let section = "\
{% assign fit = product.metafields.custom.fit.value %}
{% render 'fit', fit: fit, sizes: product.metafields.custom.sizes, other: product[key] %}";
    let config = format!(
        "Definitions:\n  files: [defs.json]\nMetafieldValue:\n  enabled: true\n{METAFIELD_CHECKS}"
    );
    let files = [
        (".theme-check.yml", config.as_str()),
        ("defs.json", CHOICES),
        ("sections/fit.liquid", section),
        ("snippets/fit.liquid", snippet),
    ];
    let folder = theme("own-callers", &files);
    let run = gate_check("own-callers", &folder, &[]);

    let finding = "\
snippets/fit.liquid:1:14: warning[MetafieldValue]: `regulr` isn't one of the choices of the metafield `product.metafields.custom.fit` in defs.json. They are `regular`, `slim`.
  |
1 | {% if fit == 'regulr' %}{{ other.title }}{% endif %}
  |              ^^^^^^^^
  |
  = help: Did you mean `regular`? If the store has it, save and import the definitions again. This is about what other files pass as `fit` (as in sections/fit.liquid:2).
";
    assert!(run.stdout.contains(finding), "{}", run.stdout);
    let expected = [
        "snippets/fit.liquid:1",
        "snippets/fit.liquid:2",
        "snippets/fit.liquid:4",
    ];
    assert_eq!(places(&run.stdout, "MetafieldValue"), expected);
    let unclear = "\ngate can't tell what 1 argument holds for snippets, which leaves code in them \
                   unchecked. The first is sections/fit.liquid:2: product[key]\n";
    assert!(run.stdout.contains(unclear), "{}", run.stdout);
    assert_eq!(run.code, Some(0), "{}", run.stderr);

    let json = gate_check("own-callers", &folder, &["--format", "json"]);
    let output: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(output["unclearArguments"][0]["path"], "sections/fit.liquid");
    let unchecked = &output["unchecked"]["MetafieldValue"]["reasons"];
    let for_something_else =
        "it doesn't work with what other files pass now, but it may be meant for something else";
    assert_eq!(unchecked[for_something_else], 2, "{unchecked}");
    // No file passes a `card`.
    let maybe_passed = "nothing here gives the name a value, but another file may";
    assert_eq!(unchecked[maybe_passed], 1, "{unchecked}");

    // An argument matters only when it leaves something unchecked.
    let without_reads = [&files[..3], &[("snippets/fit.liquid", "{{ other }}")]].concat();
    let folder = theme("own-callers-unused", &without_reads);
    let run = gate_check("own-callers-unused", &folder, &[]);
    assert!(!run.stdout.contains("gate can't tell"), "{}", run.stdout);

    // One of these that can't be opened, here because it's a folder, can pass anything.
    for unread in ["templates/old.json", "config/settings_data.json"] {
        let config = format!("{config}ignore: [{unread}]\n");
        let file_inside = format!("{unread}/a.txt");
        let with_folder = [
            &[
                (".theme-check.yml", config.as_str()),
                (file_inside.as_str(), ""),
            ],
            &files[1..],
        ]
        .concat();
        let folder = theme("own-callers-old", &with_folder);
        let run = gate_check("own-callers-old", &folder, &[]);
        let found = places(&run.stdout, "MetafieldValue");
        assert!(found.is_empty(), "{unread}: {}", run.stdout);
    }
}

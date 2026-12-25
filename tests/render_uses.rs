//! Runs `gate render` for one file of a theme, for each way in which a page can use a file, and
//! for files that seem to be fine only because nothing rendered them.

mod common;

use std::fs;
use std::path::Path;

use serde_json::Value;
use serde_json::json;

use common::render_report;
use common::small_themes::theme;

const MISTAKE: &str = "{{ 1 | divided_by: 0 }}";

fn paths_of_findings(report: &Value) -> Vec<&str> {
    let findings = report["findings"].as_array().unwrap().iter();
    findings.map(|one| one["path"].as_str().unwrap()).collect()
}

#[test]
fn every_way_to_use_a_file_is_followed() {
    let main = "{% content_for 'blocks' %}\
        {% content_for 'block', media_type: 'image', type : 'media', id: 'm' %}\
        {% assign kind = 'badge' %}{% content_for 'block', type: kind, id: 'b' %}\
        {{ section.settings.code }}{% assign name = 'any' %}{% include name %}\
        {% schema %}{ \"name\": \"Main\", \"blocks\": [{ \"type\": \"@theme\" }],\
        \"settings\": [{ \"type\": \"liquid\", \"id\": \"code\", \"label\": \"Code\" }] }{% endschema %}";
    let page = r#"{ "sections": { "main": { "type": "main",
        "settings": { "code": "{% render 'promo' %}" },
        "blocks": { "t": { "type": "text" } }, "block_order": ["t"] } }, "order": ["main"] }"#;
    let group = r#"{ "type": "header", "name": "Head",
        "sections": { "head": { "type": "head" } }, "order": ["head"] }"#;
    let block = format!("{MISTAKE}{{% schema %}}{{ \"name\": \"Block\" }}{{% endschema %}}");
    let name = "render-uses";
    let theme = theme(
        name,
        &[
            (
                "layout/theme.liquid",
                "{% sections 'head-group' %}{% render 'places' %}",
            ),
            ("snippets/places.liquid", "{% section 'foot' %}"),
            ("sections/head-group.json", group),
            ("sections/head.liquid", MISTAKE),
            ("sections/foot.liquid", MISTAKE),
            ("sections/main.liquid", main),
            ("blocks/text.liquid", &block),
            ("blocks/media.liquid", &block),
            ("blocks/badge.liquid", &block),
            ("snippets/promo.liquid", MISTAKE),
            ("snippets/any.liquid", MISTAKE),
            ("templates/index.json", page),
        ],
    );
    for (file, mistake) in [
        ("sections/head-group.json", "sections/head.liquid"),
        // The layout places it through a snippet, so the layout is rendered to ask it.
        ("sections/foot.liquid", "sections/foot.liquid"),
        ("blocks/text.liquid", "blocks/text.liquid"),
        ("blocks/media.liquid", "blocks/media.liquid"),
        ("blocks/badge.liquid", "blocks/badge.liquid"),
        ("snippets/promo.liquid", "snippets/promo.liquid"),
        ("snippets/any.liquid", "snippets/any.liquid"),
    ] {
        let (code, report) = render_report(name, &theme.join(file), &[]);
        assert!(
            paths_of_findings(&report).contains(&mistake),
            "{file}: {report}"
        );
        assert_eq!(report["rendered"]["notRun"], json!([]), "{file}");
        assert_eq!(code, Some(1), "{file}");
    }
}

#[test]
fn a_mistake_that_keeps_the_named_section_off_the_page_is_reported() {
    let name = "render-broken-asker";
    let layout = "{% if shop %}{% render 'places' %}";
    let theme = theme(
        name,
        &[
            ("layout/theme.liquid", layout),
            ("snippets/places.liquid", "{% section 'foot' %}"),
            ("sections/foot.liquid", "fine"),
        ],
    );
    let (code, report) = render_report(name, &theme.join("sections/foot.liquid"), &[]);
    assert_eq!(paths_of_findings(&report), ["layout/theme.liquid"]);
    assert_eq!(
        report["rendered"]["notRun"],
        json!(["sections/foot.liquid"])
    );
    assert_eq!(code, Some(1));
}

#[test]
fn files_that_were_not_rendered_are_named_once() {
    let name = "render-not-run";
    let theme = theme(
        name,
        &[
            (
                "layout/theme.liquid",
                "{% if 1 == 2 %}{% render 'never' %}{% endif %}\
                 {% if shop.other %}{% render 'maybe' %}{% endif %}",
            ),
            ("snippets/lonely.liquid", MISTAKE),
            ("snippets/maybe.liquid", ""),
            ("snippets/never.liquid", MISTAKE),
            ("templates/page.json", "{"),
        ],
    );
    let (_, whole) = render_report(name, &theme, &[]);
    let not_run = json!(["snippets/lonely.liquid", "snippets/never.liquid"]);
    assert_eq!(whole["rendered"]["notRun"], not_run);

    // With a file that every page uses, the others are still looked up.
    let others = [
        "snippets/lonely.liquid",
        "snippets/never.liquid",
        "templates/page.json",
    ];
    let others = others.map(|file| theme.join(file));
    let others: Vec<&str> = others.iter().map(|file| file.to_str().unwrap()).collect();
    let settings = theme.join("config/settings_schema.json");
    let (_, report) = render_report(name, &settings, &others);
    let rendered = &report["rendered"];
    assert_eq!(rendered["notUsed"], json!(["snippets/lonely.liquid"]));
    assert_eq!(rendered["notRun"], json!(["snippets/never.liquid"]));
    assert_eq!(report["problems"][0]["path"], "templates/page.json");
}

#[test]
fn only_code_that_ran_counts_as_run() {
    let name = "render-began";
    let endless = "{% for a in (1..100000) %}{% for b in (1..100000) %}{% endfor %}{% endfor %}";
    let group = r#"{ "type": "header", "name": "G",
        "sections": { "a": { "type": "fine" } }, "order": ["a"] }"#;
    let page = r#"{ "sections": { "a": { "type": "endless" } }, "order": ["a"] }"#;
    let theme = theme(
        name,
        &[
            (
                "layout/theme.liquid",
                "{% assign none = '' | split: ',' %}{% render 'card' for none as item %}\
                 {% include 'row' with none %}{% if 1 == 2 %}{% sections 'g' %}{% endif %}",
            ),
            ("snippets/card.liquid", MISTAKE),
            ("snippets/row.liquid", MISTAKE),
            ("snippets/used.liquid", ""),
            ("sections/fine.liquid", ""),
            ("sections/g.json", group),
            (
                "sections/endless.liquid",
                &format!("{{% render 'used' %}}{endless}"),
            ),
            ("templates/page.json", page),
        ],
    );
    for (file, code, is_run) in [
        ("snippets/card.liquid", 0, false),
        ("snippets/row.liquid", 0, false),
        ("sections/g.json", 0, false),
        ("sections/endless.liquid", 2, true),
        ("snippets/used.liquid", 2, true),
    ] {
        let (found, report) = render_report(name, &theme.join(file), &[]);
        let not_run = if is_run { json!([]) } else { json!([file]) };
        assert_eq!(report["rendered"]["notRun"], not_run, "{file}");
        assert_eq!(report["rendered"]["notUsed"], json!([]), "{file}");
        assert_eq!(found, Some(code), "{file}");
    }
}

/// Shopify has no section outside of its folder either.
#[test]
fn a_group_outside_of_the_folder_for_sections_is_missing() {
    let name = "render-dots";
    let theme = theme(
        name,
        &[
            ("layout/theme.liquid", "{% sections '../templates/index' %}"),
            ("sections/a.liquid", ""),
        ],
    );
    let (code, report) = render_report(name, &theme, &[]);
    assert_eq!(code, Some(2));
    let path = "sections/../templates/index.json";
    assert_eq!(report["problems"][0]["path"], path);
}

/// The config would have another folder rendered than the one with the file.
#[test]
fn a_file_beside_a_config_for_another_folder_is_refused() {
    let name = "render-other-root";
    let theme = theme(name, &[(".theme-check.yml", "root: dist\n")]);
    copy_theme(&theme, &theme.join("dist"));
    let (code, report) = render_report(name, &theme.join("layout/theme.liquid"), &[]);
    assert_eq!(code, Some(2));
    assert_eq!(report["problems"][0]["code"], "no-theme");
    let (code, _) = render_report(name, &theme.join("dist/layout/theme.liquid"), &[]);
    assert_eq!(code, Some(0));
}

fn copy_theme(from: &Path, to: &Path) {
    for file in [
        "config/settings_schema.json",
        "layout/theme.liquid",
        "templates/index.json",
    ] {
        fs::create_dir_all(to.join(file).parent().unwrap()).unwrap();
        fs::copy(from.join(file), to.join(file)).unwrap();
    }
}

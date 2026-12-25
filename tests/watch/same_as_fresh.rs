//! After every edit, `gate check --watch` has to say what a fresh `gate check` says. Silence
//! or an old result would look like a theme without mistakes.

use std::fs;
use std::path::Path;

use crate::common::small_themes::{folder, theme};
use crate::watching::{Watching, changed, fresh_result, without_watch};

#[derive(Debug)]
enum Edit {
    Save(&'static str, &'static str),
    Delete(&'static str),
    Rename(&'static str, &'static str),
}
use Edit::{Delete, Rename, Save};

impl Edit {
    fn make(&self, folder: &Path) {
        match self {
            Save(path, text) => {
                let file = folder.join(path);
                fs::create_dir_all(file.parent().unwrap()).unwrap();
                fs::write(file, text).unwrap();
            }
            Delete(path) => {
                let path = folder.join(path);
                if path.is_dir() {
                    fs::remove_dir_all(path).unwrap();
                } else {
                    fs::remove_file(path).unwrap();
                }
            }
            Rename(from, to) => fs::rename(folder.join(from), folder.join(to)).unwrap(),
        }
    }

    /// Whether the edit is about the file. Paths in a result can start in another folder.
    fn is_about(&self, file: &str, below: &str) -> bool {
        let without_start = |path: &str| {
            let path = path.trim_start_matches("../");
            path.strip_prefix(below).unwrap_or(path).to_string()
        };
        let paths = match self {
            Save(path, _) | Delete(path) => vec![path],
            // One of them can be a place that isn't looked at.
            Rename(from, to) => vec![from, to],
        };
        paths
            .iter()
            .any(|path| without_start(file).starts_with(&without_start(path)))
    }
}

/// Every edit has to change the result, or the test would show nothing about it. `below` is
/// where the findings' paths start, from the folder.
fn expect_the_same(name: &str, folder: &Path, below: &str, edits: &[Edit]) {
    let watching = Watching::start(name, folder, &["--format", "json"]);
    let mut last = without_watch(&watching.next_result());
    assert_eq!(last, fresh_result(name, folder));
    for edit in edits {
        edit.make(folder);
        let result = watching.next_result();
        let files = changed(&result);
        assert!(
            files.iter().any(|file| edit.is_about(file, below)),
            "{edit:?}: {files:?}"
        );
        let result = without_watch(&result);
        assert_eq!(result, fresh_result(name, folder), "{edit:?}");
        assert_ne!(result, last, "{edit:?} changed nothing");
        last = result;
    }
}

const SECTION: &str = "sections/main.liquid";
const SNIPPET: &str = "snippets/price.liquid";
const BLOCK: &str = "blocks/text.liquid";
const TEMPLATE: &str = "templates/index.json";
const CONFIG: &str = ".theme-check.yml";
const LAYOUT: &str = "layout/theme.liquid";

#[test]
fn liquid_files() {
    let theme = theme("fresh-liquid", &[]);
    let edits = [
        Save(SECTION, "{% render 'price' %}"),
        Save(SNIPPET, "{{ 'a' | nothing }}"),
        Save(SNIPPET, "{{ product.title | more }}"),
        Save(SNIPPET, "{% if product %}"),
        Save(SNIPPET, "{{ product.title }}"),
        Rename(SNIPPET, "snippets/cost.liquid"),
        Rename("snippets/cost.liquid", SNIPPET),
        Delete(SNIPPET),
        Save(SNIPPET, "{{ settings.missing }}"),
        Save(SECTION, "{% render 'price' %}{{ section.settings.size }}"),
        Save(
            SECTION,
            r#"{% render 'price' %}{{ section.settings.size }}{% content_for 'blocks' %}{% schema %}{ "name": "Main", "settings": [{ "type": "text", "id": "size", "label": "Size" }] }{% endschema %}"#,
        ),
        Save(
            SECTION,
            r#"{% content_for 'blocks' %}{% schema %}{ "name": "Main", "blocks": [{ "type": "text" }] }{% endschema %}"#,
        ),
        Save(BLOCK, "{{ block.settings.words }}"),
        Save(
            BLOCK,
            r#"{{ block.settings.words }}{% schema %}{ "name": "Text", "settings": [{ "type": "text", "id": "words", "label": "Words" }] }{% endschema %}"#,
        ),
        Save(BLOCK, "{% schema %}{ \"name\": \"Text\", }{% endschema %}"),
        Rename(BLOCK, "blocks/words.liquid"),
        Delete("blocks"),
        Save(
            LAYOUT,
            "{{ content_for_header }}{{ content_for_layout }}{% section 'header' %}",
        ),
        Save("sections/header.liquid", "{{ nothing }}"),
        Rename("sections/header.liquid", "sections/top.liquid"),
        Save(LAYOUT, "{{ content_for_layout }}"),
        Delete(LAYOUT),
        Save(LAYOUT, "{{ content_for_header }}{{ content_for_layout }}"),
        Save("templates/customers/login.liquid", "{{ nothing }}"),
        Delete("templates/customers"),
        Save("elsewhere/deep/a.liquid", "{{ nothing }}"),
        Delete("elsewhere"),
    ];
    expect_the_same("fresh-liquid", &theme, "", &edits);
}

#[test]
fn json_files_and_assets() {
    let page = "{{ 'app.js' | asset_url | script_tag }}{{ 'app.css' | asset_url | stylesheet_tag }}\
                {{ settings.size }}{{ 'cart.title' | t }}";
    let files = [
        ("templates/page.liquid", page),
        (SECTION, "{{ section.id }}"),
        ("locales/en.default.json", "{}"),
    ];
    let theme = theme("fresh-json", &files);
    let schema = "config/settings_schema.json";
    let locale = "locales/en.default.json";
    let edits = [
        Save("assets/app.js", "let a = 1;"),
        Save("assets/app.css", ".a { color: red; }"),
        Rename("assets/app.js", "assets/main.js"),
        Rename("assets/main.js", "assets/app.js"),
        Delete("assets"),
        Save(
            schema,
            r#"[{ "name": "Shape", "settings": [{ "type": "text", "id": "size", "label": "Size" }] }]"#,
        ),
        Save(
            schema,
            r#"[{ "name": "Shape", "settings": [{ "type": "text", "id": "sizes", "label": "Size" }] }]"#,
        ),
        Save(schema, "[{"),
        Delete(schema),
        Save(schema, "[]"),
        Save(locale, r#"{ "cart": { "title": "Cart" } }"#),
        Save("locales/fr.json", "{}"),
        Save("locales/fr.json", r#"{ "cart": { "title": "Panier" } }"#),
        Save("locales/fr.json", r#"{ "cart": { "#),
        Rename("locales/fr.json", "locales/de.json"),
        Delete("locales"),
        Save(TEMPLATE, r#"{ "sections": { "a": { "type": "main" } } "#),
        Save(
            TEMPLATE,
            r#"{ "sections": { "a": { "type": "gone" } }, "order": ["a"] }"#,
        ),
        Save(
            TEMPLATE,
            r#"{ "sections": { "a": { "type": "main" } }, "order": ["a", "b"] }"#,
        ),
        Delete(TEMPLATE),
        Save("sections/group.json", r#"{ "type": "header" }"#),
        Delete("sections/group.json"),
        Save("config/settings_data.json", "{,"),
        Delete("config"),
        Save(schema, "[]"),
    ];
    expect_the_same("fresh-json", &theme, "", &edits);
}

const DEFINITIONS: &str = r#"{ "product": [{ "key": "lead_time", "namespace": "custom",
    "type": { "name": "single_line_text_field", "category": "TEXT" } }] }"#;

#[test]
fn the_config_and_what_it_names() {
    let page = "{{ nothing }}{{ product.metafields.custom.lead_tme }}{{ 'a' | no_such_filter }}";
    // Only the rules for a theme miss something in this layout, not those for an extension.
    let layout = (LAYOUT, "{{ content_for_layout }}");
    let theme = theme("fresh-config", &[("templates/page.liquid", page), layout]);
    let baseline = r#"{ "version": 1, "findings": [
        { "path": "templates/page.liquid", "check": "Gone", "message": "", "codeHash": "", "count": 1 }] }"#;
    let edits = [
        Save(CONFIG, "UndefinedObject:\n  enabled: false\n"),
        Save(CONFIG, "extends: ./base.yml\n"),
        Save("base.yml", "UndefinedObject:\n  severity: info\n"),
        Save("base.yml", "extends: [./deep/more.yml]\n"),
        Save("deep/more.yml", "ignore:\n  - templates/*\n"),
        Save("deep/more.yml", "extends: theme-check:recommended\n"),
        Save("deep/more.yml", "extends: ../base.yml\n"),
        Delete("base.yml"),
        Save(CONFIG, "extends: shared/theme.yml\n"),
        Save(
            "node_modules/shared/theme.yml",
            "UnknownFilter:\n  severity: info\n",
        ),
        Delete("node_modules"),
        Save(
            CONFIG,
            "Definitions:\n  files: [.shopify/metafields.json, ../fresh-config-more.json]\nUndefinedMetafield:\n  enabled: true\n",
        ),
        Save(".shopify/metafields.json", DEFINITIONS),
        Save("../fresh-config-more.json", r#"{ "product": [] }"#),
        Delete("../fresh-config-more.json"),
        Save(".shopify/metafields.json", "{"),
        Save(CONFIG, "ignore: [\n"),
        Save(CONFIG, "{}\n"),
        Save(".themegate-baseline.json", "{}"),
        Save(".themegate-baseline.json", baseline),
        Delete(".themegate-baseline.json"),
        Save(CONFIG, "root: ./dist\n"),
        Delete(CONFIG),
        Save("example.app.toml", ""),
        Delete("example.app.toml"),
    ];
    expect_the_same("fresh-config", &theme, "", &edits);
}

#[test]
fn a_theme_below_the_config() {
    let files = [
        (CONFIG, "root: ./dist\n"),
        ("dist/config/settings_schema.json", "[]"),
        (
            "dist/layout/theme.liquid",
            "{{ content_for_header }}{{ content_for_layout }}",
        ),
        ("dist/templates/page.liquid", "{{ nothing }}"),
    ];
    let folder = folder("fresh-root", &files);
    let edits = [
        Save("dist/templates/page.liquid", "{{ nothing }}{{ more }}"),
        Save(
            CONFIG,
            "root: ./dist\nUndefinedObject:\n  severity: error\n",
        ),
        Save("dist/snippets/a.liquid", "{{ nothing }}"),
        Rename("dist/config", "dist/other"),
        Rename("dist/other", "dist/config"),
    ];
    expect_the_same("fresh-root", &folder, "dist/", &edits);
}

const THEME_TYPE: &str = "type = \"theme\"\n";

#[test]
fn an_app() {
    let files = [
        ("shopify.app.toml", ""),
        ("extensions/a/shopify.extension.toml", THEME_TYPE),
        ("extensions/a/blocks/star.liquid", "{{ nothing }}"),
    ];
    let app = folder("fresh-app", &files);
    let edits = [
        Save("extensions/a/blocks/star.liquid", "{{ nothing }}{{ more }}"),
        Save(
            "extensions/a/.theme-check.yml",
            "UndefinedObject:\n  enabled: false\n",
        ),
        Delete("extensions/a/.theme-check.yml"),
        Save("extensions/group/b/shopify.extension.toml", THEME_TYPE),
        Save("extensions/group/b/blocks/b.liquid", "{{ nothing }}"),
        Save("extensions/group/b/shopify.extension.toml", "type = "),
        Save(
            "extensions/group/b/shopify.extension.toml",
            "type = \"function\"\n",
        ),
        Save("extensions/group/b/shopify.extension.toml", THEME_TYPE),
        Rename("extensions/group", "extensions/others"),
        Save("shopify.app.toml", "extension_directories = [\"apps/*\"]\n"),
        Rename("extensions", "apps"),
        Save(
            "shopify.app.staging.toml",
            "extension_directories = [\"more\"]\n",
        ),
        Save("more/shopify.extension.toml", THEME_TYPE),
        Save(".themegate-baseline.json", "{"),
        Delete(".themegate-baseline.json"),
        Delete("shopify.app.staging.toml"),
        Save("shopify.app.toml", "extension_directories = 5\n"),
        Save("shopify.app.toml", "extension_directories = [\"apps\"]\n"),
        Delete("apps/a/blocks/star.liquid"),
        Delete("apps"),
        Save("shopify.app.toml", ""),
    ];
    expect_the_same("fresh-app", &app, "", &edits);
}

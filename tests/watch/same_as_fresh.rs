//! After every edit, `gate check --watch` has to say what a fresh `gate check` says. Silence
//! or an old result would look like a theme without mistakes.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::common::small_themes::{folder, theme};
use crate::watching::{Watching, changed, delete, fresh_result, save, without_watch};

#[derive(Debug)]
enum Edit {
    Save(&'static str, &'static str),
    Delete(&'static str),
    Rename(&'static str, &'static str),
    /// Makes a link, with the place it leads to.
    Link(&'static str, &'static str),
    NewFolder(&'static str),
}
use Edit::{Delete, Link, NewFolder, Rename, Save};

impl Edit {
    fn make(&self, folder: &Path) {
        match self {
            Save(path, text) => save(folder, path, text),
            Delete(path) => delete(folder, path),
            Rename(from, to) => fs::rename(folder.join(from), folder.join(to)).unwrap(),
            Link(path, to) => symlink(to, folder.join(path)).unwrap(),
            NewFolder(path) => fs::create_dir(folder.join(path)).unwrap(),
        }
    }

    /// Whether the edit is about the file. Paths in a result can start in another folder.
    fn is_about(&self, file: &str, below: &str) -> bool {
        let without_start = |path: &str| {
            let path = path.trim_start_matches("../");
            path.strip_prefix(below).unwrap_or(path).to_string()
        };
        let paths = match self {
            Save(path, _) | Delete(path) | Link(path, _) | NewFolder(path) => vec![path],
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

/// Shopify's rules and gate's own open some files by their path, also where a search for all
/// files of the theme doesn't get to.
#[test]
fn files_behind_links_and_hidden_ones() {
    let page = "{{ 'more/deep/a.png' | asset_url | image_tag }}";
    let files = [
        ("templates/page.liquid", page),
        (SECTION, "{% render 'more/deep/a' %}"),
        ("snippets/lonely.liquid", "a"),
    ];
    let theme = theme("fresh-links", &files);
    let elsewhere = folder("fresh-links-elsewhere", &[("files/a.txt", "")]);
    fs::rename(theme.join("templates"), elsewhere.join("templates")).unwrap();
    symlink(
        "../fresh-links-elsewhere/templates",
        theme.join("templates"),
    )
    .unwrap();
    fs::create_dir(theme.join("assets")).unwrap();
    for link in ["assets/more", "snippets/more"] {
        symlink("../../fresh-links-elsewhere/files", theme.join(link)).unwrap();
    }
    let edits = [
        Save("templates/customers/login.liquid", "{{ settings.gone }}"),
        Save("templates/customers/login.liquid", "{{ settings.missing }}"),
        Delete("templates/customers"),
        Save("snippets/more/deep/a.liquid", "a"),
        Save("assets/more/deep/a.png", "a"),
        Delete("assets/more"),
        Delete("snippets/more/deep"),
        Save("sections/.old.liquid", "{% render 'lonely' %}"),
        Delete("sections/.old.liquid"),
    ];
    expect_the_same("fresh-links", &theme, "", &edits);
}

/// The links to folders above must not send gate through them, or in a circle.
#[test]
fn two_links_to_one_folder() {
    let section = "{% render 'a/deep/x' %}{% render 'b/deep/x' %}";
    let theme = theme("fresh-twin-links", &[(SECTION, section)]);
    let shared = folder("fresh-twin-links-shared", &[("deep/x.liquid", "a")]);
    fs::create_dir(theme.join("snippets")).unwrap();
    for link in ["snippets/a", "snippets/b"] {
        symlink(&shared, theme.join(link)).unwrap();
    }
    symlink("..", shared.join("deep/up")).unwrap();
    symlink(&theme, shared.join("deep/theme")).unwrap();
    let edits = [
        Delete("snippets/b"),
        Link("snippets/b", "../../fresh-twin-links-shared"),
        Delete("snippets/a"),
    ];
    expect_the_same("fresh-twin-links", &theme, "", &edits);
}

/// Without the folder, Shopify's rules can't tell which snippets are in use.
#[test]
fn a_folder_without_files() {
    let section = r#"{% content_for 'blocks' %}{% render 'price' %}{% schema %}{ "name": "Main", "blocks": [{ "type": "@theme" }] }{% endschema %}"#;
    let files = [(SECTION, section), (SNIPPET, "a")];
    let theme = theme("fresh-folder", &files);
    let edits = [NewFolder("blocks"), Delete("blocks")];
    expect_the_same("fresh-folder", &theme, "", &edits);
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
fn what_the_config_needs_from_node_modules() {
    let page = ("templates/page.liquid", "{{ nothing }}");
    let theme = theme("fresh-modules", &[page]);
    let edits = [
        Save(CONFIG, "require: rules/index.js\n"),
        Save("node_modules/rules/index.js", ""),
        Delete("node_modules"),
        Save(CONFIG, "extends: ./base:1.yml\n"),
        Save("base:1.yml", "require: [rules/index.js]\n"),
        Save("node_modules/rules/index.js", ""),
        Delete("node_modules/rules/index.js"),
    ];
    expect_the_same("fresh-modules", &theme, "", &edits);
}

/// As some package managers fill `node_modules`.
#[test]
fn a_config_behind_a_link() {
    let files = [
        ("templates/page.liquid", "{{ nothing }}"),
        (
            "packages/a/base.yml",
            "UndefinedObject:\n  severity: info\n",
        ),
        (
            "packages/b/base.yml",
            "UndefinedObject:\n  severity: error\n",
        ),
        ("node_modules/a.txt", ""),
    ];
    let theme = theme("fresh-linked-config", &files);
    let edits = [
        Save(CONFIG, "extends: shared/base.yml\n"),
        Link("node_modules/shared", "../packages/a"),
        Delete("node_modules/shared"),
        Link("node_modules/shared", "../packages/b"),
        Save(
            "packages/b/base.yml",
            "UndefinedObject:\n  enabled: false\n",
        ),
    ];
    expect_the_same("fresh-linked-config", &theme, "", &edits);
}

/// What Shopify's CLI writes is read without a word about it in the config.
#[test]
fn definitions_that_the_config_does_not_name() {
    let page = "{{ product.metafields.custom.lead_tme }}";
    let config = "UndefinedMetafield:\n  enabled: true\n";
    let files = [("templates/page.liquid", page), (CONFIG, config)];
    let theme = theme("fresh-definitions", &files);
    let edits = [
        Save(".shopify/metafields.json", "{"),
        Save(".shopify/metafields.json", DEFINITIONS),
        Delete(".shopify"),
    ];
    expect_the_same("fresh-definitions", &theme, "", &edits);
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

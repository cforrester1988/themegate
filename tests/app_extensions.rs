//! Runs gate on apps: which theme app extensions it finds, and what it says about them.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use common::small_themes::folder;
use common::{CheckRun, command_for, gate_check, run};

const APP: (&str, &str) = ("shopify.app.toml", "name = \"Example\"\n");
const THEME_TYPE: &str = "name = \"Example\"\ntype = \"theme\"\n";
/// Reads a setting that the block doesn't have.
const BLOCK: &str = "{{ block.settings.missing }}\n\
                     {% schema %}{ \"name\": \"A\", \"target\": \"section\", \"settings\": [] }{% endschema %}\n";

fn example_app() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/example-app")
}

fn check_json(name: &str, app: &Path) -> (CheckRun, Value) {
    let run = gate_check(name, app, &["--format", "json"]);
    let output = serde_json::from_str(&run.stdout).unwrap();
    (run, output)
}

/// The paths of what gate's own check found.
fn missing_settings(output: &Value) -> Vec<&str> {
    let findings = output["findings"].as_array().unwrap().iter();
    let own = findings.filter(|finding| finding["check"] == "UndefinedSetting");
    own.map(|finding| finding["path"].as_str().unwrap())
        .collect()
}

#[test]
fn an_app_gives_one_report_on_its_theme_extensions() {
    let (run, output) = check_json("example-app", &example_app());

    assert_eq!(
        output["extensions"].to_string(),
        r#"[{"path":"extensions/banner","filesChecked":1},{"path":"extensions/reviews","filesChecked":5}]"#
    );
    assert_eq!(output["summary"]["filesChecked"], 6);
    assert_eq!(output["problems"].to_string(), "[]");
    assert_eq!(
        missing_settings(&output),
        [
            "extensions/banner/blocks/banner.liquid",
            "extensions/reviews/blocks/stars.liquid"
        ]
    );
    let findings = output["findings"].to_string();
    for shopify_finding in ["UnknownFilter", "MissingTemplate", "ImgWidthAndHeight"] {
        assert!(findings.contains(shopify_finding), "{shopify_finding}");
    }
    assert_eq!(
        output["unchecked"]["UndefinedSetting"]["reasons"].to_string(),
        r#"{"the section or block is in another file":2,"the settings are those of the theme the app is added to":1}"#
    );
    assert_eq!(run.code, Some(1));
}

#[test]
fn a_path_to_one_extension_checks_only_that_one() {
    let banner = example_app().join("extensions/banner");
    let run = gate_check("one-extension", &banner, &[]);

    let first_line = "blocks/banner.liquid:1:47: error[UndefinedSetting]";
    assert!(run.stdout.contains(first_line), "{}", run.stdout);
    let summary = "Theme app extension .: 1 file\nChecked 1 file: 1 error";
    assert!(run.stdout.contains(summary), "{}", run.stdout);

    let run = gate_check(
        "a-function",
        &example_app().join("extensions/discount"),
        &[],
    );
    let message = "gate checks only theme app extensions";
    assert!(run.stderr.contains(message), "{}", run.stderr);
    assert_eq!(run.code, Some(2));
}

#[test]
fn every_app_file_says_where_to_look() {
    let app = folder(
        "app-directories",
        &[
            (
                "shopify.app.toml",
                "extension_directories = [\"apps/*/theme\"]",
            ),
            (
                "shopify.app.staging.toml",
                "extension_directories = [\"other/\"]",
            ),
            ("apps/one/theme/shopify.extension.toml", THEME_TYPE),
            ("apps/one/theme/blocks/a.liquid", BLOCK),
            ("other/group/two/shopify.theme.extension.toml", THEME_TYPE),
            ("other/group/two/blocks/a.liquid", BLOCK),
            // Nobody names this one.
            ("extensions/three/shopify.extension.toml", THEME_TYPE),
            ("other/node_modules/four/shopify.extension.toml", THEME_TYPE),
        ],
    );
    let (run, output) = check_json("app-directories", &app);

    assert_eq!(
        missing_settings(&output),
        [
            "apps/one/theme/blocks/a.liquid",
            "other/group/two/blocks/a.liquid"
        ]
    );
    assert_eq!(output["extensions"].as_array().unwrap().len(), 2);
    assert_eq!(run.code, Some(1));
}

#[test]
fn an_app_without_a_theme_extension_has_nothing_to_check() {
    let function = ("extensions/a/shopify.extension.toml", "type = \"function\"");
    for (name, files) in [
        ("app-without-any", vec![APP]),
        ("app-with-a-function", vec![APP, function]),
    ] {
        let app = folder(name, &files);
        let (run, output) = check_json(name, &app);
        assert_eq!(output["extensions"].to_string(), "[]");
        assert_eq!(output["finished"], true);
        assert_eq!(run.code, Some(0));

        for format in ["text", "github"] {
            let run = gate_check(name, &app, &["--format", format]);
            let message = "Nothing to check: this app has no theme app extension.";
            assert!(run.stdout.contains(message), "{}", run.stdout);
            assert_eq!(run.code, Some(0));
        }
    }
}

#[test]
fn whatever_can_hide_an_extension_ends_with_2() {
    let extension = ("extensions/a/shopify.extension.toml", THEME_TYPE);
    let block = ("extensions/a/blocks/a.liquid", BLOCK);
    for (path, text) in [
        ("extensions/b/shopify.extension.toml", "type = \"theme"),
        ("extensions/b/shopify.extension.toml", "name = \"secret\""),
        (
            "extensions/b/shopify.extension.toml",
            "[[extensions]]\nname = \"secret\"",
        ),
        (
            "shopify.app.staging.toml",
            "name = \"A\"\nclient_id = secret-1234",
        ),
        (
            "shopify.app.staging.toml",
            "extension_directories = \"secret\"",
        ),
        (
            "shopify.app.staging.toml",
            "extension_directories = [\"no-such-folder/*\"]",
        ),
    ] {
        let app = folder("hidden-extension", &[APP, extension, block, (path, text)]);
        let (run, output) = check_json("hidden-extension", &app);

        assert_eq!(output["problems"][0]["path"], path, "{text}");
        assert!(run.stderr.contains(path), "{}", run.stderr);
        assert!(!run.stderr.contains("secret"), "{}", run.stderr);
        // What can be checked still is.
        assert_eq!(missing_settings(&output), [block.0], "{text}");
        assert_eq!(run.code, Some(2), "{text}");
    }
}

#[test]
fn problems_name_the_extension_they_are_in() {
    let broken = "{% schema %}{ \"name\": }{% endschema %}";
    let app = folder(
        "app-problems",
        &[
            APP,
            ("extensions/a/shopify.extension.toml", THEME_TYPE),
            ("extensions/a/blocks/a.liquid", broken),
            ("extensions/b/shopify.extension.toml", THEME_TYPE),
            ("extensions/b/blocks/a.liquid", broken),
            ("extensions/c/shopify.extension.toml", THEME_TYPE),
            ("extensions/c/.theme-check.yml", "root: ../a\n"),
        ],
    );
    let (run, output) = check_json("app-problems", &app);

    let problems = output["problems"].as_array().unwrap();
    let paths: Vec<&Value> = problems.iter().map(|problem| &problem["path"]).collect();
    assert_eq!(
        paths,
        [
            "extensions/a/blocks/a.liquid",
            "extensions/b/blocks/a.liquid",
            "extensions/c"
        ]
    );
    let message = "In extensions/b: The settings in blocks/a.liquid can't be read";
    assert!(run.stderr.contains(message), "{}", run.stderr);
    assert_eq!(run.code, Some(2));
}

#[test]
fn an_extension_follows_its_own_config() {
    let config = "extends: theme-check:theme-app-extension\n\
                  root: ./dist\n\
                  UndefinedSetting:\n  severity: warning\n\
                  UnknownProperty:\n  enabled: true\n\
                  UndefinedMetaobject:\n  enabled: true\n";
    let app = folder(
        "app-config",
        &[
            APP,
            (".theme-check.yml", "UndefinedSetting:\n  enabled: false\n"),
            ("extensions/a/shopify.extension.toml", THEME_TYPE),
            ("extensions/a/.theme-check.yml", config),
            ("extensions/a/dist/blocks/a.liquid", BLOCK),
            (
                "extensions/a/dist/snippets/b.liquid",
                "{{ metaobject.name }}",
            ),
        ],
    );
    let (run, output) = check_json("app-config", &app);

    assert_eq!(
        missing_settings(&output),
        ["extensions/a/dist/blocks/a.liquid"]
    );
    // The one from UndefinedSetting is a warning here.
    assert_eq!(output["summary"]["errors"], 0, "{}", run.stdout);
    assert!(output["unchecked"]["UnknownProperty"].is_object());
    assert_eq!(output["unchecked"]["UndefinedMetaobject"]["count"], 1);
    let message = "the .theme-check.yml in the app's folder isn't used";
    assert!(run.stderr.contains(message), "{}", run.stderr);
    assert_eq!(run.code, Some(0));
}

#[test]
fn a_theme_beside_an_app_is_still_checked_as_a_theme() {
    let app = folder(
        "theme-in-app",
        &[
            APP,
            (".theme-check.yml", "root: ./theme\n"),
            ("theme/config/settings_schema.json", "[]"),
            ("theme/layout/theme.liquid", "{{ settings.missing }}"),
            ("theme/templates/index.json", "{}"),
        ],
    );
    let (run, output) = check_json("theme-in-app", &app);

    assert_eq!(missing_settings(&output), ["layout/theme.liquid"]);
    assert_eq!(output.get("extensions"), None);
    let message = "its extensions weren't checked";
    assert!(run.stderr.contains(message), "{}", run.stderr);
}

#[test]
fn an_app_has_one_baseline() {
    let block = "extensions/a/blocks/a.liquid";
    let app = folder(
        "app-baseline",
        &[
            APP,
            ("extensions/a/shopify.extension.toml", THEME_TYPE),
            (block, BLOCK),
            ("extensions/b/shopify.extension.toml", THEME_TYPE),
        ],
    );
    let write = |path: &Path| {
        run(&mut command_for(
            "app-baseline",
            &["baseline", "write"],
            path,
        ))
    };

    assert_eq!(write(&app).code, Some(0));
    assert!(app.join(".themegate-baseline.json").is_file());
    let (_, output) = check_json("app-baseline", &app);
    assert_eq!(output["summary"]["baselined"], 1);

    // The same file in the other extension holds the same mistake.
    let other = "extensions/b/blocks/a.liquid";
    fs::create_dir_all(app.join(other).parent().unwrap()).unwrap();
    fs::copy(app.join(block), app.join(other)).unwrap();
    let (_, output) = check_json("app-baseline", &app);
    assert_eq!(missing_settings(&output), [other]);

    let refused = write(&app.join("extensions/a"));
    let message = "one baseline for all its extensions";
    assert!(refused.stderr.contains(message), "{}", refused.stderr);
    assert_eq!(refused.code, Some(2));
}

#[test]
fn an_error_in_a_toml_file_gives_the_line_and_never_quotes_it() {
    // A mistake after a value, in a value and in a name, and the same name twice.
    for line in [
        "client_id = \"secret\" secret",
        "client_id = secret",
        "secret client_id = 1",
        "name = \"secret\"",
    ] {
        let text = format!("name = \"Example\"\n\n{line}\n");
        let app = folder("toml-error", &[("shopify.app.toml", &text)]);
        let run = gate_check("toml-error", &app, &["--format", "json"]);

        assert!(
            run.stderr.contains("line 3 isn't valid TOML"),
            "{}",
            run.stderr
        );
        assert!(!run.stderr.contains("secret"), "{}", run.stderr);
        assert!(!run.stdout.contains("secret"), "{}", run.stdout);
        assert_eq!(run.code, Some(2));
    }
}

#[test]
fn a_file_with_a_byte_order_mark_is_read() {
    let text = "\u{feff}extension_directories = [\"other\"]\r\n";
    let app = folder(
        "toml-mark",
        &[
            ("shopify.app.toml", text),
            ("other/a/shopify.extension.toml", THEME_TYPE),
        ],
    );
    let (run, output) = check_json("toml-mark", &app);
    assert_eq!(output["extensions"][0]["path"], "other/a", "{}", run.stderr);
}

#[cfg(unix)]
#[test]
fn links_out_of_the_app_are_named_and_not_followed() {
    use std::os::unix::fs::symlink;

    let outside = folder("outside-app", &[("shopify.extension.toml", THEME_TYPE)]);
    let app = folder(
        "app-with-links",
        &[
            APP,
            ("extensions/a/shopify.extension.toml", THEME_TYPE),
            ("extensions/.git/shopify.extension.toml", THEME_TYPE),
        ],
    );
    // Back to a folder above it, which has to end too.
    symlink(&app, app.join("extensions/a/loop")).unwrap();
    let (run, output) = check_json("app-with-links", &app);
    assert_eq!(output["extensions"].as_array().unwrap().len(), 1);
    assert_eq!(run.code, Some(0), "{}", run.stderr);

    symlink(outside, app.join("extensions/linked")).unwrap();
    let (run, output) = check_json("app-with-links", &app);
    assert_eq!(output["extensions"].as_array().unwrap().len(), 1);
    assert_eq!(output["problems"][0]["path"], "extensions/linked");
    assert_eq!(run.code, Some(2));
}

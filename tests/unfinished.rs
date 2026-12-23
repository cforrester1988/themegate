//! Runs that can't do all of their job have to say so: code 2, and what went wrong.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::small_themes::{folder, theme};
use common::{CheckRun, command, run};
use serde_json::Value;

/// One mistake for a rule of Shopify's and one for our own check.
const BOTH: (&str, &str) = (
    "templates/page.liquid",
    "{{ 'a' | no_such_filter }}{{ settings.missing }}",
);

/// `gate check --format json` with a home folder of its own, and Shopify's object
/// list from `list`. A list that isn't there stands for a missing network.
fn check_with_list(home: &Path, list: &Path, theme: &Path) -> CheckRun {
    let mut command = command("unfinished", theme);
    set_home(&mut command, home);
    command.env("SHOPIFY_TLD_ROOT", list);
    run(command.args(["--format", "json"]))
}

fn set_home(command: &mut Command, home: &Path) {
    command
        .env("HOME", home)
        .env("XDG_CACHE_HOME", home.join("cache"));
}

/// The only problem of a run that has to have one, and every check that found something.
fn problem_and_checks(run: &CheckRun) -> (Value, Vec<String>) {
    let output: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(run.code, Some(2), "{}", run.stdout);
    assert_eq!(output["finished"], false);
    assert_eq!(output["problems"].as_array().unwrap().len(), 1, "{output}");
    let findings = output["findings"].as_array().unwrap();
    let checks = findings.iter().map(|finding| finding["check"].as_str());
    let checks = checks.map(|check| check.unwrap().to_string()).collect();
    (output["problems"][0].clone(), checks)
}

fn downloaded_list() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs")
}

#[test]
fn without_a_list_shopifys_findings_are_left_out() {
    let theme = theme("no-list", &[BOTH]);
    let home = folder("no-list-home", &[]);
    let run = check_with_list(&home, &home.join("missing"), &theme);

    let (problem, checks) = problem_and_checks(&run);
    assert_eq!(problem["code"], "no-object-list");
    let message = problem["message"].as_str().unwrap();
    assert!(message.contains("needs a network connection"), "{message}");
    assert_eq!(checks, ["UndefinedSetting"]);
}

#[test]
fn without_curl_there_is_no_list_either() {
    let theme = theme("no-curl", &[BOTH]);
    let home = folder("no-curl-home", &[]);
    let mut command = command("no-curl", &theme);
    set_home(&mut command, &home);
    // The library finds no program in an empty folder.
    command.env_remove("SHOPIFY_TLD_ROOT").env("PATH", &home);
    let run = run(command.args(["--format", "json"]));

    let (problem, checks) = problem_and_checks(&run);
    assert_eq!(problem["code"], "no-object-list");
    assert!(problem["message"].as_str().unwrap().contains("`curl`"));
    assert_eq!(checks, ["UndefinedSetting"]);
}

#[test]
fn a_saved_list_is_enough_without_a_network() {
    let theme = theme("saved-list", &[BOTH]);
    let home = folder("saved-list-home", &[]);
    let with_network = check_with_list(&home, &downloaded_list(), &theme);
    let without = check_with_list(&home, &home.join("missing"), &theme);

    assert!(with_network.stdout.contains("UnknownFilter"));
    assert_eq!(without.stdout, with_network.stdout);
    assert_eq!(without.code, Some(1), "{}", without.stderr);
}

#[test]
fn a_list_that_cannot_be_saved_gives_the_reason() {
    let theme = theme("no-place", &[BOTH]);
    // A file where the folder for the list should be.
    let home = folder("no-place-home", &[("cache", ""), ("Library", "")]);
    let run = check_with_list(&home, &downloaded_list(), &theme);

    let (problem, _) = problem_and_checks(&run);
    let message = problem["message"].as_str().unwrap();
    assert!(message.contains("permission to write to"), "{message}");
    assert!(
        message.contains("It failed with: Not a directory"),
        "{message}"
    );
}

/// The folder that the message says to remove.
fn folder_to_remove(problem: &Value) -> PathBuf {
    let message = problem["message"].as_str().unwrap();
    let (_, rest) = message.split_once("Remove the folder ").unwrap();
    PathBuf::from(rest.split_once(" and run gate again").unwrap().0)
}

/// The library takes such a copy for the newest one and downloads nothing.
#[test]
fn removing_the_named_folder_repairs_a_saved_list() {
    let theme = theme("hollow-list", &[BOTH]);
    let home = folder("hollow-list-home", &[]);
    check_with_list(&home, &downloaded_list(), &theme);
    // macOS keeps it in another place.
    let places = ["cache", "Library/Caches"].map(|caches| home.join(caches));
    let list = places.iter().find(|place| place.exists()).unwrap();
    let list = list.join("theme-liquid-docs-nodejs");
    for entry in fs::read_dir(&list).unwrap() {
        let file = entry.unwrap().path();
        if !file.ends_with("latest.json") {
            fs::remove_file(file).unwrap();
        }
    }

    let run = check_with_list(&home, &downloaded_list(), &theme);
    let (problem, _) = problem_and_checks(&run);
    assert_eq!(folder_to_remove(&problem), list);

    fs::remove_dir_all(list).unwrap();
    let run = check_with_list(&home, &downloaded_list(), &theme);
    assert_eq!(run.code, Some(1), "{}", run.stdout);
}

#[test]
fn a_damaged_list_counts_as_none() {
    let theme = theme("damaged-list", &[BOTH]);
    let whole_list = [
        ("data/latest.json", r#"{ "revision": "1" }"#),
        ("data/filters.json", r#"[{ "name": "upcase" }]"#),
        ("data/objects.json", r#"[{ "name": "product" }]"#),
        ("data/tags.json", r#"[{ "name": "if" }]"#),
        ("data/shopify_system_translations.json", r#"{ "a": "b" }"#),
        (
            "schemas/manifest_theme.json",
            r#"{ "schemas": [{ "uri": "section.json", "fileMatch": [] }] }"#,
        ),
        (
            "schemas/manifest_theme_app_extension.json",
            r#"{ "schemas": [] }"#,
        ),
        ("schemas/section.json", r#"{ "type": "object" }"#),
    ];
    let home = folder("damaged-list-home", &[]);
    let list = folder("damaged-list-files", &whole_list);
    let run = check_with_list(&home, &list, &theme);
    assert_eq!(run.code, Some(1), "{}", run.stdout);

    for (path, content) in [
        ("data/filters.json", "[]"),
        ("data/objects.json", "{}"),
        ("data/tags.json", "[{"),
        ("schemas/section.json", ""),
        ("schemas/manifest_theme.json", "{}"),
    ] {
        let home = folder("damaged-list-home", &[]);
        let list = folder(
            "damaged-list-files",
            &[&whole_list[..], &[(path, content)]].concat(),
        );
        let run = check_with_list(&home, &list, &theme);

        let (problem, checks) = problem_and_checks(&run);
        let message = problem["message"].as_str().unwrap();
        let (_, name) = path.split_once('/').unwrap();
        assert!(message.contains("is damaged"), "{message}");
        assert!(message.contains(name), "{path}: {message}");
        assert_eq!(checks, ["UndefinedSetting"]);
    }
}

/// Without the list, or with one in another form, nothing is known about any property.
#[test]
fn a_check_that_needs_the_list_does_not_run_without_it() {
    let files = [
        (".theme-check.yml", "UnknownProperty:\n  enabled: true\n"),
        (
            "templates/page.liquid",
            "{{ product.titel }}{{ settings.missing }}",
        ),
    ];
    let theme = theme("needs-list", &files);
    let other_form = r#"[{ "name": "product", "properties": "title" }]"#;
    let changed = folder("needs-list-changed", &[]);
    copy_list(&downloaded_list(), &changed);
    fs::write(changed.join("data/objects.json"), other_form).unwrap();

    for list in [changed.join("missing"), changed] {
        let home = folder("needs-list-home", &[]);
        let run = check_with_list(&home, &list, &theme);
        let (problem, checks) = problem_and_checks(&run);
        assert_eq!(problem["code"], "no-object-list");
        assert!(checks.contains(&"UndefinedSetting".to_string()));
        assert!(!run.stdout.contains("UnknownProperty"), "{}", run.stdout);
    }
}

fn copy_list(from: &Path, to: &Path) {
    for part in ["data", "schemas"] {
        fs::create_dir_all(to.join(part)).unwrap();
        for entry in fs::read_dir(from.join(part)).unwrap() {
            let file = entry.unwrap().path();
            if file.is_file() {
                fs::copy(&file, to.join(part).join(file.file_name().unwrap())).unwrap();
            }
        }
    }
}

/// Permissions exist only on these systems, and root may read everything.
#[cfg(unix)]
mod unreadable {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    const LOCKED: u32 = 0o000;

    fn set_mode(path: &Path, mode: u32) {
        fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
    }

    /// Runs with this file or folder locked. `name` is the test's own. Nothing when the lock doesn't work.
    fn check_with_locked(name: &str, files: &[(&str, &str)], locked: &str) -> Option<CheckRun> {
        let theme = theme(name, files);
        let locked = theme.join(locked);
        let usual_mode = fs::metadata(&locked).unwrap().permissions().mode();
        set_mode(&locked, LOCKED);
        let is_root = fs::read(&locked).is_ok() || fs::read_dir(&locked).is_ok();
        let run = run(command(name, &theme).args(["--format", "json"]));
        // Otherwise the next run couldn't clear the folder.
        set_mode(&locked, usual_mode);
        if is_root { None } else { Some(run) }
    }

    #[test]
    fn a_locked_file_or_folder_is_named_once() {
        let files = [
            BOTH,
            ("snippets/a.liquid", "a"),
            ("vendor/deep/b.json", "{}"),
        ];
        for (locked, checks_left) in [
            // Our checks need every Liquid file, so they don't run without one.
            ("snippets/a.liquid", vec!["UnknownFilter"]),
            ("snippets", vec!["UnknownFilter"]),
            (
                "templates/index.json",
                vec!["UndefinedSetting", "UnknownFilter"],
            ),
            ("vendor/deep", vec!["UndefinedSetting", "UnknownFilter"]),
            // Our check can't tell which settings there are.
            ("config/settings_schema.json", vec!["UnknownFilter"]),
        ] {
            let Some(run) = check_with_locked("locked", &files, locked) else {
                return;
            };
            let (problem, mut checks) = problem_and_checks(&run);
            checks.retain(|check| check != "OrphanedSnippet");
            checks.sort();
            assert_eq!(problem["code"], "unreadable-file");
            assert_eq!(problem["path"], locked);
            assert_eq!(checks, checks_left, "{locked}");
        }
    }

    #[test]
    fn a_locked_theme_is_not_called_something_else() {
        // Nothing at all can be read, and then only the names in the folder.
        for mode in [0o000, 0o444] {
            let theme = theme("locked-theme", &[]);
            set_mode(&theme, mode);
            let is_root = fs::metadata(theme.join("config")).is_ok();
            let run = run(command("locked-theme", &theme).args(["--format", "json"]));
            set_mode(&theme, 0o755);
            if is_root {
                return;
            }
            let (problem, _) = problem_and_checks(&run);
            assert_eq!(problem["code"], "unreadable-file");
            assert_eq!(problem["path"], ".");
            let message = problem["message"].as_str().unwrap();
            assert!(message.contains("Permission denied"), "{message}");
        }
    }

    /// The names in such a folder can be listed, but nothing in it can be opened.
    #[test]
    fn a_folder_inside_a_half_locked_one_is_found() {
        let theme = theme("half-locked", &[("vendor/deep/a.json", "{}")]);
        set_mode(&theme.join("vendor"), 0o444);
        let is_root = theme.join("vendor/deep/a.json").exists();
        let run = run(command("half-locked", &theme).args(["--format", "json"]));
        set_mode(&theme.join("vendor"), 0o755);
        if !is_root {
            let (problem, _) = problem_and_checks(&run);
            assert_eq!(problem["path"], "vendor/deep");
        }
    }

    /// The library doesn't look into the folders of a linked folder either.
    #[test]
    fn a_folder_inside_a_linked_one_is_left_out() {
        let elsewhere = folder("linked-elsewhere", &[("sub/a.liquid", "a")]);
        let theme = theme("linked", &[]);
        std::os::unix::fs::symlink(elsewhere, theme.join("linked")).unwrap();
        let run = common::gate_check("linked", &theme, &[]);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
    }

    /// Such a pattern matches the folder, but Shopify's library compares it with files.
    #[test]
    fn a_pattern_for_the_folder_alone_ignores_no_file() {
        let files = [("vendor/a.json", "{}"), ("vendor/deep/a.json", "{}")];
        for (pattern, code) in [
            ("vendor", 2),
            ("vendor/", 2),
            ("vendor/*.json", 2),
            ("vendor/*/*", 2),
            ("vendor/*", 0),
            ("/vendor/*", 0),
            ("vendor/**", 0),
        ] {
            let config = format!("ignore:\n  - '{pattern}'\n");
            let files = [&files[..], &[(".theme-check.yml", &config)]].concat();
            if let Some(run) = check_with_locked("locked-pattern", &files, "vendor") {
                assert_eq!(run.code, Some(code), "{pattern}: {}", run.stderr);
            }
        }
    }

    #[test]
    fn an_ignored_one_does_not_matter() {
        let files = [
            (".theme-check.yml", "ignore:\n  - vendor/*\n  - '*.json'\n"),
            ("vendor/deep/b.liquid", "b"),
        ];
        for locked in [
            "vendor/deep/b.liquid",
            "vendor/deep",
            "vendor",
            "templates/index.json",
        ] {
            if let Some(run) = check_with_locked("locked-ignored", &files, locked) {
                assert_eq!(run.code, Some(0), "{locked}: {}", run.stderr);
            }
        }
    }
}

/// The library changes some of these on the way to its list of files.
#[test]
fn unusual_file_names_are_not_taken_for_unread_files() {
    let names = [
        "a b", "a%20b", "a%25b", "a#b", "a?b", "a&b", "é", "e\u{301}", "🙂", "[a]", "a:b", "a\\b",
    ];
    let paths = names.map(|name| format!("snippets/{name}.liquid"));
    let files: Vec<(&str, &str)> = paths.iter().map(|path| (path.as_str(), "")).collect();
    let run = common::gate_check("names", &theme("names", &files), &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}

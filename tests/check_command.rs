//! Runs `gate check` on small themes made here: what it prints and how it ends.

mod common;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use common::{command, gate_check};

/// The least that counts as a theme. Shopify's rules find nothing in it.
const CLEAN_THEME: [(&str, &str); 3] = [
    ("config/settings_schema.json", "[]"),
    (
        "layout/theme.liquid",
        "{{ content_for_header }}\n{{ content_for_layout }}\n",
    ),
    ("templates/index.json", r#"{ "sections": {}, "order": [] }"#),
];
const WARNING: (&str, &str) = ("templates/page.liquid", "{{ nothing }}\n");
const ERROR: (&str, &str) = ("templates/cart.liquid", "{{ 'a' | no_such_filter }}\n");

/// Writes an empty folder with these files. `name` is the test's own.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("themes")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    for (path, text) in files {
        let file = folder.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    folder
}

fn theme(name: &str, extra_files: &[(&str, &str)]) -> PathBuf {
    folder(name, &[&CLEAN_THEME, extra_files].concat())
}

#[test]
fn a_clean_theme_ends_with_0() {
    let run = gate_check("clean", &theme("clean", &[]), &[]);

    assert_eq!(
        run.stdout,
        "Checked 3 files: 0 errors, 0 warnings, 0 infos\n"
    );
    assert_eq!(run.code, Some(0));
}

#[test]
fn warnings_fail_only_at_their_own_level() {
    let theme = theme("warning", &[WARNING]);

    let run = gate_check("warning", &theme, &[]);
    assert!(run.stdout.contains("1 warning,"), "{}", run.stdout);
    assert_eq!(run.code, Some(0));

    let run = gate_check("warning", &theme, &["--fail-level", "warning"]);
    assert_eq!(run.code, Some(1));
}

#[test]
fn an_error_ends_with_1() {
    let run = gate_check("error", &theme("error", &[WARNING, ERROR]), &[]);

    assert!(run.stdout.contains("1 error,"), "{}", run.stdout);
    assert_eq!(run.code, Some(1));
}

#[test]
fn columns_after_accents_and_emoji_are_those_of_vs_code() {
    let page = (
        "templates/page.liquid",
        "<p>\n  Café {{ first }} 🙂 {{ second }}\n</p>\n",
    );
    let run = gate_check("accents", &theme("accents", &[page]), &[]);

    let expected = "\
templates/page.liquid:2:11: warning[UndefinedObject]: Unknown object 'first' used.
  |
2 |   Café {{ first }} 🙂 {{ second }}
  |           ^^^^^

templates/page.liquid:2:26: warning[UndefinedObject]: Unknown object 'second' used.
  |
2 |   Café {{ first }} 🙂 {{ second }}
  |                          ^^^^^^

Checked 4 files: 0 errors, 2 warnings, 0 infos
";
    assert_eq!(run.stdout, expected);
}

#[test]
fn a_folder_that_is_no_theme_ends_with_2() {
    let missing = folder("missing", &[]).join("not-there");
    let empty = folder("empty", &[]);
    let app = folder("app", &[("shopify.app.staging.toml", "")]);
    let config = (".theme-check.yml", "root: ./extensions\n");
    let app_file = ("shopify.app.toml", "");
    let app_with_root = folder("app-with-root", &[config, app_file]);

    for (place, message) in [
        (missing, "There's no folder at"),
        (
            empty,
            "a theme has the folders config, layout and templates",
        ),
        (app, "apps aren't supported yet"),
        (app_with_root, "apps aren't supported yet"),
    ] {
        let run = gate_check("no-theme", &place, &[]);
        assert!(run.stderr.contains(message), "{}", run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.code, Some(2));
    }
}

#[test]
fn extends_and_ignore_are_followed() {
    let config = (
        ".theme-check.yml",
        "extends: ./base.yml\nignore:\n  - templates/cart.liquid\n",
    );
    let base = (
        "base.yml",
        "extends: theme-check:recommended\nUndefinedObject:\n  severity: error\n",
    );
    let theme = theme("extends", &[config, base, WARNING, ERROR]);
    let run = gate_check("extends", &theme, &[]);

    // The error's file is ignored, and the warning is made an error.
    assert!(
        run.stdout
            .contains("page.liquid:1:4: error[UndefinedObject]"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("1 error,"), "{}", run.stdout);
    assert_eq!(run.code, Some(1));
}

#[test]
fn root_in_the_config_says_where_the_theme_is() {
    let theme_files = [
        ("dist/config/settings_schema.json", "[]"),
        (
            "dist/layout/theme.liquid",
            "{{ content_for_header }}{{ content_for_layout }}",
        ),
        ("dist/templates/page.liquid", "{{ nothing }}"),
    ];
    let in_the_config = vec![(".theme-check.yml", "root: ./dist\n")];
    let in_a_file_it_extends = vec![
        (
            ".theme-check.yml",
            "extends: [theme-check:recommended, ./base.yml]\n",
        ),
        ("base.yml", "root: ./dist\n"),
    ];
    for config in [in_the_config, in_a_file_it_extends] {
        let files = [config, theme_files.to_vec()].concat();
        let run = gate_check("root", &folder("root", &files), &[]);

        // Paths are relative to the theme's root.
        assert!(
            run.stdout.starts_with("templates/page.liquid:1:4: warning"),
            "{}{}",
            run.stdout,
            run.stderr
        );
    }
}

#[test]
fn a_config_that_cannot_be_used_ends_with_2() {
    for (config, reason) in [
        ("ignore: [\n", "line 2"),
        ("ignore:\n  - *.liquid\n", "in quotes? '*.liquid'"),
        ("root: /dist\n", "can only be relative"),
        (
            "\u{feff}UndefinedObject:\n  enabled: false\n",
            "byte order mark",
        ),
        ("UndefinedObject: true\n", "UndefinedObject"),
        ("extends: ./missing.yml\n", "missing.yml"),
    ] {
        let theme = theme("bad-config", &[(".theme-check.yml", config)]);
        let run = gate_check("bad-config", &theme, &[]);

        assert!(run.stderr.contains(".theme-check.yml"), "{}", run.stderr);
        assert!(run.stderr.contains(reason), "{}", run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.code, Some(2));
    }
}

#[test]
fn require_gives_a_warning() {
    let config = (".theme-check.yml", "require: ./my-check.js\n");
    let run = gate_check("require", &theme("require", &[config]), &[]);

    let message = "Warning: .theme-check.yml loads custom checks";
    assert!(run.stderr.contains(message), "{}", run.stderr);
    assert_eq!(run.code, Some(0));
}

/// The end of a pipe that nobody reads, as `gate check | head` leaves it.
fn closed_pipe() -> io::PipeWriter {
    let (_reader, writer) = io::pipe().unwrap();
    writer
}

#[test]
fn a_closed_output_ends_quietly_with_the_usual_code() {
    let theme = theme("closed-stdout", &[ERROR]);
    let output = command("closed-stdout", &theme)
        .stdout(closed_pipe())
        .output()
        .unwrap();

    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_message_nobody_reads_keeps_code_2() {
    let empty = folder("closed-stderr", &[]);
    let output = command("closed-stderr", &empty)
        .stderr(closed_pipe())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

/// Shopify's library prints a note about `require`, and panics when it can't.
/// That's a crash inside the library that a test can bring about.
#[test]
fn a_crash_in_the_library_ends_with_2() {
    let config = (".theme-check.yml", "require: ./my-check.js\n");
    let output = command("crash", &theme("crash", &[config]))
        .stderr(closed_pipe())
        .output()
        .unwrap();

    assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
    assert_eq!(output.status.code(), Some(2));
}

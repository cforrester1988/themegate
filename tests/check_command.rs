//! Runs `gate check` on small themes made here: what it prints and how it ends.

mod common;

use std::io;
#[cfg(target_os = "linux")]
use std::process::Command;

#[cfg(target_os = "linux")]
use common::run;
use common::small_themes::{folder, theme};
use common::{command, gate_check};

const WARNING: (&str, &str) = ("templates/page.liquid", "{{ nothing }}\n");
const ERROR: (&str, &str) = ("templates/cart.liquid", "{{ 'a' | no_such_filter }}\n");

#[test]
fn a_clean_theme_ends_with_0() {
    // All of it, so that this fails when another check is on by default.
    let run = gate_check("clean", &theme("clean", &[]), &[]);

    assert_eq!(
        run.stdout,
        "Checked 3 files: 0 errors, 0 warnings, 0 infos\n\
         UndefinedSetting, settings reads: 0 checked, 0 not checked\n"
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
UndefinedSetting, settings reads: 0 checked, 0 not checked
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
        ("ignore:\n", "a setting without a value"),
        ("ignore: 5\n", "one of the wrong kind"),
        ("ignore:\n  -\n", "a setting without a value"),
        ("# Nothing yet\n", "nothing but comments"),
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

/// As a page builder writes it. When every finding held a copy of its line, these took
/// more than 2 GB.
#[cfg(target_os = "linux")]
#[test]
fn many_findings_in_one_long_line_need_little_memory() {
    let line = "<img src=\"a.png\">".repeat(1_000) + &"word ".repeat(200_000);
    let theme = theme("long-line", &[("templates/page.liquid", &line)]);
    let gate = command("long-line", &theme);

    // macOS has no such limit. It's in kilobytes, and counts what is reserved but not used.
    let mut limited = Command::new("sh");
    limited
        .args(["-c", "ulimit -v 1500000 && exec \"$0\" \"$@\""])
        .arg(gate.get_program())
        .args(gate.get_args())
        // The only format that doesn't read each line again, which is slow in a test build.
        .args(["--format", "github"]);
    for (name, value) in gate.get_envs() {
        limited.env(name, value.unwrap());
    }
    let run = run(&mut limited);

    let findings = run.stdout.matches("title=ImgWidthAndHeight").count();
    assert_eq!(findings, 1_000, "{}", run.stderr);
}

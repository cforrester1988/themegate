//! `gate baseline write`, and what `gate check` leaves out because of it.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use common::read_only::in_read_only;
use common::small_themes::{folder, theme};
use common::{CheckRun, command_for, gate_check, run};
use serde_json::Value;

const FILE: &str = ".themegate-baseline.json";
const PAGE: &str = "templates/page.liquid";
/// Two findings that are alike in everything but their line of code.
const TWO_MISTAKES: &str = "<p>{{ nothing }}</p>\n<b>{{ nothing }}</b>\n";

fn write(theme: &Path, options: &[&str]) -> CheckRun {
    let name = theme.file_name().unwrap().to_str().unwrap();
    run(command_for(name, &["baseline", "write"], theme).args(options))
}

/// `gate check` as JSON, with warnings counted as failures.
fn check(theme: &Path, options: &[&str]) -> (Option<i32>, Value) {
    let name = theme.file_name().unwrap().to_str().unwrap();
    let json = ["--format", "json", "--fail-level", "warning"];
    let run = gate_check(name, theme, &[&json, options].concat());
    (run.code, serde_json::from_str(&run.stdout).unwrap())
}

/// A theme with this page, whose findings are all accepted.
fn accepted(name: &str, page: &str) -> PathBuf {
    let theme = theme(name, &[(PAGE, page)]);
    let run = write(&theme, &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(check(&theme, &[]).0, Some(0));
    theme
}

fn change_page(theme: &Path, page: &str) {
    fs::write(theme.join(PAGE), page).unwrap();
}

fn baseline(theme: &Path) -> String {
    fs::read_to_string(theme.join(FILE)).unwrap()
}

/// The line of each finding, and whether it's ambiguous.
fn lines(output: &Value) -> Vec<(u64, bool)> {
    let findings = output["findings"].as_array().unwrap().iter();
    findings
        .map(|finding| {
            let line = finding["start"]["line"].as_u64().unwrap();
            (line, finding["ambiguous"].as_bool().unwrap())
        })
        .collect()
}

fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Every Liquid file of a real theme gets 20 lines at the top. Rules that Horizon
/// doesn't set off are in the tests on small themes.
#[test]
fn horizon_starts_clean_and_stays_clean_when_code_moves() {
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let theme = folder("baseline-horizon", &[]);
    copy_folder(&original.join("horizon"), &theme);

    let run = write(&theme, &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let count = baseline(&theme).matches("\"count\":").count();
    assert!(count > 20, "{count}");
    let run = gate_check("baseline-horizon", &theme, &[]);
    assert!(run.stdout.starts_with("Checked "), "{}", run.stdout);
    assert!(run.stdout.contains(" accepted findings left out\n"));
    assert_eq!(run.code, Some(0));

    for folder in ["blocks", "layout", "sections", "snippets"] {
        for file in fs::read_dir(theme.join(folder)).unwrap() {
            let file = file.unwrap().path();
            let text = fs::read_to_string(&file).unwrap();
            fs::write(&file, "\n".repeat(20) + &text).unwrap();
        }
    }
    let output = check(&theme, &[]).1;
    assert_eq!(output["findings"], Value::Array(Vec::new()));
    assert_eq!(output["summary"]["staleBaseline"], 0);
}

#[test]
fn no_baseline_shows_everything_with_the_same_fingerprints() {
    let theme = theme("no-baseline", &[(PAGE, TWO_MISTAKES)]);
    let before = check(&theme, &[]);
    assert_eq!(write(&theme, &[]).code, Some(0));
    assert_eq!(check(&theme, &["--no-baseline"]), before);

    change_page(&theme, &format!("\n\n{TWO_MISTAKES}"));
    let moved = check(&theme, &["--no-baseline"]).1;
    assert_eq!(lines(&moved), [(3, false), (4, false)]);
    let first = &before.1["findings"][0]["fingerprint"];
    assert_eq!(&moved["findings"][0]["fingerprint"], first);
    assert_ne!(&moved["findings"][1]["fingerprint"], first);
}

#[test]
fn a_finding_comes_back_only_when_its_own_line_changes() {
    let theme = accepted("edited-line", TWO_MISTAKES);

    change_page(
        &theme,
        "<i></i>\n\t  <p>{{ nothing }}</p>  \r\n<b>{{ nothing }}</b>",
    );
    assert_eq!(check(&theme, &[]).0, Some(0));

    change_page(
        &theme,
        "<p>{{ nothing }}</p>\n<b class=\"a\">{{ nothing }}</b>\n",
    );
    let (code, output) = check(&theme, &[]);
    assert_eq!((code, lines(&output)), (Some(1), vec![(2, false)]));
    assert_eq!(output["summary"]["baselined"], 1);
    assert_eq!(output["summary"]["staleBaseline"], 1);
}

#[test]
fn all_copies_of_an_accepted_line_are_shown_as_ambiguous() {
    let theme = accepted("second-copy", TWO_MISTAKES);
    change_page(
        &theme,
        "<p>{{ nothing }}</p>\n<b>{{ nothing }}</b>\n<p>{{ nothing }}</p>\n",
    );

    let (code, output) = check(&theme, &[]);
    assert_eq!(code, Some(1));
    assert_eq!(lines(&output), [(1, true), (3, true)]);
    assert_eq!(output["summary"]["baselined"], 1);
    for format in ["text", "github"] {
        let run = gate_check("second-copy", &theme, &["--format", format]);
        let note = "The baseline accepts some findings like this one";
        assert_eq!(run.stdout.matches(note).count(), 2, "{}", run.stdout);
    }

    let run = write(&theme, &[]);
    assert_eq!(run.code, Some(1), "{}", run.stdout);
    let run = write(&theme, &["--accept-new"]);
    let summary = "Accepted findings: 3 (1 added, 0 taken out)";
    assert!(run.stdout.contains(summary), "{}", run.stdout);
    assert_eq!(check(&theme, &[]).0, Some(0));
}

#[test]
fn a_fixed_finding_makes_no_room_for_a_new_one() {
    let theme = accepted("fixed-one", TWO_MISTAKES);
    for (page, line) in [
        // The same check in the same file.
        (
            "<p></p>\n<b>{{ nothing }}</b>\n<i>{{ nothing }}</i>\n",
            (3, false),
        ),
        // The same line, with another mistake in it.
        ("<p>{{ other }}</p>\n<b>{{ nothing }}</b>\n", (1, false)),
    ] {
        change_page(&theme, page);
        let (code, output) = check(&theme, &[]);
        assert_eq!((code, lines(&output)), (Some(1), vec![line]), "{page}");
    }
}

/// The line stays the same here, and only the message tells the two mistakes apart.
#[test]
fn a_new_mistake_on_an_accepted_line_is_shown() {
    let used = "{% assign other = 1 %}\n<p>{{ nothing }}{{ other }}</p>\n";
    let theme = accepted("same-line", used);
    change_page(
        &theme,
        "{% assign nothing = 1 %}\n<p>{{ nothing }}{{ other }}</p>\n",
    );

    let (code, output) = check(&theme, &[]);
    assert_eq!((code, lines(&output)), (Some(1), vec![(2, false)]));
    let message = output["findings"][0]["message"].as_str().unwrap();
    assert!(message.contains("'other'"), "{message}");
}

#[test]
fn write_takes_out_what_is_fixed_and_adds_only_when_told() {
    let theme = accepted("update", TWO_MISTAKES);
    let both = baseline(&theme);

    change_page(&theme, "<b>{{ nothing }}</b>\n");
    let run = gate_check("update", &theme, &["--fail-level", "warning"]);
    let stale = "Baseline: 1 accepted finding not found any more.";
    assert!(run.stdout.contains(stale), "{}", run.stdout);
    assert_eq!(run.code, Some(0));
    assert_eq!(baseline(&theme), both);

    assert_eq!(write(&theme, &[]).code, Some(0));
    let one = baseline(&theme);
    let removed: Vec<&str> = both.lines().filter(|line| !one.contains(line)).collect();
    assert_eq!(removed.len(), 1, "{one}");

    change_page(&theme, TWO_MISTAKES);
    let run = write(&theme, &[]);
    assert_eq!(run.code, Some(1));
    assert!(run.stderr.contains("--accept-new"), "{}", run.stderr);
    assert!(
        run.stdout.starts_with("templates/page.liquid:1:7: "),
        "{}",
        run.stdout
    );
    assert_eq!(baseline(&theme), one);

    assert_eq!(write(&theme, &["--accept-new"]).code, Some(0));
    assert_eq!(baseline(&theme), both);
}

#[test]
fn an_unfinished_run_writes_nothing_and_says_so() {
    let theme = accepted("unfinished-baseline", TWO_MISTAKES);
    let before = baseline(&theme);
    let broken_schema = "{% schema %}{ \"name\": \"Price\", }}{% endschema %}\n";
    fs::create_dir(theme.join("sections")).unwrap();
    fs::write(theme.join("sections/price.liquid"), broken_schema).unwrap();
    change_page(&theme, "<p>{{ nothing }}</p>\n");

    for options in [&[] as &[&str], &["--accept-new"]] {
        let run = write(&theme, options);
        assert_eq!(run.code, Some(2));
        assert!(
            run.stderr.contains("wasn't written, because"),
            "{}",
            run.stderr
        );
        assert_eq!(baseline(&theme), before);
    }
    let (code, output) = check(&theme, &[]);
    assert_eq!(code, Some(2));
    assert_eq!(output["summary"]["baselined"], 1);
    // The other one can be in what wasn't looked at.
    assert_eq!(output["summary"]["staleBaseline"], Value::Null);
}

#[test]
fn a_broken_baseline_is_never_taken_for_an_empty_one() {
    let theme = accepted("broken-baseline", TWO_MISTAKES);
    let good = baseline(&theme);
    let conflict = format!("<<<<<<< HEAD\n{good}");
    let newer = r#"{ "version": 2, "accepted": {} }"#;
    let negative = good.replace("\"count\":1", "\"count\":-1");
    for (text, reason) in [
        ("", "The reason: EOF while parsing"),
        ("[]", "invalid"),
        (conflict.as_str(), "expected value"),
        (newer, "format version 2"),
        (negative.as_str(), "invalid value"),
    ] {
        fs::write(theme.join(FILE), text).unwrap();

        let (code, output) = check(&theme, &[]);
        assert_eq!(code, Some(2), "{text}");
        let problem = &output["problems"][0];
        assert_eq!(problem["code"], "bad-baseline");
        let message = problem["message"].as_str().unwrap();
        assert!(message.contains(reason), "{message}");
        assert!(message.contains("run `gate baseline write`"), "{message}");
        // Nobody knows which are accepted, so all are shown.
        assert_eq!(lines(&output).len(), 2);

        let run = write(&theme, &["--accept-new"]);
        assert_eq!(run.code, Some(2));
        assert!(run.stderr.contains(reason), "{}", run.stderr);
        assert_eq!(baseline(&theme), text);
        assert_eq!(check(&theme, &["--no-baseline"]).0, Some(1));
    }
}

#[test]
fn the_same_entry_twice_accepts_no_more_than_once() {
    let theme = accepted("merged-twice", "<p>{{ nothing }}</p>\n");
    let text = baseline(&theme);
    let entry = text.lines().find(|line| line.contains("count")).unwrap();
    let twice = text.replace(entry, &format!("{entry},\n{entry}"));
    fs::write(theme.join(FILE), twice).unwrap();
    assert_eq!(check(&theme, &[]).0, Some(0));

    change_page(&theme, "<p>{{ nothing }}</p>\n<p>{{ nothing }}</p>\n");
    assert_eq!(lines(&check(&theme, &[]).1).len(), 2);
}

/// No rule looks at the rest of a file that the parser can't read, so accepting
/// the finding about it would hide every other mistake in there.
#[test]
fn a_finding_that_hides_others_is_never_accepted() {
    let config = "UndefinedSetting:\n  enabled: false\nUnknownProperty:\n  enabled: false\n";
    let own_checks_off = (".theme-check.yml", config);
    for (path, broken, check_name) in [
        (PAGE, "{% if a %}{{ nothing }}", "LiquidHTMLSyntaxError"),
        ("locales/de.json", "{ \"a\": ", "ValidJSON"),
        (
            "sections/a.liquid",
            "{% schema %}{ \"name\": {% endschema %}",
            "ValidSchema",
        ),
    ] {
        let theme = theme("hiding", &[own_checks_off, (path, broken)]);
        let run = write(&theme, &["--accept-new"]);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        assert!(run.stdout.contains("Not accepted, because"), "{path}");

        let (code, output) = check(&theme, &[]);
        assert_eq!(code, Some(1), "{path}");
        let findings = output["findings"].as_array().unwrap();
        assert!(
            findings.iter().any(|found| found["check"] == check_name),
            "{output}"
        );
    }

    // The parser gets past this one, so it can be accepted like any other.
    accepted(
        "not-hiding",
        "{% if 1 == 1 foobar %}a{% endif %}{{ nothing }}\n",
    );
}

/// The parser stops at a mistake, and what was accepted behind it, or in a file that
/// needs this one, isn't found then. It isn't gone either.
#[test]
fn nothing_is_taken_out_while_a_file_is_broken() {
    let rule_off = (
        ".theme-check.yml",
        "LiquidHTMLSyntaxError:\n  enabled: false\n",
    );
    let snippet = "{% doc %}\n  @param {string} [a]\n{% enddoc %}\n{{ a }}\n";
    let files = [
        rule_off,
        (PAGE, "{{ nothing }}{% render 'card', wrong: 1 %}\n"),
        // Without this, the snippet would seem unused while the page is broken.
        (
            "layout/theme.liquid",
            "{{ content_for_header }}{{ content_for_layout }}{% render 'card' %}",
        ),
        ("snippets/card.liquid", snippet),
        ("locales/en.default.json", "{ \"a\": \"A\" }"),
        ("locales/de.json", "{ \"b\": \"B\" }"),
    ];
    let theme = theme("half-seen", &files);
    assert_eq!(write(&theme, &[]).code, Some(0));
    let before = baseline(&theme);
    assert_eq!(before.matches("codeHash").count(), 5, "{before}");

    for (path, broken) in [
        (PAGE, "{{ nothing }}{% if a %}"),
        ("snippets/card.liquid", "{% if a %}"),
        ("locales/en.default.json", ""),
    ] {
        let file = theme.join(path);
        let good = fs::read_to_string(&file).unwrap();
        fs::write(&file, broken).unwrap();

        let output = check(&theme, &[]).1;
        assert_ne!(output["summary"]["baselined"], 5, "{path}");
        assert_eq!(output["summary"]["staleBaseline"], Value::Null, "{path}");
        let run = write(&theme, &[]);
        assert_eq!(run.code, Some(0), "{path}: {}", run.stderr);
        assert!(run.stdout.contains("(0 added, 0 taken out)"), "{path}");
        assert!(
            run.stdout.contains(&format!("fixed:\n  {path}\n")),
            "{}",
            run.stdout
        );
        assert_eq!(baseline(&theme), before);

        fs::write(&file, good).unwrap();
        assert_eq!(check(&theme, &[]).1["summary"]["staleBaseline"], 0);
    }
}

/// The first line of each of these is the same in the old and the new mistake.
#[test]
fn a_new_mistake_differs_in_any_of_its_lines() {
    // The first also reports the images. The second doesn't finish when an ID is missing.
    let rules_off = (
        ".theme-check.yml",
        "RemoteAsset:\n  enabled: false\nUndefinedSetting:\n  enabled: false\n",
    );
    let img = |class: &str, size: &str| format!("<img\n  class=\"{class}\"\n  src=\"a\"{size}>\n");
    let script = |name: &str, how: &str| format!("<script\n  src=\"{name}.js\"{how}></script>\n");
    let render = |title: &str, needed: &str| {
        format!("{{% render 'card',\n  title: '{title}'{needed}\n%}}\n")
    };
    let setting = |label: &str, id: &str| {
        format!("    {{\n      \"type\": \"text\",\n      \"label\": \"{label}\"{id}\n    }}")
    };
    let schema = |one: String, two: String| {
        format!(
            "{{% schema %}}\n{{ \"name\": \"A\", \"settings\": [\n{one},\n{two}\n] }}\n{{% endschema %}}\n"
        )
    };
    let size = " width=\"1\" height=\"1\"";
    let snippet = "{% doc %}\n  @param {string} title\n  @param {string} needed\n{% enddoc %}\n{{ title }}{{ needed }}\n";

    for (path, old, new) in [
        (
            PAGE,
            img("one", "") + &img("two", size),
            img("one", size) + &img("two", size) + &img("three", ""),
        ),
        (PAGE, img("one", ""), img("other", "")),
        (
            PAGE,
            script("one", ""),
            script("one", " defer") + &script("two", ""),
        ),
        (
            PAGE,
            render("one", ""),
            render("one", ", needed: 'a'") + &render("two", ""),
        ),
        (
            "sections/a.liquid",
            schema(setting("One", ""), setting("Two", ", \"id\": \"two\"")),
            schema(setting("One", ", \"id\": \"one\""), setting("Two", "")),
        ),
    ] {
        let files = [rules_off, ("snippets/card.liquid", snippet), (path, &old)];
        let theme = theme("all-lines", &files);
        let run = write(&theme, &[]);
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        assert_eq!(check(&theme, &["--no-baseline"]).0, Some(1), "{old}");

        fs::write(theme.join(path), &new).unwrap();
        let (code, output) = check(&theme, &[]);
        assert_eq!(code, Some(1), "{new}");
        assert_eq!(lines(&output).len(), 1, "{output}");
        assert_eq!(output["summary"]["staleBaseline"], 1);
    }
}

/// One finding for each rule that marks code which isn't the mistake.
#[test]
fn an_edit_elsewhere_brings_nothing_back() {
    let config = "MaxFileSize:\n  enabled: true\n\
        AppBlockMissingSchema:\n  enabled: true\n  severity: error\n\
        LiquidComplexity:\n  enabled: true\n  maxComplexity: 1\n";
    let long = format!("<p>one</p>\n{}", "<p>text</p>\n".repeat(25_000));
    let moved = format!("<p>two</p>\n{}", "<p>text</p>\n".repeat(25_000));
    let texts = "{ \"cart\": { \"title\": \"a\", \"note\": \"b\" }, \"x\": \"x\" }";
    let edits = [
        ("sections/long.liquid", long.as_str(), moved.as_str()),
        ("blocks/app.liquid", "<p>one</p>\n", "<p>two</p>\n"),
        ("snippets/alone.liquid", "<p>one</p>\n", "<p>two</p>\n"),
        (
            "layout/theme.liquid",
            "<p>one</p>\n",
            "<i></i>\n<p>two</p>\n",
        ),
        (
            "sections/a.liquid",
            "{% if a %}a{% endif %}\n",
            "\n<p>two</p>{% if b %}a{% endif %}\n",
        ),
        (
            "locales/de.json",
            "{ \"x\": \"x\" }",
            "{ \"x\": \"x\",\n\"cart\": { \"title\": \"a\" } }",
        ),
    ];
    let mut files = vec![
        (".theme-check.yml", config),
        ("locales/en.default.json", texts),
    ];
    files.extend(edits.map(|(path, old, _)| (path, old)));
    let theme = theme("no-place", &files);
    let everything = check(&theme, &["--no-baseline"]).1.to_string();
    for rule in [
        "AppBlockMissingSchema",
        "LiquidComplexity",
        "MatchingTranslations",
        "MaxFileSize",
        "OrphanedSnippet",
        "RequiredLayoutThemeObject",
    ] {
        assert!(everything.contains(rule), "{rule}");
    }
    assert_eq!(write(&theme, &[]).code, Some(0));

    for (path, _, new) in edits {
        fs::write(theme.join(path), new).unwrap();
    }
    let output = check(&theme, &[]).1;
    let checks: Vec<&Value> = output["findings"].as_array().unwrap().iter().collect();
    assert!(
        checks
            .iter()
            .all(|found| found["check"] == "UndefinedObject"),
        "{output}"
    );
}

#[test]
fn an_accepted_syntax_error_is_still_named_when_it_leaves_reads_unchecked() {
    let theme = accepted("accepted-syntax", "{% if settings.a = = 1 %}a{% endif %}\n");
    let output = check(&theme, &[]).1;
    let unchecked = &output["unchecked"]["UndefinedSetting"];
    assert_eq!(unchecked["count"], 1);
    assert_eq!(unchecked["unreadCode"][0]["path"], PAGE);
}

#[test]
fn runs_that_write_at_the_same_time_all_succeed() {
    let theme = accepted("same-time", TWO_MISTAKES);
    let mut runs = Vec::new();
    for _ in 0..8 {
        let mut command = command_for("same-time", &["baseline", "write"], &theme);
        runs.push(command.stdout(Stdio::null()).spawn().unwrap());
    }
    for mut run in runs {
        assert_eq!(run.wait().unwrap().code(), Some(0));
    }
    assert_eq!(check(&theme, &[]).0, Some(0));
}

#[cfg(unix)]
#[test]
fn a_linked_baseline_stays_a_link() {
    let theme = theme("linked", &[(PAGE, TWO_MISTAKES), ("shared.json", "")]);
    let shared = theme.join("shared.json");
    fs::remove_file(&shared).unwrap();
    std::os::unix::fs::symlink("shared.json", theme.join(FILE)).unwrap();

    // Without what it links to, it isn't known what was accepted.
    assert_eq!(check(&theme, &[]).0, Some(2));
    let run = write(&theme, &["--accept-new"]);
    assert_eq!(run.code, Some(2));
    assert!(run.stderr.contains("isn't there"), "{}", run.stderr);

    fs::write(&shared, r#"{ "version": 1, "findings": [] }"#).unwrap();
    assert_eq!(write(&theme, &["--accept-new"]).code, Some(0));
    assert!(theme.join(FILE).is_symlink());
    assert!(fs::read_to_string(&shared).unwrap().contains("codeHash"));
}

#[test]
fn a_failed_write_keeps_the_old_file() {
    let theme = accepted("read-only", TWO_MISTAKES);
    let before = baseline(&theme);
    change_page(&theme, "");
    let Some(run) = in_read_only(&theme, || write(&theme, &[])) else {
        return;
    };
    assert_eq!(run.code, Some(2));
    assert!(run.stderr.contains("Can't write"), "{}", run.stderr);
    assert_eq!(baseline(&theme), before);
}

/// The way out for an old theme with a schema that nobody can fix now.
#[test]
fn a_broken_schema_can_be_ignored_to_get_a_baseline() {
    let broken = ("sections/a.liquid", "{% schema %}{ \"a\": {% endschema %}");
    let theme = theme("ignored-schema", &[broken]);
    let run = write(&theme, &[]);
    assert_eq!(run.code, Some(2));
    assert!(run.stderr.contains("under `ignore`"), "{}", run.stderr);

    fs::write(
        theme.join(".theme-check.yml"),
        "ignore:\n  - sections/a.liquid\n",
    )
    .unwrap();
    assert_eq!(write(&theme, &[]).code, Some(0));
    assert_eq!(check(&theme, &[]).0, Some(0));
}

#[test]
fn the_file_is_beside_the_config_and_not_in_its_root() {
    let theme = folder(
        "baseline-root",
        &[
            (".theme-check.yml", "root: ./dist\n"),
            ("dist/config/settings_schema.json", "[]"),
            (
                "dist/layout/theme.liquid",
                "{{ content_for_header }}{{ content_for_layout }}",
            ),
            ("dist/templates/page.liquid", TWO_MISTAKES),
        ],
    );
    assert_eq!(write(&theme, &[]).code, Some(0));
    assert!(baseline(&theme).contains("\"path\":\"templates/page.liquid\""));
    assert_eq!(check(&theme, &[]).0, Some(0));
}

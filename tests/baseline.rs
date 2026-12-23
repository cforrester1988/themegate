//! `gate baseline write`, and what `gate check` leaves out because of it.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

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

#[test]
fn horizon_starts_clean_and_stays_clean_when_code_moves() {
    accept_then_move("horizon");
}

#[test]
fn dawn_starts_clean_and_stays_clean_when_code_moves() {
    accept_then_move("dawn");
}

/// Every Liquid file of a real theme gets 20 lines at the top, which tries all the
/// ways in which Shopify's rules name a place.
fn accept_then_move(name: &str) {
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let theme = folder(&format!("baseline-{name}"), &[]);
    copy_folder(&original.join(name), &theme);

    let run = write(&theme, &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let count = baseline(&theme).matches("\"count\":").count();
    assert!(count > 20, "{count}");
    let run = gate_check(&format!("baseline-{name}"), &theme, &[]);
    assert!(run.stdout.starts_with("Checked "), "{}", run.stdout);
    assert!(run.stdout.contains(" accepted findings left out\n"));
    assert_eq!(run.code, Some(0));

    for folder in ["blocks", "layout", "sections", "snippets"] {
        // Dawn has no blocks.
        let Ok(files) = fs::read_dir(theme.join(folder)) else {
            continue;
        };
        for file in files {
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
        ("", "EOF while parsing"),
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
    let own_check_off = (".theme-check.yml", "UndefinedSetting:\n  enabled: false\n");
    for (path, broken, check_name) in [
        (PAGE, "{% if a %}{{ nothing }}", "LiquidHTMLSyntaxError"),
        ("locales/de.json", "{ \"a\": ", "ValidJSON"),
        (
            "sections/a.liquid",
            "{% schema %}{ \"name\": {% endschema %}",
            "ValidSchema",
        ),
    ] {
        let theme = theme("hiding", &[own_check_off, (path, broken)]);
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

#[test]
fn a_broken_file_keeps_its_accepted_findings() {
    let theme = accepted("half-seen", TWO_MISTAKES);
    let before = baseline(&theme);
    change_page(&theme, &format!("{TWO_MISTAKES}{{% if a %}}"));

    let (code, output) = check(&theme, &[]);
    assert_eq!(code, Some(1));
    assert_eq!(output["summary"]["staleBaseline"], 0);
    assert_eq!(write(&theme, &[]).code, Some(0));
    assert_eq!(baseline(&theme), before);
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

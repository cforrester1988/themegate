//! Checks Horizon and Dawn and compares the findings with the recorded ones in
//! `tests/reference-findings`. Those of Shopify's rules are the same as Shopify's
//! CLI gives. Every `UndefinedSetting` was looked up in the theme by hand.

mod common;

use std::fs;
use std::path::Path;

use common::gate_check;

#[test]
fn horizon_has_the_recorded_findings() {
    compare_with_recorded("horizon");
}

#[test]
fn dawn_has_the_recorded_findings() {
    compare_with_recorded("dawn");
}

fn compare_with_recorded(theme: &str) {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let run = gate_check(theme, &repository.join("reference-themes").join(theme), &[]);
    // Both themes read settings that they don't define, which are errors.
    assert_eq!(run.code, Some(1), "{}", run.stderr);

    // Only the first line of each finding, because the themes' licences don't
    // allow copies of their code here.
    let found: String = run
        .stdout
        .lines()
        .filter(|line| is_first_line(line))
        .map(|line| format!("{line}\n"))
        .collect();

    let recorded_file = repository.join(format!("tests/reference-findings/{theme}.txt"));
    let recorded = fs::read_to_string(&recorded_file).unwrap();
    if found != recorded {
        let found_file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{theme}.txt"));
        fs::write(&found_file, found).unwrap();
        panic!(
            "The findings differ. Compare {} with {}. If every change is right and \
             scripts/parity.py shows no differences, copy the first over the second.",
            found_file.display(),
            recorded_file.display()
        );
    }
}

/// Lines of code start with a space or a line number, and the summary has no `]: `.
fn is_first_line(line: &str) -> bool {
    line.starts_with(|first: char| first.is_alphabetic()) && line.contains("]: ")
}

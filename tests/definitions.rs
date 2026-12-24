//! Runs `gate definitions import` on saved results and checks the file it writes.
//! The results in tests/definitions are written by hand from Shopify's documentation.

#[path = "common/read_only.rs"]
mod read_only;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use read_only::in_read_only;

const OLD_FILE: &str = "the file from last time";

fn import(files: &[PathBuf], output: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gate"))
        .args(["definitions", "import"])
        .args(files)
        .arg("--output")
        .arg(output)
        .output()
        .unwrap()
}

fn example(name: &str) -> PathBuf {
    Path::new("tests/definitions").join(name)
}

/// An empty folder for one test.
fn scratch_folder(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn importing_twice_gives_the_expected_file_both_times() {
    let output = scratch_folder("import").join("definitions.json");
    let cases = [
        (vec!["page-1.json", "page-2.json"], "expected.json"),
        (vec!["page-2.json", "page-1.json"], "expected.json"),
        (
            vec!["shopify-metafields.json"],
            "expected-from-shopify.json",
        ),
    ];
    for (names, expected) in cases {
        let files: Vec<PathBuf> = names.into_iter().map(example).collect();
        for _ in 0..2 {
            let result = import(&files, &output);

            let error = String::from_utf8(result.stderr).unwrap();
            assert_eq!(result.status.code(), Some(0), "{error}");
            assert_eq!(
                fs::read_to_string(&output).unwrap(),
                fs::read_to_string(example(expected)).unwrap()
            );
        }
    }
}

#[test]
fn a_byte_order_mark_before_the_text_is_skipped() {
    let folder = scratch_folder("byte-order-mark");
    let output = folder.join("definitions.json");
    for (names, expected) in [
        (vec!["page-1.json", "page-2.json"], "expected.json"),
        (
            vec!["shopify-metafields.json"],
            "expected-from-shopify.json",
        ),
    ] {
        let mut files = Vec::new();
        for name in names {
            let text = fs::read_to_string(example(name)).unwrap();
            fs::write(folder.join(name), format!("\u{feff}{text}")).unwrap();
            files.push(folder.join(name));
        }
        let result = import(&files, &output);

        let error = String::from_utf8(result.stderr).unwrap();
        assert_eq!(result.status.code(), Some(0), "{error}");
        assert_eq!(
            fs::read_to_string(&output).unwrap(),
            fs::read_to_string(example(expected)).unwrap()
        );
    }
}

/// Without these, a missing page or a missing rule would go unnoticed.
#[test]
fn the_query_asks_for_pages_and_rules() {
    let output = Command::new(env!("CARGO_BIN_EXE_gate"))
        .args(["definitions", "query"])
        .output()
        .unwrap();

    let query = String::from_utf8(output.stdout).unwrap();
    // Once for metafields and once for metaobjects.
    for part in [
        "pageInfo { hasPreviousPage hasNextPage }",
        "validations { name value }",
    ] {
        assert_eq!(query.matches(part).count(), 2, "{part}");
    }
}

#[test]
fn a_failed_write_keeps_the_old_file() {
    let folder = scratch_folder("failed-write");
    let output = folder.join("definitions.json");
    fs::write(&output, OLD_FILE).unwrap();
    let files = [example("shopify-metafields.json")];

    let Some(result) = in_read_only(&folder, || import(&files, &output)) else {
        return;
    };

    assert_eq!(result.status.code(), Some(2));
    assert_eq!(fs::read_to_string(&output).unwrap(), OLD_FILE);
}

#[test]
fn a_failed_import_keeps_the_old_file_and_says_what_to_do() {
    let page_1 = fs::read_to_string(example("page-1.json")).unwrap();
    let page_2 = fs::read_to_string(example("page-2.json")).unwrap();
    let other_store = page_2.replace("example.myshopify.com", "other.myshopify.com");
    let bad_rule = page_1.replace(r#""[\"red\", \"blue\"]""#, r#""red""#);
    let own_file = fs::read_to_string(example("expected.json")).unwrap();
    let denied = "Access denied for metaobjectDefinitions field.";
    let from_api =
        format!(r#"{{"data": {{"product": null}}, "errors": [{{"message": "{denied}"}}]}}"#);
    let from_cli = format!(
        r#"{{"error": {{"type": "abort", "message": "GraphQL operation failed.",
            "details": {{"errors": [{{"message": "{denied}"}}]}}}}}}"#
    );
    let cases = [
        (
            vec![page_1.as_str()],
            r#"--variables '{"pageSize":3,"product":"cursor-2"}'"#,
        ),
        (vec![page_2.as_str()], r#"--variables '{}'"#),
        (
            vec![page_1.as_str(), other_store.as_str()],
            "more than one store",
        ),
        (vec![from_api.as_str()], denied),
        (vec![from_cli.as_str()], denied),
        (
            vec![r#"{"data": {"shop": {"name": "Example"}}}"#],
            "--query-file",
        ),
        (vec!["[1, 2]"], "--query-file"),
        (
            vec![bad_rule.as_str(), page_2.as_str()],
            "`choices` of `product.metafields.custom.color`",
        ),
        (vec![own_file.as_str()], "already a definitions file"),
        (vec![r#"{"errors": "Throttled"}"#], "Throttled"),
        (vec![r#"{"product": [], "page": []}"#], "metafields pull"),
        (vec![&page_1[..200]], "broken JSON"),
    ];
    for (index, (texts, expected)) in cases.into_iter().enumerate() {
        let folder = scratch_folder(&format!("failed-import-{index}"));
        let output = folder.join("definitions.json");
        fs::write(&output, OLD_FILE).unwrap();
        let mut files = Vec::new();
        for (number, text) in texts.iter().enumerate() {
            let file = folder.join(format!("saved-{number}.json"));
            fs::write(&file, text).unwrap();
            files.push(file);
        }

        let result = import(&files, &output);

        let error = String::from_utf8(result.stderr).unwrap();
        assert_eq!(result.status.code(), Some(2), "{error}");
        assert!(error.contains(expected), "{error}");
        assert_eq!(fs::read_to_string(&output).unwrap(), OLD_FILE);
    }
}

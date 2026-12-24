//! The formats for scripts, and whether `docs/output.md` describes them as they are.

mod common;

use std::fs;
use std::path::Path;

use common::gate_check;
use common::small_themes::{folder, theme};
use serde_json::Value;

const JSON: [&str; 2] = ["--format", "json"];
const WARNING_AND_ERROR: (&str, &str) = (
    "templates/page.liquid",
    "<p>{{ nothing }}</p>\n<p>{{ settings.title_siz }}</p>\n",
);

/// Fails unless the text is one JSON object with every field of the spec.
fn parse(output: &str) -> Value {
    let output: Value = serde_json::from_str(output).unwrap();
    let fields: Vec<&String> = output.as_object().unwrap().keys().collect();
    assert_eq!(
        fields,
        [
            "schemaVersion",
            "toolVersion",
            "themeCheckVersion",
            "finished",
            "problems",
            "shopifyChecksVerified",
            "customChecksSkipped",
            "findings",
            "unchecked",
            "summary"
        ]
    );
    output
}

/// The text of the example under this heading.
fn documented(heading: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/output.md");
    let text = fs::read_to_string(file).unwrap();
    let (_, section) = text.split_once(&format!("\n### {heading}\n")).unwrap();
    let (_, example) = section.split_once("```json\n").unwrap();
    example.split_once("```").unwrap().0.to_string()
}

#[test]
fn the_documented_examples_are_what_gate_prints() {
    let settings = (
        "config/settings_schema.json",
        r#"[{ "settings": [{ "type": "text", "id": "title_size", "label": "Size" }] }]"#,
    );
    let computed = (
        "layout/theme.liquid",
        "{{ content_for_header }}\n{{ content_for_layout }}\n{% assign name = 'size' %}{{ settings[name] }}\n",
    );
    let one_check = (".theme-check.yml", "UnknownProperty:\n  enabled: false\n");
    let clean = theme("doc-0", &[one_check, settings, computed]);
    let mistakes = theme("doc-1", &[one_check, settings, WARNING_AND_ERROR]);
    let broken = (
        "sections/price.liquid",
        "{% schema %}{ \"name\": \"Price\", }}{% endschema %}\n",
    );
    let unfinished = theme("doc-2", &[one_check, broken]);

    for (code, run) in [
        (0, gate_check("doc-0", &clean, &JSON)),
        (1, gate_check("doc-1", &mistakes, &JSON)),
        (2, gate_check("doc-2", &unfinished, &JSON)),
    ] {
        assert_eq!(run.code, Some(code), "{}", run.stderr);
        parse(&run.stdout);
        let heading = format!("Code {code}");
        assert!(
            run.stdout == documented(&heading),
            "Replace the example under \"{heading}\" in docs/output.md with this:\n{}",
            run.stdout
        );
    }
}

#[test]
fn a_run_that_stops_early_prints_json_too() {
    let config = |text| [(".theme-check.yml", text)];
    let clean = theme("stops", &[]);
    for (name, folder, options, code) in [
        (
            "stops-option",
            clean.clone(),
            vec!["--format=json", "--wrong"],
            "wrong-options",
        ),
        (
            "stops-level",
            clean.clone(),
            vec!["--format", "json", "--fail-level", "x"],
            "wrong-options",
        ),
        (
            "stops-folder",
            clean.join("missing"),
            JSON.to_vec(),
            "no-theme",
        ),
        (
            "stops-empty",
            folder("stops-empty", &[]),
            JSON.to_vec(),
            "no-theme",
        ),
        (
            "stops-yaml",
            theme("stops-yaml", &config("ignore: [\n")),
            JSON.to_vec(),
            "bad-config",
        ),
        (
            "stops-own",
            theme("stops-own", &config("UndefinedSetting:\n  enabled: no\n")),
            JSON.to_vec(),
            "bad-config",
        ),
    ] {
        let run = gate_check(name, &folder, &options);
        let output = parse(&run.stdout);
        assert_eq!(run.code, Some(2), "{name}");
        assert_eq!(output["finished"], false, "{name}");
        assert_eq!(output["problems"][0]["code"], code, "{name}");
        // People see the same on standard error.
        let message = output["problems"][0]["message"].as_str().unwrap();
        assert!(run.stderr.contains(message), "{}", run.stderr);
    }
}

#[test]
fn json_holds_what_the_text_says_about_the_run() {
    let files = [
        (".theme-check.yml", "require: ./my-check.js\n"),
        ("snippets/a.liquid", "{{ settings.missing }}"),
        (
            "templates/page.liquid",
            "\n{% future settings %}{% render 'a' %}",
        ),
    ];
    let run = gate_check("json-run", &theme("json-run", &files), &JSON);

    let output = parse(&run.stdout);
    assert_eq!(output["customChecksSkipped"], true);
    let unchecked = &output["unchecked"]["UndefinedSetting"];
    // The tag mentions `settings` as well, so it counts as a read.
    assert_eq!(unchecked["count"], 2);
    assert_eq!(
        unchecked["reasons"]["it isn't clear whose settings they are"],
        1
    );
    assert_eq!(unchecked["unreadCode"][0]["path"], "templates/page.liquid");
    assert_eq!(unchecked["unreadCode"][0]["start"]["line"], 2);
}

#[test]
fn github_gets_a_line_for_every_finding_and_problem() {
    let github = ["--format", "github"];
    let theme = theme("github", &[WARNING_AND_ERROR]);
    let run = gate_check("github", &theme, &github);

    let file = fs::canonicalize(theme.join("templates/page.liquid")).unwrap();
    let file = file.display();
    let expected = format!(
        "::warning file={file},line=1,endLine=1,col=7,endColumn=14,title=UndefinedObject\
         ::Unknown object 'nothing' used.\n\
         ::error file={file},line=2,endLine=2,col=16,endColumn=25,title=UndefinedSetting\
         ::The theme setting `title_siz` isn't defined in config/settings_schema.json.\n"
    );
    assert_eq!(run.stdout, expected);
    assert_eq!(run.code, Some(1));

    let run = gate_check("github", &theme.join("missing"), &github);
    let start = "::error title=gate didn't finish::There's no folder at ";
    assert!(run.stdout.starts_with(start), "{}", run.stdout);
    assert_eq!(run.stdout.lines().count(), 1);
    assert_eq!(run.code, Some(2));
}

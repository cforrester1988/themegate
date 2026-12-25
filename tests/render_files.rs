//! Runs `gate render` for some files of a theme, with a folder for the HTML, and as the
//! documentation shows it.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;
use serde_json::json;

use common::command_for;
use common::render_report;
use common::run;
use common::small_themes::theme;

const MISTAKE: &str = "{{ 1 | divided_by: 0 }}";

fn theme_with_uses(name: &str) -> PathBuf {
    let page =
        r#"{ "sections": { "a": { "type": "a" }, "b": { "type": "b" } }, "order": ["a", "b"] }"#;
    theme(
        name,
        &[
            (
                "layout/theme.liquid",
                "{{ 'base.css' | asset_url | stylesheet_tag }}{% section 'foot' %}{% render 'end' %}\
                 {% if 1 == 2 %}{% section 'never' %}{% endif %}",
            ),
            (
                "sections/a.liquid",
                "{% render 'card' %}{{ 'icon.svg' | inline_asset_content }}",
            ),
            (
                "sections/b.liquid",
                "{% assign file = 'critical' | append: '.css' %}{{ file | inline_asset_content }}",
            ),
            ("sections/foot.liquid", MISTAKE),
            ("sections/never.liquid", MISTAKE),
            ("snippets/card.liquid", MISTAKE),
            ("snippets/end.liquid", MISTAKE),
            ("snippets/lonely.liquid", MISTAKE),
            ("assets/icon.svg", "<svg></svg>"),
            ("assets/critical.css", "a {}"),
            ("assets/base.css", "a {}"),
            ("locales/en.default.json", "{}"),
            ("templates/index.json", page),
        ],
    )
}

/// What each file leads to: the layouts and sections rendered, and the files with findings.
#[test]
fn a_named_file_renders_only_what_uses_it() {
    let theme = theme_with_uses("render-named");
    let all = [
        "sections/foot.liquid",
        "snippets/card.liquid",
        "snippets/end.liquid",
    ];
    for (file, layouts, sections, found) in [
        ("snippets/card.liquid", 0, 1, &all[1..2]),
        ("snippets/end.liquid", 1, 0, &all[2..]),
        ("sections/foot.liquid", 0, 1, &all[..1]),
        // The layout has the tag behind a condition that isn't met. A mistake in the layout is
        // reported then, because it could be the reason.
        ("sections/never.liquid", 0, 0, &all[2..]),
        ("templates/index.json", 0, 2, &all[1..2]),
        ("assets/icon.svg", 0, 2, &all[1..2]),
        // The name of the file that the second section prints is put together.
        ("assets/critical.css", 0, 1, &[]),
        ("locales/en.default.json", 1, 3, &all[..]),
    ] {
        let (code, report) = render_report("render-named", &theme.join(file), &[]);
        let rendered = &report["rendered"];
        assert_eq!(rendered["layouts"], layouts, "{file}");
        assert_eq!(rendered["sections"], sections, "{file}");
        assert_eq!(rendered["notUsed"], json!([]), "{file}");
        let not_run = if file.ends_with("never.liquid") {
            json!([file])
        } else {
            json!([])
        };
        assert_eq!(rendered["notRun"], not_run, "{file}");
        let findings = report["findings"].as_array().unwrap().iter();
        let paths: Vec<&str> = findings.map(|one| one["path"].as_str().unwrap()).collect();
        assert_eq!(paths, found, "{file}");
        assert_eq!(code, Some(i32::from(!found.is_empty())), "{file}");
    }
}

#[test]
fn a_file_that_nothing_uses_is_named_and_one_that_is_missing_stops_the_run() {
    let name = "render-not-used";
    let theme = theme_with_uses(name);
    let lonely = theme.join("snippets/lonely.liquid");
    let (code, report) = render_report(name, &lonely, &[]);
    assert_eq!(code, Some(0));
    assert_eq!(
        report["rendered"]["notUsed"],
        json!(["snippets/lonely.liquid"])
    );
    assert_eq!(report["rendered"]["sections"], 0);
    let text = run(&mut command_for(name, &["render"], &lonely)).stdout;
    let line = "Nothing that gate renders uses snippets/lonely.liquid";
    assert!(text.lines().any(|one| one == line), "{text}");

    // From the theme's folder, and with another file that is used.
    let mut command = command_for(
        name,
        &["render", "--format", "json"],
        "snippets/card.liquid".as_ref(),
    );
    command.arg("snippets/lonely.liquid").current_dir(&theme);
    let report: Value = serde_json::from_str(&run(&mut command).stdout).unwrap();
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(
        report["rendered"]["notUsed"],
        json!(["snippets/lonely.liquid"])
    );

    let gone = theme.join("snippets/gone.liquid");
    let outside = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let folder = theme.join("snippets");
    for (paths, problem) in [
        (vec![&gone], "no-theme"),
        (vec![&lonely, &gone], "no-theme"),
        (vec![&outside], "no-theme"),
        (vec![&lonely, &folder], "wrong-options"),
    ] {
        let others: Vec<&str> = paths[1..].iter().map(|one| one.to_str().unwrap()).collect();
        let (code, report) = render_report(name, paths[0], &others);
        assert_eq!(code, Some(2), "{paths:?}");
        assert_eq!(report["problems"][0]["code"], problem, "{paths:?}");
    }
}

/// Every file in a folder with its text, by its path there.
fn files_in(folder: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(inner) = waiting.pop() {
        for entry in fs::read_dir(inner).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                waiting.push(path);
            } else {
                let name = path.strip_prefix(folder).unwrap().to_str().unwrap();
                files.insert(name.to_string(), fs::read_to_string(&path).unwrap());
            }
        }
    }
    files
}

#[test]
fn the_html_is_the_same_twice_and_differs_only_where_a_snippet_changed() {
    let name = "render-output";
    let theme = theme_with_uses(name);
    let output = theme.join("../render-output-html");
    let _ = fs::remove_dir_all(&output);
    let write = || {
        let (code, _) = render_report(name, &theme, &["--output", output.to_str().unwrap()]);
        assert_eq!(code, Some(1));
        files_in(&output)
    };
    let first = write();
    let names: Vec<&str> = first.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            ".gate-render",
            "templates/index.json/a.html",
            "templates/index.json/b.html",
            "templates/index.json/layout/theme.html",
            "templates/index.json/sections/foot.html",
        ]
    );
    assert!(first["templates/index.json/b.html"].contains("a {}"));
    assert_eq!(write(), first);

    fs::write(theme.join("snippets/card.liquid"), "changed").unwrap();
    let second = write();
    let changed = second.iter().filter(|(name, text)| first[*name] != **text);
    let changed: Vec<&String> = changed.map(|(name, _)| name).collect();
    assert_eq!(changed, ["templates/index.json/a.html"]);

    // The section and the folders that only it had are gone.
    fs::write(theme.join("layout/theme.liquid"), "").unwrap();
    write();
    assert!(!output.join("templates/index.json/sections").exists());

    // A run that isn't finished changes nothing.
    let before = files_in(&output);
    fs::write(theme.join("templates/page.json"), "{").unwrap();
    let (code, _) = render_report(name, &theme, &["--output", output.to_str().unwrap()]);
    assert_eq!(code, Some(2));
    assert_eq!(files_in(&output), before);
    fs::remove_file(theme.join("templates/page.json")).unwrap();

    // Files that aren't gate's own, also one with the name of its list.
    fs::write(output.join("templates/notes.txt"), "mine").unwrap();
    let before = files_in(&output);
    let same_name = theme.join("../render-output-other");
    fs::create_dir_all(&same_name).unwrap();
    fs::write(same_name.join(".gate-render"), "mine").unwrap();
    for folder in [output.as_path(), &theme, &same_name] {
        let (code, report) = render_report(name, &theme, &["--output", folder.to_str().unwrap()]);
        assert_eq!(code, Some(2));
        assert_eq!(report["problems"][0]["code"], "bad-output");
    }
    assert_eq!(files_in(&output), before);
    assert_eq!(files_in(&same_name)[".gate-render"], "mine");
}

#[cfg(unix)]
#[test]
fn an_output_folder_with_a_link_in_place_of_the_list_is_refused() {
    let name = "render-output-link";
    let theme = theme(name, &[]);
    let output = theme.join("html");
    fs::create_dir_all(&output).unwrap();
    let list = "Files made by gate render --output, which replaces them on its next run\n";
    fs::write(theme.join("elsewhere"), list).unwrap();
    std::os::unix::fs::symlink(theme.join("elsewhere"), output.join(".gate-render")).unwrap();
    std::os::unix::fs::symlink(theme.join("gone"), theme.join("to-nothing")).unwrap();
    for folder in [output, theme.join("to-nothing")] {
        let (code, report) = render_report(name, &theme, &["--output", folder.to_str().unwrap()]);
        assert_eq!(code, Some(2));
        assert_eq!(report["problems"][0]["code"], "bad-output");
    }
    assert_eq!(fs::read_to_string(theme.join("elsewhere")).unwrap(), list);
}

/// Each `console` example in docs/render.md, in the order of the page: the command after `$`, and
/// what it prints.
#[test]
fn the_documented_examples_are_what_the_programs_print() {
    let name = "doc-render-page";
    let section = "{% render 'column-width', columns: section.settings.columns %}\n\
        <h2>{{ collection.title }}</h2>\n\
        {% schema %}\n\
        { \"name\": \"Grid\", \"settings\": [{ \"type\": \"number\", \"id\": \"columns\", \"label\": \"Columns\" }] }\n\
        {% endschema %}\n";
    let snippet = "<style>.grid { --width: {{ 100 | divided_by: columns }}%; }</style>\n";
    let page = r#"{ "sections": { "main": { "type": "grid", "settings": { "columns": 0 } } }, "order": ["main"] }"#;
    let theme = theme(
        name,
        &[
            ("sections/grid.liquid", section),
            ("sections/footer.liquid", "<p>{{ shop.name }}</p>\n"),
            ("snippets/column-width.liquid", snippet),
            (
                "layout/theme.liquid",
                "{{ content_for_layout }}\n{% section 'footer' %}\n",
            ),
            ("templates/collection.json", page),
        ],
    );
    let edit = |text: &str| fs::write(theme.join("snippets/column-width.liquid"), text).unwrap();

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/render.md");
    let text = fs::read_to_string(file).unwrap();
    let examples = text.split("```console\n").skip(1);
    let examples: Vec<&str> = examples
        .map(|one| one.split_once("```").unwrap().0)
        .collect();
    let mut wrong = String::new();
    for (place, example) in examples.iter().enumerate() {
        // The page says that the mistake is repaired after the first run, and that the code is
        // changed again between the two runs with a folder.
        match place {
            1 => edit(
                "{% if columns > 0 %}<style>.grid { --width: {{ 100 | divided_by: columns }}%; }</style>{% endif %}\n",
            ),
            3 => edit("<style>.grid { --columns: {{ columns }}; }</style>\n"),
            _ => {}
        }
        let (shown, expected) = example.split_once('\n').unwrap();
        let mut words = shown.trim_start_matches("$ ").split(' ');
        let mut command = match words.next().unwrap() {
            // `.` is the theme, because the command runs there.
            "gate" => {
                let mut command = command_for(name, &[], ".".as_ref());
                let usual = command
                    .get_envs()
                    .map(|(key, value)| (key.to_owned(), value.unwrap().to_owned()));
                let environment: Vec<_> = usual.collect();
                command = Command::new(env!("CARGO_BIN_EXE_gate"));
                command.envs(environment);
                command
            }
            program => Command::new(program),
        };
        let run = run(command.args(words).current_dir(&theme));
        if run.stdout != expected {
            wrong.push_str(&format!("{shown}\n{}{}\n", run.stdout, run.stderr));
        }
    }
    assert_eq!(examples.len(), 5);
    assert!(
        wrong.is_empty(),
        "Replace these in docs/render.md:\n{wrong}"
    );
}

/// Every finding of a real theme is looked up by hand. These two have none.
#[test]
fn horizon_and_dawn_render_to_the_end_without_a_finding() {
    let themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    for name in ["horizon", "dawn"] {
        let (code, report) = render_report(&format!("render-{name}"), &themes.join(name), &[]);
        assert_eq!(report["findings"], json!([]), "{name}");
        assert_eq!(report["problems"], json!([]), "{name}");
        assert_eq!(code, Some(0), "{name}");
    }
}

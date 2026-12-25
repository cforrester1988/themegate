//! Scores the engine on the tests that Shopify publishes for Liquid engines.
//! scripts/reference_themes.py downloads them.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::run::Ending;
use super::run::MEMORY_ALONE;
use super::tests::{engine, files as files_only, waiting};
use super::{Engine, RUBY_FILES, Render, Shared};

/// Which tests the engine doesn't pass, why, and what it gives instead.
const KNOWN_MISSES: &str = include_str!("shopify_specs/known-misses.txt");

#[derive(Deserialize)]
struct Spec {
    name: String,
    template: String,
    data: Map<String, Value>,
    snippets: BTreeMap<String, String>,
    expected: String,
}

/// The specs with the same snippets, which can share one start of Ruby.
struct Group {
    snippets: BTreeMap<String, String>,
    specs: Vec<Spec>,
}

#[test]
fn passes_shopifys_tests_except_the_known_misses() {
    let specs = read_specs();
    let total = specs.len();
    // So that a mistake in reading them can't look like a pass.
    assert_eq!(total, 2571);

    let mut misses = misses_in_all(&in_groups(specs));
    misses.sort();

    let passed = total - misses.len();
    let share = 100.0 * passed as f64 / total as f64;
    // Straight to the output, because the test runner hides what a passing test prints.
    writeln!(
        io::stderr(),
        "Shopify's tests for Liquid: {passed} of {total} pass ({share:.1}%)"
    )
    .unwrap();

    let mut known: Vec<String> = KNOWN_MISSES.split("\n\n").map(without_comments).collect();
    known.retain(|miss| !miss.is_empty());
    known.sort();
    let new: Vec<&String> = misses.iter().filter(|miss| !known.contains(miss)).collect();
    let gone: Vec<&String> = known.iter().filter(|miss| !misses.contains(miss)).collect();
    assert!(
        new.is_empty() && gone.is_empty(),
        "New or changed misses: {new:#?}\nNo longer there: {gone:#?}"
    );
}

fn without_comments(paragraph: &str) -> String {
    let lines = paragraph.lines().filter(|line| !line.starts_with('#'));
    lines.collect::<Vec<_>>().join("\n")
}

fn read_specs() -> Vec<Spec> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/liquid-spec/specs");
    let mut files = BTreeMap::new();
    for suite in ["basics", "liquid_ruby", "partials"] {
        for entry in fs::read_dir(folder.join(suite)).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if name.ends_with(".yml") && name != "suite.yml" {
                let text = fs::read_to_string(&path).unwrap();
                files.insert(format!("{suite}/{name}"), text);
            }
        }
    }

    // Ruby can read YAML, and no crate here does. So another program takes the place of
    // gate's own `main.rb`.
    let mut program = vec![("main.rb", include_str!("shopify_specs/read_specs.rb"))];
    program.extend(RUBY_FILES.iter().filter(|(name, _)| *name != "main.rb"));
    let input = serde_json::to_vec(&files).unwrap();
    let engine = engine();
    let run = engine
        .ruby
        .run(
            &engine.library,
            &program,
            &input,
            &waiting(&[]),
            MEMORY_ALONE,
        )
        .unwrap();
    assert!(matches!(run.ending, Ending::Finished), "{}", run.ending);
    let specs = run.output.lines().map(serde_json::from_str);
    specs.collect::<Result<_, _>>().unwrap()
}

fn in_groups(specs: Vec<Spec>) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for spec in specs {
        match groups
            .iter_mut()
            .find(|group| group.snippets == spec.snippets)
        {
            Some(group) => group.specs.push(spec),
            None => groups.push(Group {
                snippets: spec.snippets.clone(),
                specs: vec![spec],
            }),
        }
    }
    groups
}

/// Works on several groups at a time, because starting Ruby for each of the 170 takes
/// most of a minute.
fn misses_in_all(groups: &[Group]) -> Vec<String> {
    let engine = engine();
    let next = AtomicUsize::new(0);
    let misses = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().unwrap().get();
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(group) = groups.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let found = misses_in(&engine, group);
                    misses.lock().unwrap().extend(found);
                }
            });
        }
    });
    misses.into_inner().unwrap()
}

/// Each miss as it's written in known-misses.txt.
fn misses_in(engine: &Engine, group: &Group) -> Vec<String> {
    let mut files = BTreeMap::new();
    for (name, text) in &group.snippets {
        let name = name.trim_end_matches(".liquid");
        files.insert(format!("snippets/{name}.liquid"), text.clone());
    }
    let mut renders = Vec::new();
    for (index, spec) in group.specs.iter().enumerate() {
        files.insert(format!("templates/{index}.liquid"), spec.template.clone());
        renders.push(Render {
            section: None,
            name: format!("templates/{index}"),
            globals: spec.data.clone(),
            variables: Map::new(),
            strict_names: false,
        });
    }
    let shared = Shared {
        files,
        ..files_only(&[])
    };
    let results = engine.render_all(&shared, &renders).unwrap();

    let mut misses = Vec::new();
    for (index, (spec, result)) in group.specs.iter().zip(results).enumerate() {
        let rendered = result.unwrap_or_else(|error| panic!("{}: {error}", spec.name));
        // Shopify's tests have no names for their files in error messages.
        let text = rendered
            .text
            .replace(&format!("(templates/{index} line"), "(line")
            .replace("(snippets/", "(");
        if text != spec.expected {
            let mut miss = format!("{}\ntext {text:?}", spec.name);
            for error in &rendered.errors {
                let line = error.line.unwrap_or_default();
                miss.push_str(&format!("\nerror in line {line}: {}", error.message));
            }
            misses.push(miss);
        }
    }
    misses
}

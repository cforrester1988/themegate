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
use super::tests::engine;
use super::{Engine, RUBY_FILES, Render};

/// Which tests the engine doesn't pass, and why.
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

    let mut known: Vec<&str> = KNOWN_MISSES
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .filter_map(|line| line.split(" | ").next())
        .collect();
    known.sort_unstable();
    let names: Vec<&str> = misses.iter().map(|(name, _)| name.as_str()).collect();
    let details: Vec<&str> = misses
        .iter()
        .filter(|(name, _)| !known.contains(&name.as_str()))
        .map(|(_, detail)| detail.as_str())
        .collect();
    assert_eq!(names, known, "New misses:\n{}", details.join("\n"));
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
    let run = engine.ruby.run(&engine.library, &program, &input).unwrap();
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
fn misses_in_all(groups: &[Group]) -> Vec<(String, String)> {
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

/// The name of each miss, and what was wrong.
fn misses_in(engine: &Engine, group: &Group) -> Vec<(String, String)> {
    let mut files = BTreeMap::new();
    for (name, text) in &group.snippets {
        let name = name.trim_end_matches(".liquid");
        files.insert(format!("snippets/{name}.liquid"), text.clone());
    }
    let mut renders = Vec::new();
    for (index, spec) in group.specs.iter().enumerate() {
        files.insert(format!("templates/{index}.liquid"), spec.template.clone());
        renders.push(Render {
            name: format!("templates/{index}"),
            globals: spec.data.clone(),
            variables: Map::new(),
            strict_names: false,
        });
    }
    let results = engine.render_all(&files, &renders).unwrap();

    let mut misses = Vec::new();
    for (index, (spec, result)) in group.specs.iter().zip(results).enumerate() {
        let text = match result {
            // Shopify's tests have no names for their files in error messages.
            Ok(rendered) => rendered
                .text
                .replace(&format!("(templates/{index} line"), "(line")
                .replace("(snippets/", "("),
            Err(error) => error.to_string(),
        };
        if text != spec.expected {
            let detail = format!("{}: {:?}, not {:?}", spec.name, text, spec.expected);
            misses.push((spec.name.clone(), detail));
        }
    }
    misses
}

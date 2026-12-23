//! Answers what a metafield or metaobject field is, from all definitions files together.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::core::error::Error;
use crate::core::model::definition_file::Definition;
use crate::core::model::definition_file::DefinitionFile;

pub struct Definitions {
    files: Vec<LoadedFile>,
}

struct LoadedFile {
    path: PathBuf,
    contents: DefinitionFile,
}

#[derive(Debug, PartialEq)]
pub enum Answer {
    Defined(Definition),
    /// A file covers this name, and it isn't there.
    NotDefined,
    /// This file holds only some names, so the name may exist: the file needs a refresh.
    NotInReducedFile(PathBuf),
    /// No file covers this name, so nothing is known.
    NotRead,
    /// Two files give it different types. `conflicts` says which.
    Conflict,
}

impl Definitions {
    /// Fails on the first file that is missing or can't be read.
    pub fn load(paths: &[PathBuf]) -> Result<Definitions, Error> {
        let mut files = Vec::new();
        for path in paths {
            files.push(LoadedFile {
                path: path.clone(),
                contents: DefinitionFile::from_path(path)?,
            });
        }
        Ok(Definitions { files })
    }

    pub fn metafield(&self, kind: &str, namespace: &str, key: &str) -> Answer {
        let mut answers = Vec::new();
        for file in &self.files {
            let read = &file.contents.read;
            let kind_was_read = read.metafields.contains(kind) && !belongs_to_an_app(namespace);
            let was_read = kind_was_read || read.namespaces.contains(namespace);
            let namespaces = file.contents.metafields.get(kind);
            let keys = namespaces.and_then(|namespaces| namespaces.get(namespace));
            answers.push(match keys.and_then(|keys| keys.get(key)) {
                Some(definition) => Answer::Defined(definition.clone()),
                None => file.answer_for_missing(was_read),
            });
        }
        combine(answers)
    }

    pub fn metaobject_field(&self, metaobject: &str, field: &str) -> Answer {
        let mut answers = Vec::new();
        for file in &self.files {
            let fields = file.contents.metaobjects.get(metaobject);
            let all_were_read = file.contents.read.metaobjects && !belongs_to_an_app(metaobject);
            // A type that's in the file has all of its fields there.
            let was_read = all_were_read || fields.is_some();
            answers.push(match fields.and_then(|fields| fields.get(field)) {
                Some(definition) => Answer::Defined(definition.clone()),
                None => file.answer_for_missing(was_read),
            });
        }
        combine(answers)
    }

    /// One message for each name that has different types in two files.
    pub fn conflicts(&self) -> Vec<String> {
        let mut first_seen: BTreeMap<String, (&LoadedFile, &str)> = BTreeMap::new();
        let mut messages = Vec::new();
        for file in &self.files {
            for (name, definition) in file.contents.named_definitions() {
                let (first_file, first_type) = first_seen
                    .entry(name.clone())
                    .or_insert((file, &definition.type_name));
                if *first_type != definition.type_name {
                    messages.push(format!(
                        "`{name}` is `{first_type}` in {} but `{}` in {}",
                        first_file.path.display(),
                        definition.type_name,
                        file.path.display()
                    ));
                }
            }
        }
        messages
    }
}

impl LoadedFile {
    fn answer_for_missing(&self, was_read: bool) -> Answer {
        if !was_read {
            Answer::NotRead
        } else if self.contents.reduced {
            Answer::NotInReducedFile(self.path.clone())
        } else {
            Answer::NotDefined
        }
    }
}

/// Shopify gives the names an app reserved this form. The app can hide those definitions from
/// other logins, and Shopify then answers as if they don't exist.
fn belongs_to_an_app(name: &str) -> bool {
    name.starts_with("app--")
}

/// Makes one answer from what each file says about the same name. The strongest one wins:
/// conflict, defined, not in a reduced file, not defined, not read.
fn combine(answers: Vec<Answer>) -> Answer {
    let mut combined = Answer::NotRead;
    for answer in answers {
        combined = match (combined, answer) {
            (Answer::Conflict, _) => Answer::Conflict,
            (Answer::Defined(first), Answer::Defined(second)) => {
                if first.type_name != second.type_name {
                    Answer::Conflict
                } else {
                    Answer::Defined(shared_rules(first, second))
                }
            }
            (Answer::Defined(definition), _) | (_, Answer::Defined(definition)) => {
                Answer::Defined(definition)
            }
            // "May exist" is weaker than "doesn't exist", so it wins.
            (Answer::NotInReducedFile(path), _) | (_, Answer::NotInReducedFile(path)) => {
                Answer::NotInReducedFile(path)
            }
            (Answer::NotRead, other) => other,
            (other, _) => other,
        };
    }
    combined
}

/// Two stores can allow different choices for one name. A rule they don't share is unknown.
fn shared_rules(first: Definition, second: Definition) -> Definition {
    let mut shared = first;
    if shared.choices != second.choices {
        shared.choices = None;
    }
    if shared.metaobjects != second.metaobjects {
        shared.metaobjects = None;
    }
    if shared.list_min != second.list_min {
        shared.list_min = None;
    }
    if shared.list_max != second.list_max {
        shared.list_max = None;
    }
    shared
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    /// Writes one file per text into a folder of its own and loads them together.
    fn load(test: &str, texts: &[&str]) -> Result<Definitions, Error> {
        let folder = std::env::temp_dir().join(format!("gate-{test}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut paths = Vec::new();
        for (index, text) in texts.iter().enumerate() {
            let path = folder.join(format!("{index}.json"));
            fs::write(&path, text).unwrap();
            paths.push(path);
        }
        let definitions = Definitions::load(&paths);
        fs::remove_dir_all(&folder).unwrap();
        definitions
    }

    fn type_of(answer: Answer) -> String {
        match answer {
            Answer::Defined(definition) => definition.type_name,
            other => panic!("not defined: {other:?}"),
        }
    }

    const STORE: &str = r#"{
        "version": 1, "source": "example.myshopify.com", "reduced": false,
        "read": { "metafields": ["page", "product"], "metaobjects": true },
        "metafields": { "product": { "custom": {
            "color": { "type": "single_line_text_field", "choices": ["red", "blue"], "listMax": 3 },
            "width": { "type": "number_integer" }
        } } },
        "metaobjects": { "author": { "name": { "type": "single_line_text_field" } } }
    }"#;

    const APP: &str = r#"{
        "version": 1, "source": "example-app", "reduced": false,
        "read": { "metafields": ["product"], "metaobjects": false },
        "metafields": { "product": {
            "custom": {
                "color": { "type": "single_line_text_field", "choices": ["red"], "listMax": 3 },
                "width": { "type": "number_decimal" }
            },
            "example-app": { "badge": { "type": "boolean" } }
        } },
        "metaobjects": {}
    }"#;

    #[test]
    fn several_files_are_read_as_one() {
        let definitions = load("several", &[STORE, APP]).unwrap();

        assert_eq!(
            type_of(definitions.metafield("product", "example-app", "badge")),
            "boolean"
        );
        assert_eq!(
            type_of(definitions.metaobject_field("author", "name")),
            "single_line_text_field"
        );
        // The type agrees, the choices don't, and the limit does.
        assert_eq!(
            definitions.metafield("product", "custom", "color"),
            Answer::Defined(Definition {
                type_name: "single_line_text_field".to_string(),
                list_max: Some(3),
                ..Definition::default()
            })
        );
    }

    #[test]
    fn two_types_for_one_name_are_a_conflict_that_names_both_files() {
        let definitions = load("conflict", &[STORE, APP, STORE]).unwrap();

        assert_eq!(
            definitions.metafield("product", "custom", "width"),
            Answer::Conflict
        );
        let conflicts = definitions.conflicts();
        assert_eq!(conflicts.len(), 1, "{conflicts:?}");
        for part in ["product.metafields.custom.width", "0.json", "1.json"] {
            assert!(conflicts[0].contains(part), "{conflicts:?}");
        }
    }

    #[test]
    fn unread_empty_and_reduced_are_different_answers() {
        let reduced = STORE.replace("\"reduced\": false", "\"reduced\": true");
        let full = load("full", &[STORE]).unwrap();
        let partial = load("reduced", &[&reduced]).unwrap();
        let app = load("app", &[APP]).unwrap();

        // `page` was read and has no definitions, `order` wasn't read.
        assert_eq!(full.metafield("page", "custom", "x"), Answer::NotDefined);
        assert_eq!(full.metafield("order", "custom", "x"), Answer::NotRead);
        assert_eq!(full.metaobject_field("author", "x"), Answer::NotDefined);
        assert_eq!(app.metaobject_field("author", "x"), Answer::NotRead);
        for answer in [
            partial.metafield("page", "custom", "x"),
            partial.metaobject_field("author", "x"),
        ] {
            assert!(matches!(answer, Answer::NotInReducedFile(_)), "{answer:?}");
        }
        let nothing = Definitions::load(&[]).unwrap();
        assert_eq!(nothing.metaobject_field("author", "name"), Answer::NotRead);
    }

    #[test]
    fn a_name_missing_from_a_full_and_a_reduced_file_may_be_in_the_reduced_one() {
        let reduced = APP.replace("\"reduced\": false", "\"reduced\": true");
        for (test, files, reduced_file) in [
            ("full-first", [STORE, &reduced], "1.json"),
            ("reduced-first", [&reduced, STORE], "0.json"),
        ] {
            let definitions = load(test, &files).unwrap();

            let Answer::NotInReducedFile(path) = definitions.metafield("product", "custom", "x")
            else {
                panic!("the reduced file doesn't count");
            };
            assert!(path.ends_with(reduced_file), "{path:?}");
            // The reduced file never read these, so the full one decides.
            assert_eq!(
                definitions.metafield("page", "custom", "x"),
                Answer::NotDefined
            );
            // A name that one of them has is defined.
            let tag = definitions.metafield("product", "example-app", "badge");
            assert_eq!(type_of(tag), "boolean");
        }
    }

    #[test]
    fn definitions_an_app_may_hide_are_unknown_unless_a_file_covers_them() {
        let with_app_type = STORE.replace("\"author\"", "\"app--1--author\"");
        let store = load("hidden", &[&with_app_type]).unwrap();
        let own = r#"{
            "version": 1, "reduced": false,
            "read": { "metafields": [], "namespaces": ["app--1--shoes"], "metaobjects": false },
            "metafields": {}, "metaobjects": {}
        }"#;
        let both = load("own", &[&with_app_type, own]).unwrap();

        let metafield = store.metafield("product", "app--1--shoes", "x");
        assert_eq!(metafield, Answer::NotRead);
        let covered = both.metafield("product", "app--1--shoes", "x");
        assert_eq!(covered, Answer::NotDefined);
        let hidden_type = store.metaobject_field("app--1--size", "x");
        assert_eq!(hidden_type, Answer::NotRead);
        let missing_field = store.metaobject_field("app--1--author", "x");
        assert_eq!(missing_field, Answer::NotDefined);
    }

    #[test]
    fn an_app_answers_only_for_its_own_names() {
        let app = r#"{
            "version": 1, "source": "example-app", "reduced": false,
            "read": { "metafields": [], "namespaces": ["example-app"], "metaobjects": false },
            "metafields": { "product": { "example-app": { "badge": { "type": "boolean" } } } },
            "metaobjects": { "author": { "name": { "type": "single_line_text_field" } } }
        }"#;
        let definitions = load("own-names", &[app]).unwrap();

        let badge = definitions.metafield("product", "example-app", "badge");
        assert_eq!(type_of(badge), "boolean");
        // The namespace is the app's own for every kind of owner.
        for kind in ["product", "variant"] {
            let missing = definitions.metafield(kind, "example-app", "bage");
            assert_eq!(missing, Answer::NotDefined);
        }
        let merchants = definitions.metafield("product", "custom", "x");
        assert_eq!(merchants, Answer::NotRead);
        // A metaobject type is always written with all of its fields.
        let field = definitions.metaobject_field("author", "x");
        assert_eq!(field, Answer::NotDefined);
        let other = definitions.metaobject_field("banner", "x");
        assert_eq!(other, Answer::NotRead);
    }

    #[test]
    fn a_file_that_cannot_be_trusted_is_an_error_that_says_why() {
        let missing = Definitions::load(&[Path::new("no-such-file.json").to_path_buf()]);
        let cases = [
            (missing, "no-such-file.json"),
            (
                load(
                    "version",
                    &[&STORE.replace("\"version\": 1", "\"version\": 2")],
                ),
                "version 2",
            ),
            (
                load("kind", &[&STORE.replace("\"page\"", "\"pages\"")]),
                "`pages`",
            ),
            (
                load("no-type", &[&STORE.replace("number_integer", "")]),
                "product.metafields.custom.width",
            ),
            (
                load("typo", &[&STORE.replace("\"choices\"", "\"choice\"")]),
                "`choice`",
            ),
        ];
        for (result, expected) in cases {
            let message = result.err().unwrap().to_string();
            assert!(message.contains(expected), "{message}");
        }
    }
}

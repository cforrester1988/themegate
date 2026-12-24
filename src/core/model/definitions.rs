//! Answers what a metafield or metaobject field is, from all definitions files together.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use crate::core::error::Error;
use crate::core::model::definition_file::Definition;
use crate::core::model::definition_file::DefinitionFile;
use crate::core::model::definition_file::is_owner_kind;
use crate::core::model::shopify_metafields::from_shopify_metafields;
use crate::core::objects::types::FieldName;
use crate::core::project::files::read_text;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// What `shopify theme metafields pull` writes.
pub const SHOPIFY_FILE: &str = ".shopify/metafields.json";

/// Without any file, nothing is known about any name.
#[derive(Default)]
pub struct Definitions {
    files: Vec<LoadedFile>,
}

struct LoadedFile {
    /// As the config names it, so messages are the same on every machine.
    name: String,
    contents: DefinitionFile,
}

#[derive(Debug, PartialEq)]
pub enum Answer {
    Defined(Definition),
    /// A file covers this name, and it isn't there.
    NotDefined,
    /// A file that covers this name holds only some of them, so the name may exist: the file
    /// needs a refresh.
    NotInReducedFile,
    /// No file covers this name, so nothing is known.
    NotRead,
    /// Two files give it different types. `conflicts` says which.
    Conflict,
}

impl Definitions {
    /// `names` are paths from the folder. Without any it's Shopify's own file, which doesn't
    /// have to be there. Fails on the first file that is missing or can't be used.
    pub fn load(folder: &Path, names: &[String]) -> Result<Definitions, Problem> {
        let mut names = names.to_vec();
        if names.is_empty() && folder.join(SHOPIFY_FILE).exists() {
            names.push(SHOPIFY_FILE.to_string());
        }
        let mut files = Vec::new();
        for name in names {
            let contents = read_file(folder, &name).map_err(|reason| Problem {
                path: Some(name.clone()),
                ..Problem::new(
                    ProblemCode::BadDefinitions,
                    format!(
                        "The definitions in {name} can't be used, so what depends on them wasn't \
                         checked: {reason}"
                    ),
                )
            })?;
            files.push(LoadedFile { name, contents });
        }
        Ok(Definitions { files })
    }

    pub fn metafield(&self, kind: &str, namespace: &str, key: &str) -> Answer {
        let mut answers = Vec::new();
        for file in &self.files {
            answers.push(match file.keys(kind, namespace).get(key) {
                Some(definition) => Answer::Defined(definition.clone()),
                None => file.answer_for_missing(file.covers(kind, namespace)),
            });
        }
        combine(answers)
    }

    /// The files that a missing name should have been in, such as
    /// `definitions.json (from example.myshopify.com)`, with a note when a file is reduced.
    pub fn files_covering(&self, kind: &str, namespace: &str) -> Vec<String> {
        let covering = self
            .files
            .iter()
            .filter(|file| file.covers(kind, namespace));
        covering.map(LoadedFile::description).collect()
    }

    /// Every metafield as its kind of owner, namespace and key.
    pub fn metafield_names(&self) -> Vec<(&str, &str, &str)> {
        let mut names = Vec::new();
        for file in &self.files {
            for (kind, namespaces) in &file.contents.metafields {
                for (namespace, keys) in namespaces {
                    for key in keys.keys() {
                        names.push((kind.as_str(), namespace.as_str(), key.as_str()));
                    }
                }
            }
        }
        names
    }

    /// Every metaobject type with each of its fields.
    pub fn metaobject_fields(&self) -> Vec<(&str, &str)> {
        let mut names = Vec::new();
        for file in &self.files {
            for (metaobject, fields) in &file.contents.metaobjects {
                for field in fields.keys() {
                    names.push((metaobject.as_str(), field.as_str()));
                }
            }
        }
        names
    }

    pub fn has_metaobject(&self, metaobject: &str) -> bool {
        self.files
            .iter()
            .any(|file| file.contents.metaobjects.contains_key(metaobject))
    }

    /// The files that a missing metaobject type, or a missing field of it, should have been
    /// in, described as in `files_covering`.
    pub fn files_covering_metaobject(&self, metaobject: &str) -> Vec<String> {
        let covering = self
            .files
            .iter()
            .filter(|file| file.covers_metaobject(metaobject));
        covering.map(LoadedFile::description).collect()
    }

    pub fn metaobject_field(&self, metaobject: &str, field: &str) -> Answer {
        let mut answers = Vec::new();
        for file in &self.files {
            let fields = file.contents.metaobjects.get(metaobject);
            answers.push(match fields.and_then(|fields| fields.get(field)) {
                Some(definition) => Answer::Defined(definition.clone()),
                None => file.answer_for_missing(file.covers_metaobject(metaobject)),
            });
        }
        combine(answers)
    }

    /// The definition that all files agree on.
    pub fn definition(&self, field: &FieldName) -> Option<Definition> {
        let answer = match field {
            FieldName::Metafield {
                kind,
                namespace,
                key,
            } => self.metafield(kind, namespace, key),
            FieldName::MetaobjectField { metaobject, field } => {
                self.metaobject_field(metaobject, field)
            }
        };
        match answer {
            Answer::Defined(definition) => Some(definition),
            _ => None,
        }
    }

    /// The values that it can have, or an empty set when the files give no choices. Nothing
    /// when the files that have it differ, also when only one of them gives choices.
    pub fn choices(&self, field: &FieldName) -> Option<BTreeSet<String>> {
        let having = self.files.iter().filter_map(|file| file.definition(field));
        let mut in_each_file = having.map(|definition| definition.choices.unwrap_or_default());
        let first = in_each_file.next().unwrap_or_default();
        in_each_file.all(|other| other == first).then_some(first)
    }

    /// The files that have it, described as in `files_covering`.
    pub fn files_with(&self, field: &FieldName) -> Vec<String> {
        let files = self.files.iter();
        let having = files.filter(|file| file.definition(field).is_some());
        having.map(LoadedFile::description).collect()
    }

    /// One message for each metafield, and each field of a metaobject, that has different
    /// types in two files.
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
                        first_file.name, definition.type_name, file.name
                    ));
                }
            }
        }
        messages
    }
}

fn read_file(folder: &Path, name: &str) -> Result<DefinitionFile, String> {
    let text = read_text(folder, name)?;
    // Some editors on Windows put a byte order mark at the start, which isn't JSON.
    let text = text.trim_start_matches('\u{feff}');
    let contents = if Path::new(name).ends_with(SHOPIFY_FILE) {
        from_shopify_metafields(text)
    } else {
        DefinitionFile::from_text(text)
    };
    contents.map_err(|error: Error| error.to_string())
}

impl LoadedFile {
    /// Whether a metafield that isn't in the file doesn't exist, as far as the file knows.
    fn covers(&self, kind: &str, namespace: &str) -> bool {
        let read = &self.contents.read;
        // Not everything with metafields has definitions: `app` and `shop.brand` don't.
        is_owner_kind(kind)
            && (read.namespaces.contains(namespace)
                || read.metafields.contains(kind) && !belongs_to_an_app(namespace))
    }

    /// The same for a type of metaobject. One that's in the file has all of its fields there.
    fn covers_metaobject(&self, metaobject: &str) -> bool {
        self.contents.metaobjects.contains_key(metaobject)
            || self.contents.read.metaobjects
                && !belongs_to_an_app(metaobject)
                && !is_standard_metaobject(metaobject)
    }

    fn keys(&self, kind: &str, namespace: &str) -> BTreeMap<String, Definition> {
        let namespaces = self.contents.metafields.get(kind);
        let keys = namespaces.and_then(|namespaces| namespaces.get(namespace));
        keys.cloned().unwrap_or_default()
    }

    fn definition(&self, field: &FieldName) -> Option<Definition> {
        match field {
            FieldName::Metafield {
                kind,
                namespace,
                key,
            } => self.keys(kind, namespace).remove(key),
            FieldName::MetaobjectField { metaobject, field } => {
                let fields = self.contents.metaobjects.get(metaobject)?;
                fields.get(field).cloned()
            }
        }
    }

    fn description(&self) -> String {
        let mut notes = Vec::new();
        if let Some(source) = &self.contents.source {
            notes.push(format!("from {source}"));
        }
        if self.contents.reduced {
            let note = "it holds only the names that some code used when it was made";
            notes.push(note.to_string());
        }
        if notes.is_empty() {
            return self.name.clone();
        }
        format!("{} ({})", self.name, notes.join("; "))
    }

    fn answer_for_missing(&self, was_read: bool) -> Answer {
        if !was_read {
            Answer::NotRead
        } else if self.contents.reduced {
            Answer::NotInReducedFile
        } else {
            Answer::NotDefined
        }
    }
}

/// Shopify gives the names an app reserved this form. The app can hide those definitions from
/// other logins, and Shopify then answers as if they don't exist. In its own code the app can
/// write `$app` for the start of the name, which no file has.
pub fn belongs_to_an_app(name: &str) -> bool {
    name.starts_with("app--") || name == "$app" || name.starts_with("$app:")
}

/// Whether it's one of the types that Shopify defined itself. A store can use those without
/// having their definitions: a metafield can point to one that isn't in Shopify's answer, and
/// a setting can have one that the store didn't turn on.
/// <https://shopify.dev/docs/apps/build/metaobjects/list-of-standard-definitions>
pub fn is_standard_metaobject(name: &str) -> bool {
    name.starts_with("shopify--") || name == "product_review"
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
            (Answer::NotInReducedFile, _) | (_, Answer::NotInReducedFile) => {
                Answer::NotInReducedFile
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

/// For the tests of what uses definitions, from pairs of a file's name and its text.
#[cfg(test)]
pub fn definitions_of(texts: &[(&str, &str)]) -> Definitions {
    let files = texts.iter().map(|(name, text)| LoadedFile {
        name: name.to_string(),
        contents: DefinitionFile::from_text(text).unwrap(),
    });
    Definitions {
        files: files.collect(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    /// Writes one file per text into a folder of its own and loads them together.
    fn load(test: &str, texts: &[&str]) -> Result<Definitions, Problem> {
        let folder = std::env::temp_dir().join(format!("gate-{test}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut names = Vec::new();
        for (index, text) in texts.iter().enumerate() {
            let name = format!("{index}.json");
            fs::write(folder.join(&name), text).unwrap();
            names.push(name);
        }
        let definitions = Definitions::load(&folder, &names);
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
    fn a_byte_order_mark_is_not_part_of_the_file() {
        let definitions = load("mark", &[&format!("\u{feff}{STORE}")]).unwrap();
        let width = definitions.metafield("product", "custom", "width");
        assert_eq!(type_of(width), "number_integer");
    }

    #[test]
    fn two_types_for_one_name_are_a_conflict_that_names_both_files() {
        let other_name = STORE.replace(
            r#""name": { "type": "single_line_text_field" }"#,
            r#""name": { "type": "json" }"#,
        );
        let definitions = load("conflict", &[STORE, APP, STORE, &other_name]).unwrap();

        assert_eq!(
            definitions.metafield("product", "custom", "width"),
            Answer::Conflict
        );
        assert_eq!(
            definitions.metaobject_field("author", "name"),
            Answer::Conflict
        );
        let conflicts = definitions.conflicts();
        assert_eq!(conflicts.len(), 2, "{conflicts:?}");
        for part in ["product.metafields.custom.width", "0.json", "1.json"] {
            assert!(conflicts[0].contains(part), "{conflicts:?}");
        }
        for part in ["metaobjects.author: name", "0.json", "3.json"] {
            assert!(conflicts[1].contains(part), "{conflicts:?}");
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
            assert!(answer == Answer::NotInReducedFile, "{answer:?}");
        }
        let nothing = Definitions::default();
        assert_eq!(nothing.metaobject_field("author", "name"), Answer::NotRead);
    }

    #[test]
    fn a_name_missing_from_a_full_and_a_reduced_file_may_be_in_the_reduced_one() {
        let reduced = APP.replace("\"reduced\": false", "\"reduced\": true");
        for (test, files) in [
            ("full-first", [STORE, &reduced]),
            ("reduced-first", [&reduced, STORE]),
        ] {
            let definitions = load(test, &files).unwrap();

            let missing = definitions.metafield("product", "custom", "x");
            assert_eq!(missing, Answer::NotInReducedFile);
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
        let standard_type = store.metaobject_field("shopify--size", "x");
        assert_eq!(standard_type, Answer::NotRead);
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
        let missing = Definitions::load(Path::new("."), &["no-such-file.json".to_string()]);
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
            let message = result.err().unwrap().message;
            assert!(message.contains(expected), "{message}");
        }
    }
}

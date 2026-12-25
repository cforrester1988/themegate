//! `gate definitions import`: makes the project's definitions file from saved results.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;

use crate::core::error::Error;
use crate::core::model::definition_file::DefinitionFile;
use crate::core::model::shopify_metafields;
use crate::definitions::convert;
use crate::definitions::convert::TypesById;
use crate::definitions::pages;
use crate::definitions::pages::Joined;
use crate::definitions::saved_result;
use crate::definitions::saved_result::Connection;
use crate::definitions::saved_result::Node;
use crate::definitions::saved_result::Page;

/// The name the metaobjects have in the query, beside the kinds of owner.
const METAOBJECTS: &str = "metaobjects";

/// Returns what to tell the user. Nothing is written unless everything could be read.
pub fn import(paths: &[PathBuf], output: &Path) -> Result<String, Error> {
    let mut results = Vec::new();
    for path in paths {
        let text = fs::read_to_string(path)
            .map_err(|error| Error::new(format!("Can't read {}: {error}", path.display())))?;
        // Some programs on Windows save a byte order mark before the text.
        let text = text.trim_start_matches('\u{feff}');
        let saved: Value = serde_json::from_str(text).map_err(|error| {
            let commands = if path.ends_with("metafields.json") {
                "\n\n  shopify theme metafields pull\n"
            } else {
                saved_result::SAVE_COMMANDS
            };
            Error::new(format!(
                "{} is broken JSON ({error}). Save it again with:{commands}",
                path.display()
            ))
        })?;

        if is_definitions_file(&saved) {
            return Err(Error::new(format!(
                "{} is already a definitions file, so it doesn't need importing",
                path.display()
            )));
        }
        if is_shopify_metafields(&saved) {
            if paths.len() > 1 {
                return Err(Error::new(format!(
                    "{} is Shopify's own metafields file. Import it alone, with its own --output",
                    path.display()
                )));
            }
            let file = shopify_metafields::from_shopify_metafields(text)
                .map_err(|error| in_file(path, &error))?;
            if file.read.metafields.is_empty() {
                // It would replace a good file by one that knows nothing.
                return Err(Error::new(format!(
                    "{}: it holds no definitions. Shopify's CLI writes an empty file when it \
                     couldn't fetch them, so run `shopify theme metafields pull` again",
                    path.display()
                )));
            }
            file.write(output)?;
            return Ok(summary(&file, output));
        }
        results.push(saved_result::read_page(saved).map_err(|error| in_file(path, &error))?);
    }

    let store = only_store(&results)?;
    let lists = group_by_list(results);
    let file = join_lists(store, &lists, paths)?;
    file.write(output)?;
    Ok(summary(&file, output))
}

fn in_file(path: &Path, error: &Error) -> Error {
    Error::new(format!("{}: {error}", path.display()))
}

fn is_definitions_file(saved: &Value) -> bool {
    saved.get("version").is_some() && saved.get("read").is_some()
}

/// Shopify's file is an object with a list for each kind of owner.
fn is_shopify_metafields(saved: &Value) -> bool {
    let lists = saved.as_object().filter(|lists| !lists.is_empty());
    // A failed query answers with a list too, called `errors`.
    lists.is_some_and(|lists| lists.values().all(Value::is_array) && !lists.contains_key("errors"))
}

fn only_store(results: &[Page]) -> Result<String, Error> {
    let mut stores: Vec<&str> = Vec::new();
    for page in results {
        stores.push(&page.store.myshopify_domain);
    }
    stores.sort();
    stores.dedup();
    if stores.len() > 1 {
        return Err(Error::new(format!(
            "The files come from more than one store: {}. Import one store at a time, each with \
             its own --output",
            stores.join(", ")
        )));
    }
    Ok(stores.concat())
}

/// Puts the pages of each list together: one list for each kind of owner, and the metaobjects.
fn group_by_list(results: Vec<Page>) -> BTreeMap<String, Vec<Connection>> {
    let mut lists: BTreeMap<String, Vec<Connection>> = BTreeMap::new();
    for page in results {
        for (kind, connection) in page.metafields {
            lists.entry(kind).or_default().push(connection);
        }
        if let Some(connection) = page.metaobjects {
            let metaobjects = lists.entry(METAOBJECTS.to_string()).or_default();
            metaobjects.push(connection);
        }
    }
    lists
}

fn join_lists(
    store: String,
    lists: &BTreeMap<String, Vec<Connection>>,
    paths: &[PathBuf],
) -> Result<DefinitionFile, Error> {
    if lists.is_empty() {
        return Err(Error::new(
            "The files hold no definitions, because the query asked for none. \
             `gate definitions query` prints the whole query",
        ));
    }

    let mut complete: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    // Sorted, so the command for the next page is always the same.
    let mut variables: BTreeMap<String, Value> = BTreeMap::new();
    let mut is_missing_a_page = false;
    for (name, connections) in lists {
        match pages::join(connections)? {
            Joined::Complete(nodes) => {
                complete.insert(name.clone(), nodes);
            }
            Joined::Missing { after } => {
                is_missing_a_page = true;
                if let Some(cursor) = after {
                    variables.insert(name.clone(), Value::String(cursor));
                }
            }
        }
    }
    if is_missing_a_page {
        // Keeping the size the user chose keeps the query as cheap as it was.
        if let Some(size) = page_size(lists) {
            variables.insert("pageSize".to_string(), Value::from(size));
        }
        return Err(missing_page(&store, variables, paths));
    }
    build_file(store, complete)
}

/// Only a page with another one after it is sure to be full.
fn page_size(lists: &BTreeMap<String, Vec<Connection>>) -> Option<usize> {
    let connections = lists.values().flatten();
    let full = connections.filter(|page| page.page_info.has_next_page);
    full.map(|page| page.edges.len()).max()
}

fn build_file(
    store: String,
    mut complete: BTreeMap<String, Vec<Node>>,
) -> Result<DefinitionFile, Error> {
    let mut file = DefinitionFile::new(Some(store));
    let mut types = TypesById::new();
    if let Some(nodes) = complete.remove(METAOBJECTS) {
        types = convert::metaobject_types(&nodes)?;
        convert::add_metaobjects(&mut file, &nodes, &types)?;
    }
    for (kind, nodes) in &complete {
        convert::add_metafields(&mut file, kind, nodes, &types)?;
    }
    Ok(file)
}

fn missing_page(store: &str, variables: BTreeMap<String, Value>, paths: &[PathBuf]) -> Error {
    // Saving over a page that is already there would lose it.
    let mut number = paths.len() + 1;
    while Path::new(&format!("definitions-{number}.json")).exists() {
        number += 1;
    }
    let same_size = if variables.contains_key("pageSize") {
        ""
    } else {
        "If you set a pageSize for the other files, add the same one to the variables.\n\n"
    };
    Error::new(format!(
        "The store has more definitions than these files hold. Save the next page, with the \
         query file you used before:\n\n  \
         shopify store execute --store {} --query-file definitions.graphql --variables {} \
         --output-file definitions-{number}.json --json\n\n{same_size}\
         Then import all the saved files together, the new one included. If you get this message \
         again for the same page, a definition was deleted in between: delete the saved files and start \
         again with the first page",
        shell_quoted(store),
        shell_quoted(&serde_json::json!(variables).to_string()),
    ))
}

/// The text comes from a saved file, so it mustn't be able to end the quotes.
fn shell_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn summary(file: &DefinitionFile, output: &Path) -> String {
    let mut metafields = 0;
    for namespaces in file.metafields.values() {
        metafields += namespaces.values().map(BTreeMap::len).sum::<usize>();
    }
    let kinds: Vec<&str> = file.read.metafields.iter().map(String::as_str).collect();
    let metafields = if kinds.is_empty() {
        "Metafields weren't read.".to_string()
    } else {
        format!(
            "Metafields: {metafields}, for these kinds of owner: {}.",
            kinds.join(", ")
        )
    };
    let metaobjects = if file.read.metaobjects {
        format!("Metaobjects: {}.", file.metaobjects.len())
    } else {
        "Metaobjects weren't read.".to_string()
    };
    format!("Wrote {}.\n{metafields}\n{metaobjects}\n", output.display())
}

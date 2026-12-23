//! Reads `.shopify/metafields.json`, the file `shopify theme metafields pull` writes.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::core::error::Error;
use crate::core::model::definition_file::Definition;
use crate::core::model::definition_file::DefinitionFile;

#[derive(Deserialize)]
struct Metafield {
    namespace: String,
    key: String,
    #[serde(rename = "type")]
    field_type: MetafieldType,
}

#[derive(Deserialize)]
struct MetafieldType {
    name: String,
}

/// The file knows types only: no metaobjects, choices, reference targets or limits.
pub fn from_shopify_metafields(text: &str) -> Result<DefinitionFile, Error> {
    let kinds: BTreeMap<String, Vec<Metafield>> = serde_json::from_str(text)
        .map_err(|error| Error::new(format!("it isn't Shopify's metafields file: {error}")))?;

    let mut file = DefinitionFile::new(None);
    for (kind, metafields) in kinds {
        // Shopify's CLI also writes an empty list when it couldn't fetch a kind.
        if metafields.is_empty() {
            continue;
        }
        file.read.metafields.insert(kind.clone());
        let namespaces = file.metafields.entry(kind).or_default();
        for metafield in metafields {
            let definition = Definition {
                type_name: metafield.field_type.name,
                ..Definition::default()
            };
            namespaces
                .entry(metafield.namespace)
                .or_default()
                .insert(metafield.key, definition);
        }
    }
    if file.read.metafields.is_empty() {
        return Err(Error::new(
            "it holds no definitions. Shopify's CLI writes an empty file when it couldn't fetch \
             them, so run `shopify theme metafields pull` again",
        ));
    }
    Ok(file)
}

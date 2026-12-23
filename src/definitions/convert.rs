//! Turns the definitions in Shopify's answer into the ones our file holds.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::core::error::Error;
use crate::core::model::definition_file::Definition;
use crate::core::model::definition_file::DefinitionFile;
use crate::definitions::saved_result::Node;

#[derive(Deserialize)]
struct Metafield {
    namespace: String,
    key: String,
    #[serde(rename = "type")]
    value_type: ValueType,
    validations: Vec<Validation>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Metaobject {
    #[serde(rename = "type")]
    name: String,
    field_definitions: Vec<Field>,
}

#[derive(Deserialize)]
struct Field {
    key: String,
    #[serde(rename = "type")]
    value_type: ValueType,
    validations: Vec<Validation>,
}

#[derive(Deserialize)]
struct ValueType {
    name: String,
}

#[derive(Deserialize)]
struct Validation {
    name: String,
    value: Option<String>,
}

/// The type of each metaobject definition by its ID, because references are given as IDs.
pub type TypesById = BTreeMap<String, String>;

pub fn metaobject_types(nodes: &[Node]) -> Result<TypesById, Error> {
    let mut types = TypesById::new();
    for node in nodes {
        let metaobject: Metaobject = details_of(node)?;
        types.insert(node.id.clone(), metaobject.name);
    }
    Ok(types)
}

pub fn add_metafields(
    file: &mut DefinitionFile,
    kind: &str,
    nodes: &[Node],
    types: &TypesById,
) -> Result<(), Error> {
    file.read.metafields.insert(kind.to_string());
    let namespaces = file.metafields.entry(kind.to_string()).or_default();
    for node in nodes {
        let metafield: Metafield = details_of(node)?;
        let definition = definition(metafield.value_type, metafield.validations, types)?;
        let keys = namespaces.entry(metafield.namespace).or_default();
        keys.insert(metafield.key, definition);
    }
    Ok(())
}

pub fn add_metaobjects(
    file: &mut DefinitionFile,
    nodes: &[Node],
    types: &TypesById,
) -> Result<(), Error> {
    file.read.metaobjects = true;
    for node in nodes {
        let metaobject: Metaobject = details_of(node)?;
        let fields = file.metaobjects.entry(metaobject.name).or_default();
        for field in metaobject.field_definitions {
            let definition = definition(field.value_type, field.validations, types)?;
            fields.insert(field.key, definition);
        }
    }
    Ok(())
}

fn details_of<T: DeserializeOwned>(node: &Node) -> Result<T, Error> {
    serde_json::from_value(node.details.clone())
        .map_err(|error| Error::new(format!("Can't read the definition {}: {error}", node.id)))
}

/// Shopify writes every rule's value as text, and lists as JSON inside that text.
fn definition(
    value_type: ValueType,
    validations: Vec<Validation>,
    types: &TypesById,
) -> Result<Definition, Error> {
    let mut definition = Definition {
        type_name: value_type.name,
        ..Definition::default()
    };
    for validation in validations {
        let Some(value) = validation.value else {
            continue;
        };
        let failed = |error: serde_json::Error| {
            Error::new(format!(
                "Can't read the rule `{}` with the value `{value}`: {error}",
                validation.name
            ))
        };
        match validation.name.as_str() {
            "choices" => {
                definition.choices = Some(serde_json::from_str(&value).map_err(failed)?);
            }
            "list.min" => {
                definition.list_min = Some(serde_json::from_str(&value).map_err(failed)?);
            }
            "list.max" => {
                definition.list_max = Some(serde_json::from_str(&value).map_err(failed)?);
            }
            "metaobject_definition_type" => {
                definition.metaobjects = Some(BTreeSet::from([value]));
            }
            "metaobject_definition_types" => {
                definition.metaobjects = Some(serde_json::from_str(&value).map_err(failed)?);
            }
            "metaobject_definition_id" => {
                let targets = types_of(&[value], types);
                definition.metaobjects = definition.metaobjects.or(targets);
            }
            "metaobject_definition_ids" => {
                let ids: Vec<String> = serde_json::from_str(&value).map_err(failed)?;
                let targets = types_of(&ids, types);
                definition.metaobjects = definition.metaobjects.or(targets);
            }
            // The other rules, such as a pattern or a largest number, aren't used by any check.
            _ => {}
        }
    }
    Ok(definition)
}

/// All of the types, or `None` when one ID isn't among the metaobjects that were read.
/// A list with one left out would look complete.
fn types_of(ids: &[String], types: &TypesById) -> Option<BTreeSet<String>> {
    ids.iter().map(|id| types.get(id).cloned()).collect()
}

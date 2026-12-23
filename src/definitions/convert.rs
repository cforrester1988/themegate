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

const NEXT_STEP: &str = "Save the result again. If this comes back, Shopify's form has changed and \
                         gate needs an update";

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
        let name = format!(
            "{kind}.metafields.{}.{}",
            metafield.namespace, metafield.key
        );
        let definition =
            read_definition(&name, metafield.value_type, metafield.validations, types)?;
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
        let mut fields = BTreeMap::new();
        for field in metaobject.field_definitions {
            let name = format!("metaobjects.{}: {}", metaobject.name, field.key);
            let definition = read_definition(&name, field.value_type, field.validations, types)?;
            fields.insert(field.key, definition);
        }
        file.metaobjects.insert(metaobject.name, fields);
    }
    Ok(())
}

fn details_of<T: DeserializeOwned>(node: &Node) -> Result<T, Error> {
    serde_json::from_value(node.details.clone())
        .map_err(|error| Error::new(format!("Can't read {}: {error}. {NEXT_STEP}", node.id)))
}

/// Shopify writes every rule's value as text, and lists as JSON inside that text.
fn read_definition(
    name: &str,
    value_type: ValueType,
    validations: Vec<Validation>,
    types: &TypesById,
) -> Result<Definition, Error> {
    let mut definition = Definition {
        type_name: value_type.name,
        ..Definition::default()
    };
    // Shopify can give a target both by type and by ID. The type needs no lookup, so it wins
    // over an ID, which gives nothing for a metaobject that isn't in the result.
    for validation in validations {
        let Some(value) = validation.value else {
            continue;
        };
        let failed = |error: serde_json::Error| {
            Error::new(format!(
                "Can't read the rule `{}` of `{name}`, which is `{value}`: {error}. {NEXT_STEP}",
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

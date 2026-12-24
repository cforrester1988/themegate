//! What Shopify's list leaves out or gets wrong, from `corrections.json`. Each entry
//! there has a link to a proof, and goes away once Shopify's own list is right. One
//! marked `doubtful` has no proof, only a link to where the doubt comes from.

use serde::Deserialize;

use crate::core::objects::list::ObjectList;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::shopify::type_names::read_type_name;

#[derive(Deserialize)]
pub struct Corrections {
    missing_properties: Vec<MissingProperty>,
    wrong_types: Vec<WrongType>,
    wrong_variables: Vec<WrongVariable>,
    wrong_filter_results: Vec<WrongFilterResult>,
    stands_for: Vec<StandsFor>,
    incomplete_objects: Vec<IncompleteObject>,
}

#[derive(Deserialize)]
struct MissingProperty {
    object: String,
    property: String,
    /// As in a `{% doc %}`: `number`, `product` or `product[]`. `untyped` when that isn't
    /// known.
    #[serde(rename = "type")]
    type_name: String,
    /// Whether nothing settles if the property exists.
    #[serde(default)]
    doubtful: bool,
}

#[derive(Deserialize)]
struct WrongType {
    object: String,
    property: String,
    /// What Shopify's list has. With anything else there, the correction isn't used.
    instead_of: String,
    /// `untyped` when the right one isn't known. An object that Shopify's list doesn't
    /// have, such as `tag`, says what it is but leaves its properties unknown.
    #[serde(rename = "type")]
    type_name: String,
}

/// For a variable such as `current_tags`, which has the name of an object but holds a list.
#[derive(Deserialize)]
struct WrongVariable {
    variable: String,
    instead_of: String,
    #[serde(rename = "type")]
    type_name: String,
}

#[derive(Deserialize)]
struct WrongFilterResult {
    filter: String,
    instead_of: String,
    /// `untyped` also for a filter of the same family as one that's proven wrong.
    #[serde(rename = "type")]
    type_name: String,
}

/// An object that can really be any of these, so it has their properties too.
#[derive(Deserialize)]
struct StandsFor {
    object: String,
    objects: Vec<String>,
}

/// An object with properties that Shopify's list doesn't have, and nobody knows them all.
#[derive(Deserialize)]
struct IncompleteObject {
    object: String,
}

impl Corrections {
    pub fn read() -> Result<Corrections, String> {
        Corrections::from_json(include_str!("corrections.json"))
    }

    fn from_json(text: &str) -> Result<Corrections, String> {
        serde_json::from_str(text).map_err(|error| format!("corrections.json: {error}"))
    }

    /// Corrects the list. Returns the entries that no longer fit it and weren't used,
    /// because Shopify has changed that part of the list.
    pub fn apply(&self, list: &mut ObjectList) -> Vec<String> {
        let mut outdated = Vec::new();
        for entry in &self.missing_properties {
            if !add_property(list, entry) {
                outdated.push(format!("{}.{}", entry.object, entry.property));
            }
        }
        for entry in &self.wrong_types {
            let properties = list.objects.get_mut(&entry.object);
            let earlier = properties.and_then(|object| object.properties.get_mut(&entry.property));
            if !change_type(earlier, &entry.instead_of, &entry.type_name) {
                outdated.push(format!("{}.{}", entry.object, entry.property));
            }
        }
        for entry in &self.wrong_variables {
            let object = list.objects.get_mut(&entry.variable);
            let earlier = object.map(|object| &mut object.variable);
            if !change_type(earlier, &entry.instead_of, &entry.type_name) {
                outdated.push(entry.variable.clone());
            }
        }
        for entry in &self.wrong_filter_results {
            let earlier = list.filters.get_mut(&entry.filter);
            if !change_type(earlier, &entry.instead_of, &entry.type_name) {
                outdated.push(entry.filter.clone());
            }
        }
        for entry in &self.stands_for {
            if !add_properties_of(list, &entry.object, &entry.objects) {
                outdated.push(entry.object.clone());
            }
        }
        for entry in &self.incomplete_objects {
            match list.objects.get_mut(&entry.object) {
                Some(object) => object.is_incomplete = true,
                None => outdated.push(entry.object.clone()),
            }
        }
        outdated
    }
}

fn type_in_entry(type_name: &str) -> Type {
    match read_type_name(type_name) {
        Some(name) => Type::from_written(&name),
        None => Type::Unknown(Reason::NoTypeInList),
    }
}

/// Whether the list didn't have the property yet.
fn add_property(list: &mut ObjectList, entry: &MissingProperty) -> bool {
    let Some(object) = list.objects.get_mut(&entry.object) else {
        return false;
    };
    if object.properties.contains_key(&entry.property) {
        return false;
    }
    if entry.doubtful {
        object.doubtful.insert(entry.property.clone());
    } else {
        let its_type = type_in_entry(&entry.type_name);
        object.properties.insert(entry.property.clone(), its_type);
    }
    true
}

/// Whether the list still had the wrong type.
fn change_type(in_list: Option<&mut Type>, instead_of: &str, type_name: &str) -> bool {
    match in_list {
        Some(earlier) if *earlier == type_in_entry(instead_of) => {
            *earlier = type_in_entry(type_name);
            true
        }
        _ => false,
    }
}

/// Whether `object` got any property from the others that it didn't have.
fn add_properties_of(list: &mut ObjectList, object: &str, others: &[String]) -> bool {
    let mut found = Vec::new();
    for other in others {
        if let Some(other) = list.objects.get(other) {
            found.extend(other.properties.clone());
        }
    }
    let Some(object) = list.objects.get_mut(object) else {
        return false;
    };
    let count_before = object.properties.len();
    for (name, its_type) in found {
        let combined = match object.properties.remove(&name) {
            Some(earlier) => Type::one_of(vec![earlier, its_type]),
            None => its_type,
        };
        object.properties.insert(name, combined);
    }
    object.properties.len() > count_before
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Corrections;
    use crate::core::objects::list::ObjectList;
    use crate::core::objects::list::Property;
    use crate::core::objects::types::Type;
    use crate::core::shopify::docset::read_docset;

    fn list_without_corrections() -> ObjectList {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data");
        ObjectList::without_corrections(read_docset(&folder).unwrap()).unwrap()
    }

    /// When this fails after an update of the reference list, Shopify has caught up: take
    /// the entry out.
    #[test]
    fn every_correction_is_still_needed() {
        let corrections = Corrections::read().unwrap();
        let mut list = list_without_corrections();
        assert_eq!(corrections.apply(&mut list), Vec::<String>::new());
    }

    #[test]
    fn a_correction_that_no_longer_fits_is_noticed_and_not_used() {
        let corrections = r#"{
            "missing_properties": [
                { "object": "product", "property": "title", "type": "string" },
                { "object": "wrong", "property": "title", "type": "string" }
            ],
            "wrong_types": [{
                "object": "product", "property": "vendor",
                "instead_of": "number", "type": "untyped"
            }],
            "wrong_variables": [
                { "variable": "current_tags", "instead_of": "number", "type": "untyped" }
            ],
            "wrong_filter_results": [
                { "filter": "upcase", "instead_of": "number", "type": "untyped" }
            ],
            "stands_for": [{ "object": "product", "objects": ["product"] }],
            "incomplete_objects": [{ "object": "missing" }]
        }"#;
        let corrections = Corrections::from_json(corrections).unwrap();
        let mut list = list_without_corrections();
        let outdated = corrections.apply(&mut list);
        let expected = [
            "product.title",
            "wrong.title",
            "product.vendor",
            "current_tags",
            "upcase",
            "product",
            "missing",
        ];
        assert_eq!(outdated, expected);
        let vendor = list.property("product", "vendor");
        assert_eq!(vendor, Property::Exists(Type::Text));
    }
}

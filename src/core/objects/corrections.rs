//! What Shopify's list leaves out, from `corrections.json`. Each entry there has a
//! link to a proof, and goes away once Shopify's own list has the property.

use serde::Deserialize;

use crate::core::objects::list::ObjectList;
use crate::core::objects::list::written_type;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::shopify::type_names::read_type_name;

#[derive(Deserialize)]
pub struct Corrections {
    missing_properties: Vec<PropertyType>,
    /// `untyped` stands for a type that isn't known. The color filters without a proof of
    /// their own have it, because two others give a color where Shopify's list has a text.
    wrong_types: Vec<PropertyType>,
    wrong_filter_results: Vec<FilterResult>,
    stands_for: Vec<StandsFor>,
}

#[derive(Deserialize)]
struct PropertyType {
    object: String,
    property: String,
    /// As in a `{% doc %}`: `number`, `product` or `product[]`.
    #[serde(rename = "type")]
    type_name: String,
}

#[derive(Deserialize)]
struct FilterResult {
    filter: String,
    #[serde(rename = "type")]
    type_name: String,
}

/// An object that can really be any of these, so it has their properties too.
#[derive(Deserialize)]
struct StandsFor {
    object: String,
    objects: Vec<String>,
}

impl Corrections {
    pub fn read() -> Result<Corrections, String> {
        Corrections::from_json(include_str!("corrections.json"))
    }

    fn from_json(text: &str) -> Result<Corrections, String> {
        serde_json::from_str(text).map_err(|error| format!("corrections.json: {error}"))
    }

    /// Corrects the list. Returns the entries that changed nothing, because the list has
    /// it right already or doesn't have the object.
    pub fn apply(&self, list: &mut ObjectList) -> Vec<String> {
        let mut useless = Vec::new();
        for entry in &self.missing_properties {
            if !add_property(list, entry) {
                useless.push(format!("{}.{}", entry.object, entry.property));
            }
        }
        for entry in &self.wrong_types {
            let properties = list.objects.get_mut(&entry.object);
            let earlier = properties.and_then(|object| object.properties.get_mut(&entry.property));
            if !change_type(earlier, &entry.type_name) {
                useless.push(format!("{}.{}", entry.object, entry.property));
            }
        }
        for entry in &self.wrong_filter_results {
            if !change_type(list.filters.get_mut(&entry.filter), &entry.type_name) {
                useless.push(entry.filter.clone());
            }
        }
        for entry in &self.stands_for {
            if !add_properties_of(list, &entry.object, &entry.objects) {
                useless.push(entry.object.clone());
            }
        }
        useless
    }
}

fn type_in_entry(type_name: &str) -> Type {
    match read_type_name(type_name) {
        Some(name) => written_type(&name),
        None => Type::Unknown(Reason::NoTypeInList),
    }
}

/// Whether the property was added.
fn add_property(list: &mut ObjectList, entry: &PropertyType) -> bool {
    let Some(object) = list.objects.get_mut(&entry.object) else {
        return false;
    };
    if object.properties.contains_key(&entry.property) {
        return false;
    }
    let its_type = type_in_entry(&entry.type_name);
    object.properties.insert(entry.property.clone(), its_type);
    true
}

/// Whether there was another type before.
fn change_type(in_list: Option<&mut Type>, type_name: &str) -> bool {
    let right = type_in_entry(type_name);
    match in_list {
        Some(wrong) if *wrong != right => {
            *wrong = right;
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
    use crate::core::shopify::docset::read_docset;

    fn list_without_corrections() -> ObjectList {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data");
        ObjectList::without_corrections(read_docset(&folder).unwrap()).unwrap()
    }

    /// When this fails, Shopify's list has caught up: take the entry out.
    #[test]
    fn every_correction_is_still_needed() {
        let corrections = Corrections::read().unwrap();
        let mut list = list_without_corrections();
        assert_eq!(corrections.apply(&mut list), Vec::<String>::new());
    }

    #[test]
    fn a_correction_that_shopify_has_already_is_noticed() {
        let corrections = r#"{
            "missing_properties": [
                { "object": "product", "property": "title", "type": "string" },
                { "object": "wrong", "property": "title", "type": "string" }
            ],
            "wrong_types": [{ "object": "product", "property": "vendor", "type": "string" }],
            "wrong_filter_results": [{ "filter": "upcase", "type": "string" }],
            "stands_for": [{ "object": "product", "objects": ["product"] }]
        }"#;
        let corrections = Corrections::from_json(corrections).unwrap();
        let useless = corrections.apply(&mut list_without_corrections());
        let expected = [
            "product.title",
            "wrong.title",
            "product.vendor",
            "upcase",
            "product",
        ];
        assert_eq!(useless, expected);
    }
}

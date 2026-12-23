//! The project's definitions file: its format, and reading and writing it.
//! docs/definitions.md describes the format for apps that write it themselves.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::core::error::Error;

const VERSION: u32 = 1;

/// Shopify's CLI uses these names for the kinds of owner a metafield can have.
/// `variant`, `draft_order` and `cart_transform` are spelled differently in the Admin API.
const OWNER_KINDS: [&str; 25] = [
    "article",
    "blog",
    "cart_transform",
    "collection",
    "company",
    "company_location",
    "customer",
    "delivery_customization",
    "delivery_method",
    "delivery_option_generator",
    "discount",
    "draft_order",
    "fulfillment_constraint_rule",
    "gift_card_transaction",
    "location",
    "market",
    "order",
    "order_routing_location_rule",
    "page",
    "payment_customization",
    "product",
    "selling_plan",
    "shop",
    "validation",
    "variant",
];

// The maps and sets are the sorted kind, so the same definitions always give the same file.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefinitionFile {
    version: u32,
    /// The store or app the definitions came from, if that's known.
    pub source: Option<String>,
    /// True when the file holds only the names some code reads.
    pub reduced: bool,
    pub read: Coverage,
    /// Kind of owner, then namespace, then key.
    pub metafields: BTreeMap<String, BTreeMap<String, BTreeMap<String, Definition>>>,
    /// Metaobject type, then field.
    pub metaobjects: BTreeMap<String, BTreeMap<String, Definition>>,
}

/// What was read in full. Anything else is unknown, not empty.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    /// Kinds of owner whose metafields are all here.
    pub metafields: BTreeSet<String>,
    /// Namespaces whose metafields are all here, for every kind of owner. An app knows its own
    /// namespace, but not what else a store has.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub namespaces: BTreeSet<String>,
    pub metaobjects: bool,
}

/// The type of a metafield or a metaobject's field, and the rules for its value.
/// A rule that is `None` isn't known, so nothing may be concluded from it.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Definition {
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<BTreeSet<String>>,
    /// The types of metaobject a reference can point to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metaobjects: Option<BTreeSet<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_min: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_max: Option<u64>,
}

/// Only the version, so a file from another version isn't blamed for its other fields.
#[derive(Deserialize)]
struct VersionOnly {
    version: u32,
}

impl DefinitionFile {
    /// A file that has read nothing yet.
    pub fn new(source: Option<String>) -> DefinitionFile {
        DefinitionFile {
            version: VERSION,
            source,
            reduced: false,
            read: Coverage::default(),
            metafields: BTreeMap::new(),
            metaobjects: BTreeMap::new(),
        }
    }

    pub fn from_path(path: &Path) -> Result<DefinitionFile, Error> {
        let name = path.display();
        let text = fs::read_to_string(path).map_err(|error| {
            Error::new(format!("Can't read the definitions in {name}: {error}"))
        })?;
        let not_ours = |error| Error::new(format!("{name} isn't a definitions file: {error}"));

        let found: VersionOnly = serde_json::from_str(&text).map_err(not_ours)?;
        if found.version != VERSION {
            return Err(Error::new(format!(
                "{name} has format version {}, and this version of gate reads version {VERSION}",
                found.version
            )));
        }
        let file: DefinitionFile = serde_json::from_str(&text).map_err(not_ours)?;
        file.check()
            .map_err(|error| Error::new(format!("{name}: {error}")))?;
        Ok(file)
    }

    /// Writes the whole file or, when anything fails, leaves the old one as it was.
    pub fn write(&self, path: &Path) -> Result<(), Error> {
        self.check()?;
        let failed =
            |reason: String| Error::new(format!("Can't write {}: {reason}", path.display()));
        // A bare file name has an empty folder, which stands for the current one.
        if let Some(folder) = path.parent()
            && !folder.as_os_str().is_empty()
            && !folder.is_dir()
        {
            let folder = folder.display();
            return Err(failed(format!(
                "there's no folder {folder}. Create it and try again"
            )));
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| failed(error.to_string()))?;

        // Renaming replaces the old file in one step, so a full disk can't leave half a file.
        let mut unfinished = path.as_os_str().to_owned();
        unfinished.push(".tmp");
        let result =
            fs::write(&unfinished, text + "\n").and_then(|()| fs::rename(&unfinished, path));
        if let Err(error) = result {
            // It may not exist, and the first error is the one to report.
            let _ = fs::remove_file(&unfinished);
            return Err(failed(error.to_string()));
        }
        Ok(())
    }

    /// Every definition with the name it has in Liquid, or close to it.
    pub fn named_definitions(&self) -> Vec<(String, &Definition)> {
        let mut named = Vec::new();
        for (kind, namespaces) in &self.metafields {
            for (namespace, keys) in namespaces {
                for (key, definition) in keys {
                    named.push((format!("{kind}.metafields.{namespace}.{key}"), definition));
                }
            }
        }
        for (metaobject, fields) in &self.metaobjects {
            for (field, definition) in fields {
                named.push((format!("metaobjects.{metaobject}: {field}"), definition));
            }
        }
        named
    }

    /// Finds mistakes that would otherwise go unnoticed. A type that isn't known isn't one:
    /// Shopify adds new types.
    fn check(&self) -> Result<(), Error> {
        for kind in self.read.metafields.iter().chain(self.metafields.keys()) {
            if !OWNER_KINDS.contains(&kind.as_str()) {
                return Err(Error::new(format!(
                    "`{kind}` isn't a kind of metafield owner. Use one of: {}",
                    OWNER_KINDS.join(", ")
                )));
            }
        }
        for (name, definition) in self.named_definitions() {
            if definition.type_name.trim().is_empty() {
                return Err(Error::new(format!("`{name}` has no type")));
            }
        }
        Ok(())
    }
}

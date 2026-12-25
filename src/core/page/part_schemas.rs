//! The schemas of all sections and blocks of a theme.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::core::engine::part::Part;
use crate::core::page::schema::PartSchema;
use crate::core::page::schema::read_part_schema;
use crate::core::page::setting_values::SettingValues;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

/// By the file without its ending, such as `sections/header`.
pub struct PartSchemas {
    readable: BTreeMap<String, PartSchema>,
    broken: BTreeMap<String, Problem>,
}

impl PartSchemas {
    /// `files` has the text of the theme's Liquid files by path.
    pub fn read(files: &BTreeMap<String, String>) -> PartSchemas {
        let mut schemas = PartSchemas {
            readable: BTreeMap::new(),
            broken: BTreeMap::new(),
        };
        for (path, text) in files {
            if !path.starts_with("sections/") && !path.starts_with("blocks/") {
                continue;
            }
            let file = path.trim_end_matches(".liquid").to_string();
            match read_part_schema(path, text) {
                Ok(schema) => {
                    schemas.readable.insert(file, schema);
                }
                Err((line, reason)) => {
                    let message = format!(
                        "{path}:{line}: the schema can't be read, so this file wasn't rendered: \
                         {reason}"
                    );
                    let problem = Problem {
                        path: Some(path.clone()),
                        ..Problem::new(ProblemCode::UnreadableSchema, message)
                    };
                    schemas.broken.insert(file, problem);
                }
            }
        }
        schemas
    }

    /// Nothing when the theme has no such file, or its schema can't be read.
    pub fn get(&self, file: &str) -> Option<&PartSchema> {
        self.readable.get(file)
    }

    /// The files of all sections with a schema that can be read, such as `sections/header`.
    pub fn sections(&self) -> impl Iterator<Item = (&String, &PartSchema)> {
        self.readable
            .iter()
            .filter(|(file, _)| file.starts_with("sections/"))
    }

    pub fn is_broken(&self, file: &str) -> bool {
        self.broken.contains_key(file)
    }

    pub fn problems(&self) -> Vec<Problem> {
        self.broken.values().cloned().collect()
    }

    /// Every theme block as its schema makes it, by its type. A static block is like this
    /// until a merchant changes it.
    pub fn unchanged_blocks(&self, values: &mut SettingValues) -> BTreeMap<String, Part> {
        let mut blocks = BTreeMap::new();
        for (file, schema) in &self.readable {
            let Some(block_type) = file.strip_prefix("blocks/") else {
                continue;
            };
            let settings = values.read_all(&schema.settings, file, None, file);
            let mut part = Part {
                file: Some(file.clone()),
                element: schema.element.clone(),
                settings: settings.values,
                resources: settings.resources,
                ..Part::default()
            };
            let properties = &mut part.properties;
            properties.insert("type".to_string(), block_type.into());
            properties.insert("shopify_attributes".to_string(), Value::Null);
            blocks.insert(block_type.to_string(), part);
        }
        blocks
    }
}

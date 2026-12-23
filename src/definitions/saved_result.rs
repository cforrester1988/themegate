//! The shape of the query's result, as Shopify's CLI saves it with `--json`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::core::error::Error;

/// How to make a result that can be imported.
pub const SAVE_COMMANDS: &str = "\n\n  \
    gate definitions query > definitions.graphql\n  \
    shopify store execute --store <store>.myshopify.com --query-file definitions.graphql \
    --output-file definitions-1.json --json\n";

/// One run of the query.
#[derive(Debug, Deserialize)]
pub struct Page {
    pub store: Store,
    /// Absent when the user removed it from the query.
    pub metaobjects: Option<Connection>,
    /// Everything else in the result: one entry for each kind of owner.
    #[serde(flatten)]
    pub metafields: BTreeMap<String, Connection>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    pub myshopify_domain: String,
}

/// Shopify's word for one page of a longer list.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub page_info: PageInfo,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_previous_page: bool,
    pub has_next_page: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Edge {
    pub cursor: String,
    pub node: Node,
}

/// A metafield or metaobject definition. Joining pages only needs its ID.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(flatten)]
    pub details: Value,
}

/// Reads one page, or says why the file holds none.
pub fn read_page(mut saved: Value) -> Result<Page, Error> {
    // Shopify can send part of the data along with an error, so errors come first.
    if let Some(message) = error_message(&saved) {
        return Err(Error::new(format!(
            "Shopify answered with an error: {message}\n\
             If that's about access, log in again with `shopify store auth` and the scopes it \
             names, or remove the kinds you can't read from the query. Then save the result again"
        )));
    }
    // `saved["data"]` would panic here on a file that holds a list or plain text.
    let data = saved.get_mut("data").map(Value::take);
    serde_json::from_value(data.unwrap_or_default()).map_err(|error| {
        Error::new(format!(
            "it isn't a result of the query that `gate definitions query` prints ({error}). \
             Save it again with:{SAVE_COMMANDS}"
        ))
    })
}

/// GraphQL itself puts a list under `errors`. Shopify's CLI prints one object under `error`,
/// with that list inside its details.
fn error_message(saved: &Value) -> Option<String> {
    let places = [
        &saved["error"]["details"]["errors"],
        &saved["errors"],
        &saved["error"],
    ];
    for place in places {
        let first = match place {
            Value::Null => continue,
            Value::Array(errors) => match errors.first() {
                Some(error) => error,
                None => continue,
            },
            other => other,
        };
        let message = first["message"].as_str().or(first.as_str());
        return Some(message.map_or_else(|| first.to_string(), str::to_string));
    }
    None
}

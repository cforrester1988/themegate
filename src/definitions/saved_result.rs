//! The shape of the query's result, as Shopify's CLI saves it with `--json`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::core::error::Error;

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
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub page_info: PageInfo,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_previous_page: bool,
    pub has_next_page: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Edge {
    pub cursor: String,
    pub node: Node,
}

/// A metafield or metaobject definition. Joining pages only needs its ID.
#[derive(Debug, Clone, Deserialize)]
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
             Save it again with:\n\n  \
             gate definitions query > definitions.graphql\n  \
             shopify store execute --store <store>.myshopify.com --query-file definitions.graphql \
             --output-file definitions-1.json --json\n"
        ))
    })
}

/// GraphQL itself puts a list under `errors`. Shopify's CLI prints one object under `error`,
/// with that list inside its details.
fn error_message(saved: &Value) -> Option<String> {
    let from_api = [&saved["errors"], &saved["error"]["details"]["errors"]];
    for errors in from_api {
        if let Some(first) = errors.get(0) {
            let message = first["message"].as_str();
            return Some(message.unwrap_or("no reason given").to_string());
        }
    }
    if saved["errors"].is_null() && saved["error"].is_null() {
        return None;
    }
    let message = saved["error"]["message"].as_str();
    Some(message.unwrap_or("no reason given").to_string())
}

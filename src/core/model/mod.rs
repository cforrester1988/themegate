//! What each name in a theme stands for. Definitions are the first part.

pub mod definition_file;
#[allow(
    dead_code,
    reason = "the checks on metafields and metaobjects will be the first to use it"
)]
pub mod definitions;
pub mod shopify_metafields;

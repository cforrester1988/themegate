//! What each name in a theme stands for: its definitions and its settings.

pub mod definition_file;
#[allow(
    dead_code,
    reason = "the checks on metafields and metaobjects will be the first to use it"
)]
pub mod definitions;
mod given_names;
mod meanings;
pub mod setting_reads;
pub mod settings;
pub mod shopify_metafields;
pub mod theme;
pub mod undecided;

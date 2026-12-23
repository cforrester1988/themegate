//! What each name in a theme stands for: its definitions and its settings.

mod calls;
pub mod definition_file;
#[allow(
    dead_code,
    reason = "the checks on metafields and metaobjects will be the first to use it"
)]
pub mod definitions;
mod meanings;
pub mod setting_reads;
pub mod settings;
pub mod shopify_metafields;
pub mod theme;
#[allow(
    dead_code,
    reason = "the check for unknown properties will be the first to use it"
)]
pub mod typing;

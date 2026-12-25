//! What the modules share. Nothing in here may use a module.

pub mod baseline;
pub mod crash;
pub mod engine;
pub mod error;
pub mod message;
pub mod model;
#[allow(
    dead_code,
    reason = "type tracking uses it, and no check uses that yet"
)]
pub mod objects;
pub mod page;
pub mod project;
pub mod report;
pub mod shopify;
pub mod watch;

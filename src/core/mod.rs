//! What the modules share. Nothing in here may use a module.

pub mod baseline;
pub mod crash;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "gate render will be the first command to use it")
)]
pub mod engine;
pub mod error;
pub mod message;
pub mod model;
pub mod project;
pub mod report;
pub mod shopify;

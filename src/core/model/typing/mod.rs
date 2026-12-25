//! Finds out what type each name in a Liquid file has, and which properties are read
//! from it. A port of Shopify's type system, `TypeSystem.ts` in
//! packages/theme-language-server-common/src of Shopify/theme-tools at 2c67a54.
//!
//! It copies what Shopify's code does and not how: that looks up the last assignment
//! before a place, while this follows the file from top to bottom.

pub mod basis;
pub mod callers;
pub mod context;
mod expression;
mod first_type;
pub mod follow;
mod known_names;
mod known_texts;
mod metafields;
pub mod metaobjects;
pub mod names_given;
pub mod passed;
mod property;
pub mod property_reads;
mod snippet_call;
pub mod theme_types;
pub mod unclear_arguments;
pub mod with_callers;

#[cfg(test)]
mod caller_tests;
#[cfg(test)]
mod ported_tests;
#[cfg(test)]
pub mod test_themes;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod text_tests;

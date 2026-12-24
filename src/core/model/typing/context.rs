//! What type tracking needs to know besides the code itself.

use crate::core::model::definitions::Definitions;
use crate::core::model::meanings::Meanings;
use crate::core::model::settings::Settings;
use crate::core::objects::list::ObjectList;
use crate::core::shopify::liquid_file::LiquidFile;

pub struct Context<'a> {
    pub file: &'a LiquidFile,
    /// Tells which names other files give to this one.
    pub meanings: &'a Meanings,
    pub settings: &'a Settings,
    pub objects: &'a ObjectList,
    pub definitions: &'a Definitions,
}

//! What type tracking needs to know besides the code itself.

use crate::core::model::definitions::Definitions;
use crate::core::model::meanings::Meanings;
use crate::core::model::settings::Settings;
use crate::core::model::template_names::TemplateNames;
use crate::core::objects::list::ObjectList;
use crate::core::objects::types::Type;
use crate::core::shopify::liquid_file::LiquidFile;

pub struct Context<'a> {
    pub file: &'a LiquidFile,
    /// Tells which names other files give to this one.
    pub meanings: &'a Meanings,
    pub template_names: &'a TemplateNames,
    pub settings: &'a Settings,
    pub objects: &'a ObjectList,
    pub definitions: &'a Definitions,
    /// What `metaobject` holds as long as the file doesn't set it.
    pub metaobject: Type,
}

//! What type tracking needs to know besides the code itself.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::core::model::code_in_settings::CodeInSetting;
use crate::core::model::definitions::Definitions;
use crate::core::model::meanings::Meanings;
use crate::core::model::settings::Settings;
use crate::core::model::template_names::TemplateNames;
use crate::core::model::typing::names_given::NamesBySnippet;
use crate::core::model::typing::passed::Passed;
use crate::core::objects::list::ObjectList;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;
use crate::core::report::Place;
use crate::core::shopify::liquid_file::LiquidFile;

#[derive(Clone)]
pub struct Context<'a> {
    pub file: &'a LiquidFile,
    /// Where the code really is, when it's the value of a setting and `file` is made from it.
    pub in_setting: Option<CodeInSetting<'a>>,
    /// Tells which names other files give to this one.
    pub meanings: &'a Meanings,
    pub template_names: &'a TemplateNames,
    pub settings: &'a Settings,
    pub objects: &'a ObjectList,
    pub definitions: &'a Definitions,
    /// What `metaobject` holds as long as the file doesn't set it.
    pub metaobject: Type,
    /// The names that each snippet can get from the code that renders it.
    pub names_given: Rc<NamesBySnippet>,
    /// Whether it's a snippet and gate knows of a file that renders it.
    pub is_rendered: bool,
    /// What such files give its names. One that isn't here holds nothing.
    pub passed: BTreeMap<String, Passed>,
}

impl Context<'_> {
    pub fn place(&self, start: usize, end: usize) -> Place {
        match self.in_setting {
            Some(code) => code.setting.place(start, end, code.json),
            None => self.file.source.place(start, end),
        }
    }

    /// Whether the file can get this name from code that renders it, or declares it.
    pub fn can_get(&self, name: &str) -> bool {
        let is_snippet = self.file.kind == FileKind::Snippet;
        let given = self.names_given.get(&self.file.name);
        self.meanings.is_parameter(name) || is_snippet && given.is_some_and(|given| given.has(name))
    }

    /// Whether every file that renders this one gives all of these parameters a value.
    pub fn always_gets(&self, parameters: &BTreeSet<String>) -> bool {
        let mut passed = parameters.iter().map(|name| self.passed.get(name));
        passed.all(|passed| passed.is_some_and(|passed| passed.is_always_given))
    }
}

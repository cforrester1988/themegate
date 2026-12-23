//! Every setting of the theme, by the scope it's defined in.

use std::collections::BTreeMap;

use crate::core::model::undecided::Undecided;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::schema::Schema;
use crate::core::shopify::schema::SchemaBlocks;
use crate::core::shopify::schema::Setting;

/// Where a setting belongs. Two settings with the same ID in different scopes
/// have nothing to do with each other. Section and block files are named by path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    Theme,
    Section(String),
    /// The blocks that a section defines itself, all types together, because
    /// `block` can be any of them.
    BlocksOfSection(String),
    ThemeBlock(String),
}

/// The settings of one scope.
#[derive(Debug)]
pub enum Defined {
    Known(Vec<Setting>),
    Unknown(Undecided),
}

pub struct Settings {
    scopes: BTreeMap<Scope, Defined>,
}

impl Settings {
    /// `theme_settings` is nothing when `config/settings_schema.json` can't be read.
    pub fn new(theme_settings: Option<Vec<Setting>>, files: &[LiquidFile]) -> Settings {
        let theme = match theme_settings {
            Some(settings) => Defined::Known(settings),
            None => Defined::Unknown(Undecided::BrokenSchema),
        };
        let mut scopes = BTreeMap::from([(Scope::Theme, theme)]);
        for file in files {
            let path = file.source.path.clone();
            let (settings, blocks) = settings_of_file(&file.schema);
            match file.kind {
                FileKind::Section => {
                    scopes.insert(Scope::Section(path.clone()), settings);
                    scopes.insert(Scope::BlocksOfSection(path), blocks);
                }
                FileKind::Block => {
                    scopes.insert(Scope::ThemeBlock(path), settings);
                }
                FileKind::Layout | FileKind::Template | FileKind::Snippet => {}
            }
        }
        Settings { scopes }
    }

    pub fn defined_in(&self, scope: &Scope) -> &Defined {
        self.scopes
            .get(scope)
            .unwrap_or(&Defined::Unknown(Undecided::OtherFile))
    }

    /// The IDs in a scope, or none when its settings are unknown.
    pub fn names_in(&self, scope: &Scope) -> Vec<&str> {
        match self.defined_in(scope) {
            Defined::Known(settings) => {
                settings.iter().map(|setting| setting.id.as_str()).collect()
            }
            Defined::Unknown(_) => Vec::new(),
        }
    }
}

/// The file's own settings, and those of the blocks it defines.
fn settings_of_file(schema: &Schema) -> (Defined, Defined) {
    match schema {
        // Without a schema there are no settings.
        Schema::Missing => (Defined::Known(Vec::new()), Defined::Known(Vec::new())),
        Schema::Unreadable(_) => (
            Defined::Unknown(Undecided::BrokenSchema),
            Defined::Unknown(Undecided::BrokenSchema),
        ),
        Schema::Read { settings, blocks } => {
            let blocks = match blocks {
                SchemaBlocks::Own(settings) => Defined::Known(settings.clone()),
                SchemaBlocks::Shared => Defined::Unknown(Undecided::SharedBlocks),
            };
            (Defined::Known(settings.clone()), blocks)
        }
    }
}

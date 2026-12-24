//! Every setting of the theme, by the scope it's defined in.

use std::collections::BTreeMap;

use crate::core::model::calls::renders_static_blocks;
use crate::core::model::setting_reads::Undecided;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::schema::NamedMetaobject;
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
    /// These, and possibly others for the reason given.
    InPart(Vec<Setting>, Undecided),
    Unknown(Undecided),
}

impl Defined {
    /// The settings that are known.
    pub fn settings(&self) -> &[Setting] {
        match self {
            Defined::Known(settings) | Defined::InPart(settings, _) => settings,
            Defined::Unknown(_) => &[],
        }
    }
}

pub struct Settings {
    scopes: BTreeMap<Scope, Defined>,
    /// The types of the blocks that each section defines itself, by the section's path.
    block_types: BTreeMap<String, Vec<String>>,
}

impl Settings {
    /// `theme_settings` is nothing when `config/settings_schema.json` can't be read.
    pub fn new(theme_settings: Option<Vec<Setting>>, files: &[LiquidFile]) -> Settings {
        let theme = match theme_settings {
            Some(settings) => Defined::Known(settings),
            None => Defined::Unknown(Undecided::BrokenSchema),
        };
        let mut scopes = BTreeMap::from([(Scope::Theme, theme)]);
        let mut block_types = BTreeMap::new();
        for file in files {
            let path = file.source.path.clone();
            match file.kind {
                FileKind::Section => {
                    scopes.insert(Scope::BlocksOfSection(path.clone()), blocks_of(file, files));
                    block_types.insert(path.clone(), block_types_of(file));
                    scopes.insert(Scope::Section(path), settings_of(file));
                }
                FileKind::Block => {
                    scopes.insert(Scope::ThemeBlock(path), settings_of(file));
                }
                FileKind::Layout | FileKind::Template | FileKind::Snippet => {}
            }
        }
        Settings {
            scopes,
            block_types,
        }
    }

    /// An extension has no theme settings of its own: it sees those of any theme it's added to.
    pub fn of_extension(files: &[LiquidFile]) -> Settings {
        let mut settings = Settings::new(None, files);
        let theme = Defined::Unknown(Undecided::InstalledTheme);
        settings.scopes.insert(Scope::Theme, theme);
        settings
    }

    /// Nothing when the theme has no such section or block.
    pub fn defined_in(&self, scope: &Scope) -> Option<&Defined> {
        self.scopes.get(scope)
    }

    /// Whether they're those of an app's extension and not of a theme.
    pub fn are_of_extension(&self) -> bool {
        let theme = self.scopes.get(&Scope::Theme);
        matches!(theme, Some(Defined::Unknown(Undecided::InstalledTheme)))
    }

    /// The type of metaobject that each setting picks from, for the settings that do.
    pub fn named_metaobjects(&self) -> Vec<NamedMetaobject> {
        let mut types = Vec::new();
        for defined in self.scopes.values() {
            for setting in defined.settings() {
                types.extend(setting.metaobject_type.clone());
            }
        }
        types
    }

    /// Whether the section's blocks have a setting with this ID, whatever their type.
    pub fn every_block_has(&self, section: &str, id: &str) -> bool {
        let blocks = Scope::BlocksOfSection(section.to_string());
        // With `InPart` the section has blocks of other files too.
        let Some(Defined::Known(settings)) = self.defined_in(&blocks) else {
            return false;
        };
        let types = self.block_types.get(section).cloned().unwrap_or_default();
        let has_setting = |block_type: &String| {
            settings
                .iter()
                .any(|setting| setting.id == id && setting.block_type.as_ref() == Some(block_type))
        };
        !types.is_empty() && types.iter().all(has_setting)
    }

    /// Every setting with this ID in the scope: none when it isn't defined, and several
    /// when blocks of different types have one. Fails when that isn't known.
    pub fn find(&self, scope: &Scope, id: &str) -> Result<Vec<&Setting>, Undecided> {
        let defined = self.defined_in(scope).ok_or(Undecided::OtherFile)?;
        let settings = defined.settings().iter();
        let found: Vec<&Setting> = settings.filter(|setting| setting.id == id).collect();
        match defined {
            Defined::Unknown(reason) | Defined::InPart(_, reason) if found.is_empty() => {
                Err(*reason)
            }
            // The editor has a page of checkout settings that isn't in the theme's schema.
            Defined::Known(_)
                if found.is_empty() && *scope == Scope::Theme && id.starts_with("checkout_") =>
            {
                Err(Undecided::CheckoutSetting)
            }
            _ => Ok(found),
        }
    }
}

/// The section's or block's own settings.
fn settings_of(file: &LiquidFile) -> Defined {
    match &file.schema {
        // Without a schema there are no settings.
        Schema::Missing => Defined::Known(Vec::new()),
        Schema::Unreadable(_) => Defined::Unknown(Undecided::BrokenSchema),
        Schema::Read { settings, .. } => Defined::Known(settings.clone()),
    }
}

fn block_types_of(section: &LiquidFile) -> Vec<String> {
    match &section.schema {
        Schema::Read {
            blocks: SchemaBlocks::Own { types, .. },
            ..
        } => types.clone(),
        _ => Vec::new(),
    }
}

/// The settings of the blocks that a section defines.
fn blocks_of(section: &LiquidFile, files: &[LiquidFile]) -> Defined {
    let settings = match &section.schema {
        Schema::Missing => Vec::new(),
        Schema::Unreadable(_) => return Defined::Unknown(Undecided::BrokenSchema),
        Schema::Read { blocks, .. } => match blocks {
            SchemaBlocks::Shared => return Defined::Unknown(Undecided::SharedBlocks),
            SchemaBlocks::Own { settings, .. } => settings.clone(),
        },
    };
    if renders_static_blocks(section, files) {
        Defined::InPart(settings, Undecided::StaticBlocks)
    } else {
        Defined::Known(settings)
    }
}

//! Finds every place where the Liquid reads a setting, and which scope the
//! setting belongs to, or why that can't be decided.

use crate::core::model::meanings::Meaning;
use crate::core::model::meanings::Meanings;
use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::settings::Settings;
use crate::core::project::files::FileKind;
use crate::core::report::Place;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::Lookup;

pub struct SettingRead {
    /// Only the setting's name. For code that couldn't be read, all of that code.
    pub place: Place,
    pub setting: ReadSetting,
}

pub enum ReadSetting {
    /// The scope's settings are known. Whether this one is among them is for the check to say.
    Decided { name: String, scope: Scope },
    Undecided {
        /// Nothing when the name isn't written out.
        #[allow(dead_code, reason = "renaming a setting needs it, and comes later")]
        name: Option<String>,
        reason: Undecided,
    },
}

/// Why it isn't known which setting is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undecided {
    /// `settings[name]`
    ComputedName,
    /// `section.settings.x` in a snippet, or `block.settings.x` in a layout.
    OtherFile,
    /// `s.x`, where `s` can hold settings and something else, or the settings that
    /// a snippet gets from the file that renders it.
    UnclearOwner,
    /// `block.settings.x` in a section that takes blocks from the `blocks` folder.
    SharedBlocks,
    /// `block.settings.x` in a section with a static block, when none of the
    /// section's own blocks defines it. Shopify's documentation doesn't say
    /// whether `section.blocks` holds the static ones too.
    StaticBlocks,
    /// `settings.checkout_x`, when the theme doesn't define it.
    CheckoutSetting,
    BrokenSchema,
    SyntaxError,
}

impl Undecided {
    pub fn text(self) -> &'static str {
        match self {
            Undecided::ComputedName => "the setting's name is only known when the page is built",
            Undecided::OtherFile => "the section or block is in another file",
            Undecided::UnclearOwner => "it isn't clear whose settings they are",
            Undecided::SharedBlocks => "the section accepts blocks from the blocks folder",
            Undecided::StaticBlocks => "a static block can be among the section's blocks",
            Undecided::CheckoutSetting => "Shopify can add checkout settings by itself",
            Undecided::BrokenSchema => "the schema can't be read",
            Undecided::SyntaxError => "the code has a syntax error",
        }
    }
}

pub fn find_setting_reads(
    file: &LiquidFile,
    meanings: &Meanings,
    settings: &Settings,
) -> Vec<SettingRead> {
    let mut reads = Vec::new();
    for lookup in &file.lookups {
        reads.extend(setting_read(lookup, file, meanings, settings));
    }
    for span in &file.unread_settings {
        reads.push(SettingRead {
            place: file.source.place(span.start, span.end),
            setting: ReadSetting::Undecided {
                name: None,
                reason: Undecided::SyntaxError,
            },
        });
    }
    reads
}

/// Nothing when the lookup reads no setting. What comes after the setting's name
/// is a part of its value, as in `settings.logo.width`.
fn setting_read(
    lookup: &Lookup,
    file: &LiquidFile,
    meanings: &Meanings,
    settings: &Settings,
) -> Option<SettingRead> {
    let mut before = meanings.of_name(&lookup.variable);
    for key in &lookup.keys {
        if before.is_settings() {
            let setting = match decide(before, key.name.as_ref(), file, settings) {
                Ok((name, scope)) => ReadSetting::Decided { name, scope },
                Err(reason) => ReadSetting::Undecided {
                    name: key.name.clone(),
                    reason,
                },
            };
            let place = file.source.place(key.span.start, key.span.end);
            return Some(SettingRead { place, setting });
        }
        before = before.then(key, file.kind);
    }
    None
}

/// The name and scope of the setting that is read from something with this meaning.
fn decide(
    owner: Meaning,
    name: Option<&String>,
    file: &LiquidFile,
    settings: &Settings,
) -> Result<(String, Scope), Undecided> {
    if file.syntax_error.is_some() {
        return Err(Undecided::SyntaxError);
    }
    let path = file.source.path.clone();
    let scope = match owner {
        Meaning::ThemeSettings => Scope::Theme,
        Meaning::SectionSettings => Scope::Section(path),
        Meaning::BlockSettings if file.kind == FileKind::Section => Scope::BlocksOfSection(path),
        Meaning::BlockSettings => Scope::ThemeBlock(path),
        _ => return Err(Undecided::UnclearOwner),
    };
    // Only section files have the scope `Section`, and so on.
    let defined = settings.defined_in(&scope).ok_or(Undecided::OtherFile)?;
    let name = name.ok_or(Undecided::ComputedName)?;
    if !defined.has(name) {
        match defined {
            Defined::Unknown(reason) | Defined::InPart(_, reason) => return Err(*reason),
            // The editor has a page of checkout settings that isn't in the theme's schema.
            Defined::Known(_) if scope == Scope::Theme && name.starts_with("checkout_") => {
                return Err(Undecided::CheckoutSetting);
            }
            Defined::Known(_) => {}
        }
    }
    Ok((name.clone(), scope))
}

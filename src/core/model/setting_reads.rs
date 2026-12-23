//! Finds every place where the Liquid reads a setting, and which scope the
//! setting belongs to, or why that can't be decided.

use std::collections::BTreeSet;

use crate::core::model::meanings::Meaning;
use crate::core::model::meanings::Meanings;
use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::settings::Settings;
use crate::core::model::undecided::Undecided;
use crate::core::project::files::FileKind;
use crate::core::report::Place;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::Lookup;

pub struct SettingRead {
    /// The setting's name in the code, without what comes before it.
    pub place: Place,
    pub setting: ReadSetting,
}

pub enum ReadSetting {
    /// The scope's settings are known. Whether this one is among them is for the check to say.
    Decided {
        name: String,
        scope: Scope,
    },
    Undecided(Undecided),
}

/// `given` holds the names that the file gets a value for from outside.
pub fn find_setting_reads(
    file: &LiquidFile,
    given: &BTreeSet<String>,
    settings: &Settings,
) -> Vec<SettingRead> {
    let meanings = Meanings::new(file, given);
    let mut reads = Vec::new();
    for lookup in &file.lookups {
        reads.extend(setting_read(lookup, file, &meanings, settings));
    }
    for span in &file.unread_settings {
        reads.push(SettingRead {
            place: file.source.place(span.start, span.end),
            setting: ReadSetting::Undecided(Undecided::SyntaxError),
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
                Err(reason) => ReadSetting::Undecided(reason),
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
    if file.has_syntax_error {
        return Err(Undecided::SyntaxError);
    }
    let path = file.source.path.clone();
    let scope = match (owner, file.kind) {
        (Meaning::ThemeSettings, _) => Scope::Theme,
        (Meaning::SectionSettings, FileKind::Section) => Scope::Section(path),
        (Meaning::BlockSettings, FileKind::Section) => Scope::BlocksOfSection(path),
        (Meaning::BlockSettings, FileKind::Block) => Scope::ThemeBlock(path),
        (Meaning::SectionSettings | Meaning::BlockSettings, _) => return Err(Undecided::OtherFile),
        _ => return Err(Undecided::UnclearOwner),
    };
    let name = name.ok_or(Undecided::ComputedName)?;
    if let Defined::Unknown(reason) = settings.defined_in(&scope) {
        return Err(*reason);
    }
    // Themes read these without defining them: the editor has a page of checkout
    // settings that isn't in the theme's schema.
    if scope == Scope::Theme
        && name.starts_with("checkout_")
        && !settings.names_in(&scope).contains(&name.as_str())
    {
        return Err(Undecided::CheckoutSetting);
    }
    Ok((name.clone(), scope))
}

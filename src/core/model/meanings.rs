//! Works out what the names in a file stand for, as far as settings are
//! concerned: `s` stands for the block's settings after `assign s = block.settings`.

use std::collections::{BTreeSet, HashMap};

use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Key;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::liquid_file::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meaning {
    Section,
    Block,
    /// `section.blocks`
    BlocksOfSection,
    ThemeSettings,
    SectionSettings,
    BlockSettings,
    /// Settings, but it isn't known whose, or not every time.
    UnclearSettings,
    Other,
}

impl Meaning {
    pub fn is_settings(self) -> bool {
        matches!(
            self,
            Meaning::ThemeSettings
                | Meaning::SectionSettings
                | Meaning::BlockSettings
                | Meaning::UnclearSettings
        )
    }

    /// What a name stands for that can have either meaning.
    fn or(self, other: Meaning) -> Meaning {
        if self == other {
            self
        } else if self.is_settings() || other.is_settings() {
            Meaning::UnclearSettings
        } else {
            Meaning::Other
        }
    }

    /// What `key` gives when it's read from something with this meaning.
    pub fn then(self, key: &Key, kind: FileKind) -> Meaning {
        match (self, key.name.as_deref()) {
            (Meaning::Section, Some("settings")) => Meaning::SectionSettings,
            (Meaning::Block, Some("settings")) => Meaning::BlockSettings,
            // In other files these are the blocks of a section somewhere else.
            (Meaning::Section, Some("blocks")) if kind == FileKind::Section => {
                Meaning::BlocksOfSection
            }
            (Meaning::BlocksOfSection, Some("first" | "last") | None) => Meaning::Block,
            // Such as `scheme.settings` for a color scheme.
            (_, Some("settings")) => Meaning::UnclearSettings,
            _ => Meaning::Other,
        }
    }
}

pub struct Meanings {
    names: HashMap<String, Meaning>,
}

impl Meanings {
    /// `given` holds the names that get a value from outside the file.
    pub fn new(file: &LiquidFile, given: &BTreeSet<String>) -> Meanings {
        let mut meanings = Meanings {
            names: HashMap::from([
                ("settings".to_string(), Meaning::ThemeSettings),
                ("section".to_string(), Meaning::Section),
                ("block".to_string(), Meaning::Block),
            ]),
        };
        for name in given {
            meanings.add(name, Meaning::Other);
        }
        // Values can depend on names that are set further down, because of loops. So
        // this goes on until nothing changes. It ends, because `or` never goes back.
        loop {
            let before = meanings.names.clone();
            for assignment in &file.assignments {
                let meaning = meanings.of_value(&assignment.value, file.kind);
                meanings.add(&assignment.name, meaning);
            }
            if meanings.names == before {
                return meanings;
            }
        }
    }

    pub fn of_name(&self, name: &str) -> Meaning {
        self.names.get(name).copied().unwrap_or(Meaning::Other)
    }

    fn add(&mut self, name: &str, meaning: Meaning) {
        let combined = match self.names.get(name) {
            Some(earlier) => earlier.or(meaning),
            None => meaning,
        };
        self.names.insert(name.to_string(), combined);
    }

    fn of_value(&self, value: &Value, kind: FileKind) -> Meaning {
        match value {
            Value::SameAs(lookup) => self.of_lookup(lookup, kind),
            Value::ItemOf(list) => match self.of_lookup(list, kind) {
                Meaning::BlocksOfSection => Meaning::Block,
                _ => Meaning::Other,
            },
            Value::Other => Meaning::Other,
        }
    }

    fn of_lookup(&self, lookup: &Lookup, kind: FileKind) -> Meaning {
        let mut meaning = self.of_name(&lookup.variable);
        for key in &lookup.keys {
            meaning = meaning.then(key, kind);
        }
        meaning
    }
}

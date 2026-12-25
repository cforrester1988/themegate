//! Works out what the names in each file stand for, as far as settings are
//! concerned: `s` stands for the block's settings after `assign s = block.settings`.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::model::calls::called_files;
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
    /// What Shopify gives this name when nothing sets it.
    fn at_first(name: &str) -> Option<Meaning> {
        match name {
            "settings" => Some(Meaning::ThemeSettings),
            "section" => Some(Meaning::Section),
            "block" => Some(Meaning::Block),
            _ => None,
        }
    }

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
            // A block or something else can be called `Other`, because `then` makes
            // unclear settings of `settings` after it. So nothing is decided wrongly.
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

    /// What another file knows about a value that it's given.
    fn in_another_file(self) -> Meaning {
        if self.is_settings() {
            Meaning::UnclearSettings
        } else {
            Meaning::Other
        }
    }
}

/// The names of one file.
#[derive(Clone, PartialEq)]
pub struct Meanings {
    kind: FileKind,
    /// Names set in the file, or in one that shares its names through `include`.
    set: BTreeMap<String, Meaning>,
    /// Names that the file gets as arguments. It doesn't give them back.
    given: BTreeMap<String, Meaning>,
    /// Names that a file at the other end of an `include` sets.
    shared: BTreeSet<String>,
}

/// The meanings for each file, in the same order.
///
/// A value can depend on a name that is set further down or in another file, so
/// this goes over all files until nothing changes. That ends, because a meaning
/// only ever becomes less clear.
pub fn find_meanings(files: &[LiquidFile]) -> Vec<Meanings> {
    let mut calls = Vec::new();
    for (caller, file) in files.iter().enumerate() {
        for call in &file.calls {
            for target in called_files(call, files) {
                calls.push((caller, target, call));
            }
        }
    }

    let mut all: Vec<Meanings> = files.iter().map(Meanings::new).collect();
    loop {
        let before = all.clone();
        for (meanings, file) in all.iter_mut().zip(files) {
            for setter in &file.setters {
                let meaning = meanings.of_value(&setter.value);
                add(&mut meanings.set, &setter.name, meaning);
            }
        }
        for (caller, target, call) in &calls {
            for argument in &call.arguments {
                let meaning = all[*caller].of_value(&argument.value).in_another_file();
                add(&mut all[*target].given, &argument.name, meaning);
            }
            if call.shares_names {
                share_names(&mut all, *caller, *target);
            }
        }
        if all == before {
            return all;
        }
    }
}

/// The names in code that isn't one of the files, such as a setting. It can include some of
/// them, but it's left out of what their names mean.
pub fn names_outside_files(code: &LiquidFile, files: &[LiquidFile], all: &[Meanings]) -> Meanings {
    let mut meanings = Meanings::new(code);
    for setter in &code.setters {
        add(&mut meanings.set, &setter.name, Meaning::Other);
    }
    for call in code.calls.iter().filter(|call| call.shares_names) {
        for snippet in called_files(call, files) {
            for (name, meaning) in &all[snippet].set {
                add(&mut meanings.set, name, *meaning);
                meanings.shared.insert(name.clone());
            }
        }
    }
    meanings
}

/// Gives a file and the snippet it includes the same names. Through a snippet that
/// two files include, the names of one also reach the other. That's more than
/// Liquid does, but it only matters when both use a name for different things.
fn share_names(all: &mut [Meanings], caller: usize, snippet: usize) {
    for (name, meaning) in all[caller].set.clone() {
        add(&mut all[snippet].set, &name, meaning);
        all[snippet].shared.insert(name);
    }
    for (name, meaning) in all[snippet].set.clone() {
        add(&mut all[caller].set, &name, meaning);
        all[caller].shared.insert(name);
    }
    // The arguments of a file are there for the snippets it includes, not the other way.
    for (name, meaning) in all[caller].given.clone() {
        add(&mut all[snippet].given, &name, meaning);
    }
}

fn add(names: &mut BTreeMap<String, Meaning>, name: &str, meaning: Meaning) {
    let combined = match names.get(name) {
        Some(earlier) => earlier.or(meaning),
        None => meaning,
    };
    names.insert(name.to_string(), combined);
}

impl Meanings {
    fn new(file: &LiquidFile) -> Meanings {
        let parameters = file.parameters.iter();
        Meanings {
            kind: file.kind,
            set: BTreeMap::new(),
            given: parameters
                .map(|parameter| (parameter.name.clone(), Meaning::Other))
                .collect(),
            shared: BTreeSet::new(),
        }
    }

    /// Whether the file gets this name from one that renders it, or declares it.
    pub fn is_parameter(&self, name: &str) -> bool {
        self.given.contains_key(name)
    }

    pub fn parameter_names(&self) -> impl Iterator<Item = &String> {
        self.given.keys()
    }

    pub fn names_set(&self) -> impl Iterator<Item = &String> {
        self.set.keys()
    }

    /// Whether a file that this one includes, or that includes it, can set the name.
    pub fn is_shared(&self, name: &str) -> bool {
        self.shared.contains(name)
    }

    pub fn of_name(&self, name: &str) -> Meaning {
        let possible = [
            Meaning::at_first(name),
            self.set.get(name).copied(),
            self.given.get(name).copied(),
        ];
        let possible = possible.into_iter().flatten();
        possible.reduce(Meaning::or).unwrap_or(Meaning::Other)
    }

    fn of_value(&self, value: &Value) -> Meaning {
        match value {
            Value::SameAs(lookup) => self.of_lookup(lookup),
            Value::ItemOf(list) => match self.of_lookup(list) {
                Meaning::BlocksOfSection => Meaning::Block,
                _ => Meaning::Other,
            },
            Value::MadeFrom(lookups) => {
                if lookups
                    .iter()
                    .any(|part| self.of_lookup(part).is_settings())
                {
                    Meaning::UnclearSettings
                } else {
                    Meaning::Other
                }
            }
        }
    }

    fn of_lookup(&self, lookup: &Lookup) -> Meaning {
        let mut meaning = self.of_name(&lookup.variable);
        for key in &lookup.keys {
            meaning = meaning.then(key, self.kind);
        }
        meaning
    }
}

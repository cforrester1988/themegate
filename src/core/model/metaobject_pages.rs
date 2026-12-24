//! Finds out which type of metaobject `metaobject` is in each file. A page for a metaobject
//! has it, and its type is in the name of the template: `templates/metaobject/author.json`.
//! <https://shopify.dev/docs/storefronts/themes/architecture/templates/metaobject>

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::core::model::json_reads::JsonFile;
use crate::core::model::setting_reads::Undecided;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::schema::Schema;
use crate::core::shopify::used_sections::used_sections;

/// What renders a section.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum User {
    /// A template for this type of metaobject.
    MetaobjectTemplate(String),
    /// Another template, a section group, or a file that can be on any page.
    Other,
}

#[derive(Default)]
pub struct MetaobjectPages {
    /// By the section's name.
    users: BTreeMap<String, BTreeSet<User>>,
    /// Why the type isn't known in any section, if that's so.
    unknown_in_all: Option<Reason>,
}

impl MetaobjectPages {
    pub fn find(files: &[LiquidFile], json_files: &[JsonFile]) -> MetaobjectPages {
        let mut pages = MetaobjectPages::default();
        let liquid_paths = files.iter().map(|file| &file.source.path);
        let json_paths = json_files.iter().map(|json| &json.source.path);
        let mut paths = liquid_paths.chain(json_paths);
        if !paths.any(|path| type_of_template(path).is_some()) {
            // Reading all the JSON takes time, and there's nothing to find.
            pages.unknown_in_all = Some(Reason::SectionOnOtherPages);
            return pages;
        }
        for file in files {
            for call in &file.calls {
                if call.kind != FileKind::Section {
                    continue;
                }
                match &call.name {
                    Some(section) => pages.add(section, &file.source.path),
                    // Code that Shopify's parser left as text can use any section.
                    None => pages.unknown_in_all = Some(Reason::SectionInUnreadCode),
                }
            }
        }
        for json in json_files {
            match used_sections(&json.source) {
                Some(sections) => {
                    for section in sections {
                        pages.add(&section, &json.source.path);
                    }
                }
                None => pages.unknown_in_all = Some(Reason::SectionInUnreadCode),
            }
        }
        pages
    }

    fn add(&mut self, section: &str, user_path: &str) {
        let user = match type_of_template(user_path) {
            Some(metaobject) => User::MetaobjectTemplate(metaobject),
            None => User::Other,
        };
        let users = self.users.entry(section.to_string()).or_default();
        users.insert(user);
    }

    /// What `metaobject` holds in the file, as long as the file doesn't set it.
    pub fn metaobject_in(&self, file: &LiquidFile) -> Type {
        if file.kind != FileKind::Section {
            return metaobject_in_template(&file.source.path);
        }
        match self.type_in_section(file) {
            Ok(metaobject) => Type::Metaobject(metaobject),
            Err(reason) => Type::UnclearMetaobject(reason),
        }
    }

    fn type_in_section(&self, section: &LiquidFile) -> Result<String, Reason> {
        match &section.schema {
            Schema::Read {
                has_presets: true, ..
            } => return Err(Reason::SectionWithPresets),
            Schema::Unreadable(_) => {
                return Err(Reason::Setting(Undecided::BrokenSchema.text()));
            }
            Schema::Read { .. } | Schema::Missing => {}
        }
        if let Some(reason) = self.unknown_in_all {
            return Err(reason);
        }
        let users = self.users.get(&section.name).ok_or(Reason::UnusedSection)?;
        let mut users = users.iter();
        match (users.next(), users.next()) {
            (Some(User::MetaobjectTemplate(metaobject)), None) => Ok(metaobject.clone()),
            _ => Err(Reason::SectionOnOtherPages),
        }
    }
}

/// The same for a file that isn't a section.
pub fn metaobject_in_template(path: &str) -> Type {
    match type_of_template(path) {
        Some(metaobject) => Type::Metaobject(metaobject),
        None => Type::UnclearMetaobject(Reason::MetaobjectOfPage),
    }
}

/// `author` for `templates/metaobject/author.json`, and for an alternate template such as
/// `templates/metaobject/author.wide.json`. A type can't have a dot in it.
pub fn type_of_template(path: &str) -> Option<String> {
    let file_name = path.strip_prefix("templates/metaobject/")?;
    let (metaobject, _) = file_name.split_once('.')?;
    Some(metaobject.to_string())
}

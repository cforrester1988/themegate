//! Runs type tracking on small themes for the tests in this folder.

use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use crate::core::model::definitions::Definitions;
use crate::core::model::meanings::find_meanings;
use crate::core::model::metaobject_pages::metaobject_in_template;
use crate::core::model::settings::Settings;
use crate::core::model::template_names::find_template_names;
use crate::core::model::theme::files_of;
use crate::core::model::typing::callers::follow_files;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::model::typing::with_callers::combine_uses;
use crate::core::objects::list::ObjectList;
use crate::core::objects::types::Type;
use crate::core::shopify::liquid_file::LiquidFile;
use crate::core::shopify::schema::Setting;

pub fn reference_folder() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/reference-themes"))
}

pub fn reference_objects() -> ObjectList {
    ObjectList::read(&reference_folder().join("theme-liquid-docs/data")).unwrap()
}

/// The property reads of each file, in the same order.
pub fn reads_of_files(
    files: &[LiquidFile],
    theme_settings: Result<Vec<Setting>, String>,
    objects: &ObjectList,
) -> Vec<Vec<PropertyRead>> {
    let settings = Settings::new(theme_settings.ok(), files);
    let definitions = Definitions::default();
    let meanings = find_meanings(files);
    let template_names = find_template_names(files);
    let mut contexts = Vec::new();
    for (index, file) in files.iter().enumerate() {
        contexts.push(Context {
            file,
            in_setting: None,
            meanings: &meanings[index],
            template_names: &template_names[index],
            settings: &settings,
            objects,
            definitions: &definitions,
            metaobject: metaobject_in_template(&file.source.path),
            names_given: Rc::default(),
            is_rendered: false,
            passed: BTreeMap::new(),
        });
    }
    let followed = follow_files(&mut contexts, true);
    let mut reads = Vec::new();
    for (followed, context) in followed.into_iter().zip(&contexts) {
        let uses = combine_uses(followed, context);
        reads.push(uses.reads.into_iter().map(|(read, _)| read).collect());
    }
    reads
}

/// The property reads in the first of these files.
pub fn reads_in(texts: &[(&str, &str)], objects: &ObjectList) -> Vec<PropertyRead> {
    let (files, theme_settings) = files_of(texts);
    reads_of_files(&files, theme_settings, objects).remove(0)
}

/// The type of whatever `.probe` is read from in the first file: that of `x` for
/// `{{ x.probe }}`.
pub fn types_in(texts: &[(&str, &str)], objects: &ObjectList) -> Vec<Type> {
    let mut types = Vec::new();
    for read in reads_in(texts, objects) {
        if read.key.name.as_deref() == Some("probe") {
            types.push(read.owner);
        }
    }
    types
}

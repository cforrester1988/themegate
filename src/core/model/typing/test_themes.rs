//! Runs type tracking on small themes for the tests in this folder.

use std::path::Path;

use crate::core::model::definitions::Definitions;
use crate::core::model::meanings::find_meanings;
use crate::core::model::metaobject_pages::metaobject_in_template;
use crate::core::model::settings::Settings;
use crate::core::model::template_names::find_template_names;
use crate::core::model::theme::files_of;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::find_uses;
use crate::core::model::typing::property_reads::PropertyRead;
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
    let mut reads = Vec::new();
    let names_in_files = find_meanings(files)
        .into_iter()
        .zip(find_template_names(files));
    for (file, (meanings, template_names)) in files.iter().zip(names_in_files) {
        let uses = find_uses(&Context {
            file,
            meanings: &meanings,
            template_names: &template_names,
            settings: &settings,
            objects,
            definitions: &Definitions::default(),
            metaobject: metaobject_in_template(&file.source.path),
        });
        reads.push(uses.reads);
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

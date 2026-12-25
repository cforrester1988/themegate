//! Renders Liquid with Shopify's own Ruby engine.
//!
//! Ruby is a WebAssembly program that runs inside gate. It gets its work as lines
//! of JSON on standard input, answers on standard output, and ends. It has no files
//! and no network. The Ruby side is in the folder `ruby`.

mod compiled_ruby;
mod made_by;
pub mod part;
mod run;
pub mod side_by_side;
pub mod store;
mod system_calls;
pub mod theme_files;
pub mod translations;
mod waiting;

#[cfg(test)]
mod color_and_font_tests;
#[cfg(test)]
mod filter_tests;
#[cfg(test)]
mod further_use_tests;
#[cfg(test)]
mod page_tag_tests;
#[cfg(test)]
mod product_filter_tests;
#[cfg(test)]
mod sample_tests;
#[cfg(test)]
mod shopify_specs;
#[cfg(test)]
pub mod tests;
#[cfg(test)]
pub mod unknown_tests;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::core::error::Error;
use compiled_ruby::CompiledRuby;
use part::Part;
use store::Store;
use theme_files::Assets;
use translations::Translations;

/// gate's own Ruby files. `loader.rb` isn't among them, because it loads them.
const RUBY_FILES: [(&str, &str); 44] = [
    ("main.rb", include_str!("ruby/main.rb")),
    ("attached_files.rb", include_str!("ruby/attached_files.rb")),
    (
        "content_for_tag.rb",
        include_str!("ruby/content_for_tag.rb"),
    ),
    ("early_exits.rb", include_str!("ruby/early_exits.rb")),
    ("filter_calls.rb", include_str!("ruby/filter_calls.rb")),
    ("filters/assets.rb", include_str!("ruby/filters/assets.rb")),
    ("filters/cart.rb", include_str!("ruby/filters/cart.rb")),
    ("filters/colors.rb", include_str!("ruby/filters/colors.rb")),
    ("filters/dates.rb", include_str!("ruby/filters/dates.rb")),
    (
        "filters/external_videos.rb",
        include_str!("ruby/filters/external_videos.rb"),
    ),
    ("filters/fonts.rb", include_str!("ruby/filters/fonts.rb")),
    ("filters/forms.rb", include_str!("ruby/filters/forms.rb")),
    (
        "filters/handles.rb",
        include_str!("ruby/filters/handles.rb"),
    ),
    (
        "filters/helpers.rb",
        include_str!("ruby/filters/helpers.rb"),
    ),
    ("filters/images.rb", include_str!("ruby/filters/images.rb")),
    ("filters/json.rb", include_str!("ruby/filters/json.rb")),
    (
        "filters/metafields.rb",
        include_str!("ruby/filters/metafields.rb"),
    ),
    ("filters/money.rb", include_str!("ruby/filters/money.rb")),
    (
        "filters/pagination.rb",
        include_str!("ruby/filters/pagination.rb"),
    ),
    (
        "filters/placeholders.rb",
        include_str!("ruby/filters/placeholders.rb"),
    ),
    (
        "filters/plural_forms.rb",
        include_str!("ruby/filters/plural_forms.rb"),
    ),
    (
        "filters/product_for_json.rb",
        include_str!("ruby/filters/product_for_json.rb"),
    ),
    (
        "filters/standard_events.rb",
        include_str!("ruby/filters/standard_events.rb"),
    ),
    (
        "filters/translations.rb",
        include_str!("ruby/filters/translations.rb"),
    ),
    ("form_tag.rb", include_str!("ruby/form_tag.rb")),
    ("guessed_names.rb", include_str!("ruby/guessed_names.rb")),
    ("links_in_menus.rb", include_str!("ruby/links_in_menus.rb")),
    ("names.rb", include_str!("ruby/names.rb")),
    ("page_parts.rb", include_str!("ruby/page_parts.rb")),
    ("page_tags.rb", include_str!("ruby/page_tags.rb")),
    ("paginate_tag.rb", include_str!("ruby/paginate_tag.rb")),
    ("parse_context.rb", include_str!("ruby/parse_context.rb")),
    ("render_context.rb", include_str!("ruby/render_context.rb")),
    ("render_tag.rb", include_str!("ruby/render_tag.rb")),
    ("setting_values.rb", include_str!("ruby/setting_values.rb")),
    ("settings.rb", include_str!("ruby/settings.rb")),
    ("shopify_liquid.rb", include_str!("ruby/shopify_liquid.rb")),
    ("style_tag.rb", include_str!("ruby/style_tag.rb")),
    ("templates.rb", include_str!("ruby/templates.rb")),
    ("theme_data.rb", include_str!("ruby/theme_data.rb")),
    ("partly_known.rb", include_str!("ruby/partly_known.rb")),
    ("unknown.rb", include_str!("ruby/unknown.rb")),
    (
        "unknown_in_tags.rb",
        include_str!("ruby/unknown_in_tags.rb"),
    ),
    ("unknown_tags.rb", include_str!("ruby/unknown_tags.rb")),
];

pub struct Engine {
    ruby: CompiledRuby,
    /// Shopify's gem and Ruby's own library, as scripts/liquid_engine.py wrote them.
    library: Vec<u8>,
}

/// What all renders of a run have in common.
#[derive(Serialize)]
pub struct Shared {
    /// The text of the theme's Liquid files by path.
    pub files: BTreeMap<String, String>,
    pub assets: Assets,
    pub translations: Translations,
    /// The store's objects.
    pub data: Store,
    /// The theme's own settings.
    pub settings: Map<String, Value>,
    /// Each theme block as its schema makes it, by its type.
    pub theme_blocks: BTreeMap<String, Part>,
    /// The names of all filters that Shopify has. One that isn't built here gives an
    /// unknown value, and any other name is a mistake.
    pub shopify_filters: Vec<String>,
    /// The same for tags.
    pub shopify_tags: Vec<String>,
}

/// One file to render, with its data.
#[derive(Clone, Serialize)]
pub struct Render {
    /// The file's path in the theme without `.liquid`, such as `sections/header`.
    pub name: String,
    /// The section that the file is rendered as, with its settings and blocks. Nothing for a
    /// file on its own.
    pub section: Option<Part>,
    /// What every file can read, such as `product`, beside the globals of the store.
    pub globals: Map<String, Value>,
    /// What only this file can read, and not the snippets it renders.
    pub variables: Map<String, Value>,
    /// Report variables and properties that don't exist.
    pub strict_names: bool,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct Rendered {
    pub text: String,
    pub errors: Vec<LiquidError>,
    /// Where the text may differ from Shopify's, each place and cause once. Whatever
    /// depends on such a value isn't listed again.
    pub unknown_values: Vec<UnknownValue>,
    /// The conditions and loops that an unknown value has decided, each place once. On
    /// Shopify another branch may run, or a loop more often, and what the code here has
    /// set looks known.
    pub undecided_places: Vec<Place>,
    pub outputs: Outputs,
    /// The sections and section groups that the file puts on the page, such as
    /// `sections/header`, and whether an unknown value has decided that it does.
    pub asked_for: BTreeMap<String, bool>,
    /// The `{% layout %}` tags that ran, each once.
    pub layout_tags: Vec<LayoutTag>,
    /// The files that a part of the render came to, named as in `Render`. A snippet or block
    /// behind a condition that isn't met, or for an empty list, is not among them.
    pub begun_files: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct LayoutTag {
    /// What follows the name, such as `'password'`.
    pub markup: String,
    /// Whether an unknown value has decided that it runs.
    pub is_undecided: bool,
}

/// How many output tags such as `{{ title }}` ran. One in a loop counts on each turn.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
pub struct Outputs {
    pub known: usize,
    pub unknown: usize,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct Place {
    /// The file, named as in `Render`.
    pub name: String,
    pub line: Option<usize>,
}

/// A value that gate can't know. It counts as present in a condition, and a comparison
/// with it as true.
#[derive(Debug, Deserialize, PartialEq)]
pub struct UnknownValue {
    /// The file where it came up, named as in `Render`.
    pub name: String,
    pub line: Option<usize>,
    /// Such as `the filter payment_button`. The same cause has the same text everywhere.
    pub cause: String,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct LiquidError {
    pub kind: ErrorKind,
    /// The file with the mistake, named as in `Render`. It can be a snippet.
    pub name: String,
    pub line: Option<usize>,
    pub message: String,
}

/// What sort of mistake an error is.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// Shopify prints it into the page.
    Liquid,
    /// Shopify prints nothing, because the tag never prints anything, such as `assign`. With
    /// the name of the variable that isn't set then, if the tag sets one.
    Silent(Option<String>),
    /// Shopify prints it into the variable of this name, inside a `{% capture %}`, and no
    /// output has printed that.
    Captured(String),
    /// Ruby itself failed. That's a fault of gate or of the gem, not of the theme.
    Internal,
    /// A key that has no text in the theme's language files.
    Translation,
    /// A name that nothing sets. Only with strict names, like the next one.
    Variable,
    /// A property that its owner doesn't have, with the owner, such as `the object `product``.
    Property(String),
}

impl Engine {
    /// `folder` is the one that `installed_folder` gives, except in tests.
    pub fn load(folder: &Path) -> Result<Engine, Error> {
        made_by::check(folder).map_err(|reason| cannot_load(folder, &reason))?;
        let library = fs::read(folder.join("library")).map_err(|error| {
            cannot_load(folder, &format!("its file library can't be read: {error}"))
        })?;
        let ruby = CompiledRuby::load(&folder.join("ruby.cwasm")).map_err(|error| {
            let reason =
                format!("this computer's processor can't run it, or it's damaged. {error:#}");
            cannot_load(folder, &reason)
        })?;
        Ok(Engine { ruby, library })
    }
}

/// Where the engine's files are: beside the program, or for a debug build in the
/// repository, where scripts/liquid_engine.py puts them.
pub fn installed_folder() -> Result<PathBuf, Error> {
    let program = env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|error| Error::new(format!("gate can't find its own folder: {error}")))?;
    let beside = program.with_file_name("liquid-engine");
    if cfg!(debug_assertions) && !beside.exists() {
        return Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("liquid-engine"));
    }
    Ok(beside)
}

fn cannot_load(folder: &Path, reason: &str) -> Error {
    Error::new(format!(
        "The Liquid engine in {} can't be used: {reason}\n\
         Install themegate again. In its repository, run python3 scripts/liquid_engine.py",
        folder.display()
    ))
}

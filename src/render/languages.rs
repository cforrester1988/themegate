//! Chooses the languages of a run: the one that the user asks for, or those in the theme's own
//! data, or else the one that the theme is written in.

use std::path::Path;

use crate::core::engine::store::Store;
use crate::core::engine::translations::default_language;
use crate::core::engine::translations::languages_of_theme;
use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;

pub struct Languages {
    /// The first one is rendered in full, with all states.
    pub rendered: Vec<String>,
    /// In the theme's own data, but without a file in the theme.
    pub without_texts: Vec<String>,
    /// The one that the theme is written in.
    pub default: String,
}

/// `wanted` is what the user asks for.
pub fn choose_languages(
    theme_root: &Path,
    store: &Store,
    wanted: Option<&str>,
) -> Result<Languages, Problem> {
    let of_theme = languages_of_theme(theme_root)?;
    // A theme without any texts is rendered in the language of the sample store.
    let default = default_language(theme_root)?
        .or(store.language().map(str::to_string))
        .unwrap_or_default();
    let mut languages = Languages {
        rendered: Vec::new(),
        without_texts: Vec::new(),
        default,
    };
    // A region such as `fr-CA` takes its texts from `fr`, and a theme without any texts needs none.
    let has_texts = |wanted: &str| {
        let without_region = wanted.split('-').next();
        let mut names = of_theme.iter().map(String::as_str);
        names.any(|name| name == wanted || Some(name) == without_region)
    };
    if let Some(wanted) = wanted {
        if !has_texts(wanted) {
            let message = format!(
                "The theme has no file locales/{wanted}.json. Its languages are: {}",
                of_theme.join(", ")
            );
            return Err(Problem::new(ProblemCode::WrongOptions, message));
        }
        languages.rendered.push(wanted.to_string());
        return Ok(languages);
    }
    for language in store.listed_languages() {
        let list = if has_texts(language) || *language == languages.default {
            &mut languages.rendered
        } else {
            &mut languages.without_texts
        };
        if !list.contains(language) {
            list.push(language.clone());
        }
    }
    if languages.rendered.is_empty() {
        languages.rendered.push(languages.default.clone());
    }
    Ok(languages)
}

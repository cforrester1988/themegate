//! Says what code can do that Shopify's parser left as text, because of a mistake
//! in it or because it doesn't know the tag.
//!
//! It takes every word in the code for a name that the code can set or pass on.
//! That's too many, but a name too many only leaves a read unchecked. A name too
//! few would give a wrong report in this file or another one.

use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::Setter;

/// These tags set no name that stands for settings, and pass nothing to another
/// file. A tag that isn't here can do anything.
const HARMLESS_TAGS: [&str; 14] = [
    "break",
    "case",
    "continue",
    "cycle",
    "echo",
    "form",
    "if",
    "ifchanged",
    "layout",
    "paginate",
    "partial",
    "sections",
    "unless",
    "#",
];

/// These tags set a name, and pass nothing to another file.
const SETTING_TAGS: [&str; 6] = [
    "assign",
    "capture",
    "decrement",
    "for",
    "increment",
    "tablerow",
];

/// What a piece of code can do.
#[derive(Default)]
pub struct Effects {
    pub names_set: Vec<String>,
    pub calls: Vec<Call>,
}

/// `text` is what comes after the tag's name.
pub fn effects_of_tag(tag_name: &str, text: &str) -> Effects {
    if HARMLESS_TAGS.contains(&tag_name) {
        return Effects::default();
    }
    if SETTING_TAGS.contains(&tag_name) {
        return Effects {
            names_set: words(text),
            calls: Vec::new(),
        };
    }
    if matches!(tag_name, "render" | "include")
        && let Some(snippet) = quoted_name(text)
    {
        return Effects {
            names_set: Vec::new(),
            calls: vec![Call {
                kind: FileKind::Snippet,
                name: Some(snippet),
                arguments: setters(text),
                shares_names: tag_name == "include",
            }],
        };
    }
    // A missing space can make the rest a part of the name: `{%render'a',settings:x%}`.
    effects_of_code(&format!("{tag_name} {text}"))
}

/// For code with any tags in it, such as a whole file.
pub fn effects_of_code(code: &str) -> Effects {
    let kinds = [FileKind::Snippet, FileKind::Block, FileKind::Section];
    let any_file = kinds.map(|kind| Call {
        kind,
        name: None,
        arguments: setters(code),
        shares_names: kind == FileKind::Snippet && code.contains("include"),
    });
    Effects {
        names_set: words(code),
        calls: any_file.into(),
    }
}

pub fn mentions_settings(code: &str) -> bool {
    words(code).iter().any(|word| word == "settings")
}

fn words(code: &str) -> Vec<String> {
    code.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn setters(code: &str) -> Vec<Setter> {
    words(code).into_iter().map(Setter::to_anything).collect()
}

/// `card` for `'card', product: product`.
fn quoted_name(text: &str) -> Option<String> {
    let quote = text.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (name, _) = text[1..].split_once(quote)?;
    Some(name.to_string())
}

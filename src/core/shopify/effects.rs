//! Says what code can do that Shopify's parser left as text, because of a mistake
//! in it or because it doesn't know the tag.
//!
//! When in doubt, it takes a word for a name that the code sets or passes on. A name
//! too many only leaves a read unchecked. A name too few would give a wrong report,
//! in this file or another one.

use crate::core::project::files::FileKind;
use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::Setter;

/// These tags set no name that stands for settings, and pass nothing to another file.
const HARMLESS_TAGS: [&str; 15] = [
    "break",
    "case",
    "continue",
    "cycle",
    "echo",
    "endsnippet",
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
const SETTING_TAGS: [&str; 7] = [
    "assign",
    "capture",
    "decrement",
    "for",
    "increment",
    "snippet",
    "tablerow",
];

/// These tags pass names to another file, or have other tags in them.
const CALLING_TAGS: [&str; 6] = [
    "block",
    "content_for",
    "include",
    "liquid",
    "render",
    "section",
];

/// What a piece of code can do.
#[derive(Default)]
pub struct Effects {
    pub names_set: Vec<String>,
    pub calls: Vec<Call>,
    /// Whether it can render a theme block at a fixed place, by itself or in a snippet.
    pub can_render_static_blocks: bool,
    /// Whether it can set or pass a name while none of Shopify's rules reports the
    /// code. Someone has to be told then why reads aren't checked.
    pub goes_unnoticed: bool,
}

/// `text` is what comes after the tag's name.
pub fn effects_of_tag(tag_name: &str, text: &str) -> Effects {
    if HARMLESS_TAGS.contains(&tag_name) {
        return Effects::default();
    }
    let code = format!("{tag_name} {text}");
    if SETTING_TAGS.contains(&tag_name) {
        return Effects {
            names_set: names_set(&code),
            // Shopify's rules accept a comma at the end of this one.
            goes_unnoticed: tag_name == "tablerow",
            ..Effects::default()
        };
    }
    if matches!(tag_name, "render" | "include")
        && let Some(snippet) = quoted_name(text)
    {
        return Effects {
            calls: vec![Call {
                kind: FileKind::Snippet,
                name: Some(snippet),
                arguments: to_setters(names_passed(&code)),
                shares_names: tag_name == "include",
                is_unread: true,
                is_app_block: false,
            }],
            ..Effects::default()
        };
    }
    if CALLING_TAGS.contains(&tag_name) {
        return effects_of_code(&code);
    }
    effects_of_unknown_tag(tag_name, text)
}

/// For code with any tags in it, such as a whole file.
pub fn effects_of_code(code: &str) -> Effects {
    let passed = names_passed(code);
    let mut names_set = names_set(code);
    // What it passes can be for a `{% snippet %}` in the same file.
    names_set.extend(passed.clone());
    let words = words(code);
    let has_tag = |name: &str| words.iter().any(|word| word.text == name);
    Effects {
        names_set,
        calls: calls_to_any_file(passed, has_tag("render"), has_tag("include")),
        can_render_static_blocks: ["content_for", "include", "render"]
            .into_iter()
            .any(has_tag),
        goes_unnoticed: false,
    }
}

/// How such a tag sets or passes a name isn't known, so every word can be one.
fn effects_of_unknown_tag(tag_name: &str, text: &str) -> Effects {
    let mut names = Vec::new();
    for word in words(text) {
        names.push(word.text);
    }
    // A missing space can make the rest a part of the name: `{%render'a',settings:x%}`.
    let words_in_name = words(tag_name);
    if words_in_name.len() > 1 {
        names.extend(words_in_name.into_iter().map(|word| word.text));
    }
    let has_word = |word: &str| names.iter().any(|name| name == word);
    let calls = calls_to_any_file(names.clone(), has_word("render"), has_word("include"));
    Effects {
        goes_unnoticed: !names.is_empty(),
        names_set: names,
        calls,
        can_render_static_blocks: true,
    }
}

fn calls_to_any_file(names_passed: Vec<String>, can_render: bool, can_include: bool) -> Vec<Call> {
    let mut calls = Vec::new();
    for kind in [FileKind::Snippet, FileKind::Block, FileKind::Section] {
        calls.push(Call {
            kind,
            name: None,
            arguments: to_setters(names_passed.clone()),
            shares_names: can_include && kind == FileKind::Snippet,
            is_unread: can_render || can_include,
            is_app_block: false,
        });
    }
    calls
}

pub fn mentions_settings(code: &str) -> bool {
    words(code).iter().any(|word| word.text == "settings")
}

/// The names in `assign x =`, `for x in` and `capture x`.
fn names_set(code: &str) -> Vec<String> {
    const TAGS_BEFORE_A_NAME: [&str; 4] = ["capture", "decrement", "increment", "snippet"];
    let mut names = Vec::new();
    let mut previous = String::new();
    for word in words(code) {
        let after = code[word.end..].trim_start();
        if after.starts_with('=')
            || first_word(after) == "in"
            || TAGS_BEFORE_A_NAME.contains(&previous.as_str())
        {
            names.push(word.text.clone());
        }
        previous = word.text;
    }
    names
}

/// The names in `x: product`, `with product as x` and `render 'x' with product`.
fn names_passed(code: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut previous = String::new();
    for word in words(code) {
        let after = code[word.end..].trim_start();
        let after_quote = after.strip_prefix(['\'', '"']).unwrap_or("").trim_start();
        if after.starts_with(':')
            || previous == "as"
            || matches!(first_word(after_quote), "with" | "for")
        {
            names.push(word.text.clone());
        }
        previous = word.text;
    }
    names
}

struct Word {
    text: String,
    /// Where it ends in the code, in bytes.
    end: usize,
}

fn words(code: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut position = 0;
    for piece in code.split_inclusive(|c| !is_in_word(c)) {
        let text = piece.trim_end_matches(|c| !is_in_word(c));
        if !text.is_empty() {
            words.push(Word {
                text: text.to_string(),
                end: position + text.len(),
            });
        }
        position += piece.len();
    }
    words
}

/// The word that the code starts with, or nothing when it starts with something else.
fn first_word(code: &str) -> &str {
    code.split(|c| !is_in_word(c)).next().unwrap_or("")
}

fn is_in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn to_setters(names: Vec<String>) -> Vec<Setter> {
    names.into_iter().map(Setter::to_anything).collect()
}

/// `card` for `'card', product: product`.
fn quoted_name(text: &str) -> Option<String> {
    let quote = text.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let (name, _) = text[1..].split_once(quote)?;
    Some(name.to_string())
}

//! Finds which sections, section groups and layout a Liquid file asks for with its tags. gate
//! has to read their settings before anything is rendered.
//!
//! This can find too much, such as a tag in a branch that never runs. The engine says
//! afterwards which of the tags did run.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// What's inside these isn't run.
const NOT_RUN: [&str; 6] = [
    "comment",
    "doc",
    "javascript",
    "raw",
    "schema",
    "stylesheet",
];

/// The files that a layout or a Liquid template asks for, also in its snippets, such as
/// `sections/header.liquid` and `sections/footer-group.json`.
pub fn sections_asked_for(files: &BTreeMap<String, String>, start: &str) -> BTreeSet<String> {
    let mut asked_for = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut waiting = vec![start.to_string()];
    while let Some(path) = waiting.pop() {
        let Some(text) = files.get(&path) else {
            continue;
        };
        if !seen.insert(path) {
            continue;
        }
        for Tag { name, markup } in tags_in(text) {
            let file = name_in_quotes(markup);
            match (name, file) {
                ("section", Some(file)) => {
                    asked_for.insert(format!("sections/{file}.liquid"));
                }
                ("sections", Some(file)) => {
                    asked_for.insert(format!("sections/{file}.json"));
                }
                ("render" | "include", Some(file)) => {
                    // Shopify finds `{% render 'Card' %}` in card.liquid too.
                    let snippet = format!("snippets/{}.liquid", file.trim_end_matches(".liquid"));
                    let found = files.keys().find(|one| one.eq_ignore_ascii_case(&snippet));
                    waiting.extend(found.cloned());
                }
                // `{% include name %}` can be any of them.
                ("include", None) => {
                    let snippets = files.keys().filter(|path| path.starts_with("snippets/"));
                    waiting.extend(snippets.cloned());
                }
                _ => {}
            }
        }
    }
    asked_for
}

/// Which layout a page has around it.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Layout {
    /// Such as `theme`.
    Named(String),
    None,
    /// gate can't tell.
    Unknown,
}

/// The layout of a Liquid template: <https://shopify.dev/docs/api/liquid/tags/layout>
pub fn layout_asked_for(text: &str) -> Layout {
    let tags = tags_in(text).into_iter().filter(|tag| tag.name == "layout");
    let markups: Vec<&str> = tags.map(|tag| tag.markup).collect();
    match markups[..] {
        [] => Layout::Named("theme".to_string()),
        ["none"] => Layout::None,
        [markup] => match name_in_quotes(markup) {
            Some(name) => Layout::Named(name.to_string()),
            None => Layout::Unknown,
        },
        _ => Layout::Unknown,
    }
}

struct Tag<'a> {
    name: &'a str,
    /// What follows the name, without spaces around it.
    markup: &'a str,
}

/// The tags that can run, in their order. Those inside `{% liquid %}` are there too.
fn tags_in(text: &str) -> Vec<Tag<'_>> {
    let mut tags = Vec::new();
    let mut waits_for_end_of = None;
    let starts = text.match_indices("{%");
    let codes = starts.filter_map(|(start, _)| {
        let code = &text[start + 2..];
        let code = &code[..code.find("%}")?];
        Some(code.trim_matches('-').trim())
    });
    for code in codes {
        let lines = match code.strip_prefix("liquid") {
            Some(lines) if lines.starts_with(char::is_whitespace) => lines.lines().collect(),
            _ => vec![code],
        };
        for line in lines {
            let line = line.trim();
            let end = line.find(|letter: char| !letter.is_alphanumeric() && letter != '_');
            let (name, markup) = line.split_at(end.unwrap_or(line.len()));
            if let Some(start) = waits_for_end_of {
                if name.strip_prefix("end") == Some(start) {
                    waits_for_end_of = None;
                }
            } else if NOT_RUN.contains(&name) {
                waits_for_end_of = Some(name);
            } else {
                let markup = markup.trim();
                tags.push(Tag { name, markup });
            }
        }
    }
    tags
}

/// `card` for `'card', product: product`.
fn name_in_quotes(markup: &str) -> Option<&str> {
    let quote = markup
        .chars()
        .next()
        .filter(|first| "'\"".contains(*first))?;
    markup[1..].split_once(quote).map(|(name, _)| name)
}

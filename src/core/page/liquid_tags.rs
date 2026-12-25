//! Finds the tags and outputs in the text of a Liquid file, without parsing it. gate has to
//! know what a file asks for before the engine sees it.

/// What's inside these isn't run.
const NOT_RUN: [&str; 6] = [
    "comment",
    "doc",
    "javascript",
    "raw",
    "schema",
    "stylesheet",
];

/// A tag such as `{% render 'card' %}`, or an output such as `{{ product.title }}`.
pub struct Tag<'a> {
    /// Such as `render`. An output counts as `echo`, which does the same.
    pub name: &'a str,
    /// What follows the name, without spaces around it.
    pub markup: &'a str,
}

/// The tags that can run, in their order. Those inside `{% liquid %}` are there too.
pub fn tags_in(text: &str) -> Vec<Tag<'_>> {
    let mut tags = Vec::new();
    let mut waits_for_end_of = None;
    let mut rest = text;
    while let Some(start) = next_start(rest, waits_for_end_of.is_some()) {
        let is_output = rest[start..].starts_with("{{");
        let code = &rest[start + 2..];
        let Some(end) = code.find(if is_output { "}}" } else { "%}" }) else {
            break;
        };
        rest = &code[end + 2..];
        let code = code[..end].trim_matches('-').trim();
        if is_output {
            tags.push(Tag {
                name: "echo",
                markup: code,
            });
            continue;
        }
        let lines = match code.strip_prefix("liquid") {
            Some(lines) if lines.starts_with(char::is_whitespace) => lines.lines().collect(),
            _ => vec![code],
        };
        for line in lines {
            let tag = name_and_markup(line);
            if let Some(start) = waits_for_end_of {
                if tag.name.strip_prefix("end") == Some(start) {
                    waits_for_end_of = None;
                }
            } else if NOT_RUN.contains(&tag.name) {
                waits_for_end_of = Some(tag.name);
            } else {
                tags.push(tag);
            }
        }
    }
    tags
}

/// Where the next tag or output begins. In a `{% raw %}`, only its end counts.
fn next_start(text: &str, only_tags: bool) -> Option<usize> {
    let tag = text.find("{%");
    let output = if only_tags { None } else { text.find("{{") };
    tag.into_iter().chain(output).min()
}

fn name_and_markup(line: &str) -> Tag<'_> {
    let line = line.trim();
    let end = line.find(|letter: char| !letter.is_alphanumeric() && letter != '_');
    let (name, markup) = line.split_at(end.unwrap_or(line.len()));
    let markup = markup.trim();
    Tag { name, markup }
}

/// What follows `type:` in `'block', type: 'title', id: 'a'`, with `type` as the `wanted` name.
/// `media_type:`, and `type:` inside a text, are something else.
pub fn argument<'a>(markup: &'a str, wanted: &str) -> Option<&'a str> {
    let mut open_quote = None;
    let mut before = ' ';
    for (place, letter) in markup.char_indices() {
        if open_quote.is_some() {
            if open_quote == Some(letter) {
                open_quote = None;
            }
        } else if "'\"".contains(letter) {
            open_quote = Some(letter);
        } else if !before.is_alphanumeric() && !"_-.".contains(before) {
            let rest = markup[place..].strip_prefix(wanted);
            let value = rest.and_then(|rest| rest.trim_start().strip_prefix(':'));
            if let Some(value) = value {
                return Some(value.trim_start());
            }
        }
        before = letter;
    }
    None
}

/// `card` for `'card', product: product`, and what follows it.
pub fn name_in_quotes(markup: &str) -> Option<(&str, &str)> {
    let quote = markup.chars().next();
    let quote = quote.filter(|first| "'\"".contains(*first))?;
    markup[1..].split_once(quote)
}

//! The element that a JSON template has around all of its sections:
//! <https://shopify.dev/docs/storefronts/themes/architecture/templates/json-templates#the-wrapper-property>

const TAGS: [&str; 3] = ["div", "main", "section"];

/// The start and the end of the element for `div#div_id.div_class[attribute-one=value]`.
/// Nothing for anything else than the page describes.
pub fn read_wrapper(written: &str) -> Option<(String, String)> {
    let (written, attributes) = match written.split_once('[') {
        Some((before, rest)) => (before, attributes_in(rest)?),
        None => (written, String::new()),
    };
    let (written, class) = match written.split_once('.') {
        Some((before, class)) => (before, attribute("class", class)?),
        None => (written, String::new()),
    };
    let (tag, id) = match written.split_once('#') {
        Some((tag, id)) => (tag, attribute("id", id)?),
        None => (written, String::new()),
    };
    TAGS.contains(&tag).then(|| {
        (
            format!("<{tag}{id}{class}{attributes}>"),
            format!("</{tag}>"),
        )
    })
}

/// `written` is what follows the first `[`, such as `a=1][b=2]`.
fn attributes_in(written: &str) -> Option<String> {
    let pairs = written.strip_suffix(']')?.split("][");
    pairs
        .map(|pair| {
            let (name, value) = pair.split_once('=')?;
            is_plain(name).then_some(())?;
            attribute(name, value)
        })
        .collect()
}

fn attribute(name: &str, value: &str) -> Option<String> {
    is_plain(value).then(|| format!(" {name}=\"{value}\""))
}

/// The page has no example with quotes, or with two classes.
fn is_plain(text: &str) -> bool {
    let mut letters = text.chars();
    !text.is_empty() && letters.all(|one| one.is_alphanumeric() || "-_:".contains(one))
}

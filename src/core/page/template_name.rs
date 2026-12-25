//! What the path of a template says: the kind of page, and which version of it.

/// The parts of a template's path.
pub struct TemplateName<'a> {
    pub directory: Option<&'a str>,
    pub kind: &'a str,
    pub suffix: Option<&'a str>,
}

/// `template` is the path without its ending, such as `templates/product.gift`.
pub fn name_of(template: &str) -> TemplateName<'_> {
    let name = template.trim_start_matches("templates/");
    let (directory, file) = match name.split_once('/') {
        Some((directory, file)) => (Some(directory), file),
        None => (None, name),
    };
    let (kind, suffix) = match file.split_once('.') {
        // `robots.txt` isn't another version of a template `robots`.
        Some(_) if is_plain_text(template) => (file, None),
        Some((kind, suffix)) => (kind, Some(suffix)),
        None => (file, None),
    };
    TemplateName {
        directory,
        kind,
        suffix,
    }
}

/// Whether it makes a file for machines, such as `templates/robots.txt`, and not a page.
pub fn is_plain_text(template: &str) -> bool {
    template.ends_with(".txt") || template.ends_with(".md")
}

/// What `request.page_type` says, such as `product`.
pub fn page_type_of(template: &str) -> String {
    let TemplateName {
        directory, kind, ..
    } = name_of(template);
    match directory {
        Some("metaobject") => "metaobject".to_string(),
        Some(directory) => format!("{directory}/{kind}"),
        None => kind.to_string(),
    }
}

/// `templates/index` for `templates/index.json`.
pub fn without_ending(path: &str) -> &str {
    path.trim_end_matches(".json").trim_end_matches(".liquid")
}

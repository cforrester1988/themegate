//! Finds the JSON in a `{% schema %}` tag, for code that reads it without Shopify's parser.

/// What stands between `{% schema %}` and `{% endschema %}`, or nothing without them. The
/// lines before it are empty, so that a message about the JSON has the right line.
pub fn schema_text(file: &str) -> Option<String> {
    let (_, start) = find_tag(file, 0, "schema")?;
    // The JSON can have Liquid of its own, in the default of a setting.
    let (end, _) = find_tag(file, start, "endschema")?;
    let lines_before = file[..start].matches('\n').count();
    Some("\n".repeat(lines_before) + &file[start..end])
}

/// Where the first tag with this name starts and ends, looking from `from` on.
fn find_tag(file: &str, from: usize, name: &str) -> Option<(usize, usize)> {
    let is_it = |start: &usize| {
        let tag = file[start + 2..].trim_start_matches('-').trim_start();
        let after = tag.strip_prefix(name);
        after.is_some_and(|after| after.starts_with(['-', '%', ' ', '\t', '\r', '\n']))
    };
    let starts = file[from..].match_indices("{%");
    let start = starts.map(|(place, _)| from + place).find(is_it)?;
    let end = start + file[start..].find("%}")? + 2;
    Some((start, end))
}

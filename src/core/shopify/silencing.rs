//! Finds where a file's `theme-check-disable` comments silence a check.
//!
//! Ported from Shopify's theme-check, `src/runner.rs` (see THIRD-PARTY-NOTICES),
//! which only does this for its own rules. The oddities are Shopify's: a comment
//! has to do the same for our checks.

use theme_check::ast::Document;
use theme_check::ast::Markup;
use theme_check::ast::Node;
use theme_check::ast::NodeRef;
use theme_check::ast::Span;
use theme_check::visitor::find_current_node;
use theme_check::visitor::walk;

use crate::core::report::Place;
use crate::core::report::Position;
use crate::core::shopify::source_text::SourceText;

/// A comment that names no check is about all of them.
const ALL_CHECKS: &str = "@all";

/// The part of a file where one check is silent.
#[derive(Clone, Debug, PartialEq)]
pub struct SilencedRange {
    check: String,
    from: Position,
    /// Nothing when it goes on to the end of the file.
    to: Option<Position>,
}

impl SilencedRange {
    pub fn covers(&self, check: &str, place: &Place) -> bool {
        (self.check == check || self.check == ALL_CHECKS)
            && place.start >= self.from
            && self.to.is_none_or(|to| place.end <= to)
    }
}

pub fn find_silenced_ranges(document: &Document, source: &SourceText) -> Vec<SilencedRange> {
    let root = NodeRef::Document(document);
    let mut ranges = Vec::new();
    for node in walk(root) {
        let comment = match node {
            NodeRef::LiquidRawTag(tag) if tag.name == "comment" => tag.body.value.as_ref(),
            NodeRef::LiquidTag(tag) if tag.name == "#" => tag.markup.as_str().unwrap_or(""),
            _ => continue,
        };
        let Some((command, checks)) = parse_comment(comment) else {
            continue;
        };
        for check in checks {
            match command {
                Command::DisableNextLine => {
                    if let Some(next) = next_line(root, node) {
                        ranges.push(SilencedRange {
                            check: check.to_string(),
                            from: source.position(next.start),
                            to: Some(source.position(next.end)),
                        });
                    }
                }
                Command::Disable => ranges.push(SilencedRange {
                    check: check.to_string(),
                    from: source.position(node.span().end),
                    to: None,
                }),
                Command::Enable => {
                    enable_again(&mut ranges, check, source.position(node.span().start));
                }
            }
        }
    }
    ranges
}

#[derive(Clone, Copy)]
enum Command {
    DisableNextLine,
    Disable,
    Enable,
}

/// The command in a comment and the checks it names.
fn parse_comment(comment: &str) -> Option<(Command, Vec<&str>)> {
    let text = comment.trim().strip_prefix("theme-check-")?;
    let (command, names) = if let Some(rest) = text.strip_prefix("disable-next-line") {
        (Command::DisableNextLine, rest)
    } else if let Some(rest) = text.strip_prefix("disable") {
        (Command::Disable, rest)
    } else {
        (Command::Enable, text.strip_prefix("enable")?)
    };
    let names = names.strip_prefix(' ').unwrap_or(names);
    let names = names.lines().next().unwrap_or("");
    if names.is_empty() {
        return Some((command, vec![ALL_CHECKS]));
    }
    // Only spaces after a comma are left out. Any others are taken for a part of the name.
    let mut checks: Vec<&str> = names.split(',').collect();
    for check in checks.iter_mut().skip(1) {
        *check = check.trim_start_matches(' ');
    }
    Some((command, checks))
}

/// Ends the last range of the check. Without a range of its own, a comment that
/// names no check ends the open ranges of every check.
fn enable_again(ranges: &mut [SilencedRange], check: &str, end: Position) {
    if let Some(last) = ranges.iter_mut().rfind(|range| range.check == check) {
        last.to = Some(end);
    } else if check == ALL_CHECKS {
        for range in ranges.iter_mut().filter(|range| range.to.is_none()) {
            range.to = Some(end);
        }
    }
}

/// What `disable-next-line` is about: the next output, or the next tag or
/// element without what's inside it.
fn next_line<'a>(root: NodeRef<'a>, comment: NodeRef<'a>) -> Option<Span> {
    let (current, parents) = find_current_node(root, comment.span().end);
    let parent = *parents.last()?;
    let next = sibling_after(parent, current).or_else(|| {
        // The comment was the last thing in its parent.
        let grandparent = parents.len().checked_sub(2).map(|index| parents[index])?;
        sibling_after(grandparent, parent)
    })?;
    Some(match next {
        NodeRef::LiquidRawTag(tag) if tag.name == "doc" => tag.span,
        NodeRef::LiquidRawTag(tag) => tag.start_tag,
        NodeRef::LiquidTag(tag) => tag.start_tag,
        NodeRef::LiquidBranch(branch) => branch.start_tag,
        NodeRef::HtmlElement(element) => element.start_tag,
        NodeRef::HtmlVoidElement(element) => element.start_tag,
        NodeRef::HtmlSelfClosingElement(element) => element.start_tag,
        NodeRef::HtmlRawNode(element) => element.start_tag,
        NodeRef::HtmlDanglingMarkerClose(element) => element.start_tag,
        other => other.span(),
    })
}

fn sibling_after<'a>(parent: NodeRef<'a>, node: NodeRef<'a>) -> Option<NodeRef<'a>> {
    let siblings: &[Node] = match parent {
        NodeRef::LiquidTag(tag) => match (&tag.markup, &tag.children) {
            // The lines of a `{% liquid %}` tag.
            (Markup::Nodes(lines), _) => lines,
            (_, Some(children)) => children,
            _ => &[],
        },
        NodeRef::Document(document) => &document.children,
        NodeRef::LiquidBranch(branch) => &branch.children,
        NodeRef::HtmlElement(element) => &element.children,
        NodeRef::RawMarkup(raw) => &raw.nodes,
        _ => &[],
    };
    let index = siblings
        .iter()
        .position(|sibling| sibling.to_ref().ptr_eq(&node))?;
    siblings.get(index + 1).map(Node::to_ref)
}

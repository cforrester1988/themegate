//! Reads one Liquid file into plain data: the names it reads, the names it sets
//! and the files it renders. The model works with this, not with the syntax tree.

use theme_check::ast::BlockMarkup;
use theme_check::ast::ContentForMarkup;
use theme_check::ast::Document;
use theme_check::ast::LiquidRawTag;
use theme_check::ast::LiquidTag;
use theme_check::ast::LiquidVariable;
use theme_check::ast::Markup;
use theme_check::ast::NamedArgument;
use theme_check::ast::Node;
use theme_check::ast::NodeRef;
use theme_check::ast::RenderMarkup;
use theme_check::ast::Span;
use theme_check::ast::VariableLookup;
use theme_check::ast::visit_liquid;

use crate::core::project::files::FileKind;
use crate::core::project::files::LiquidPath;
use crate::core::shopify::schema::Schema;
use crate::core::shopify::schema::read_schema;
use crate::core::shopify::silencing::SilencedRange;
use crate::core::shopify::silencing::find_silenced_ranges;
use crate::core::shopify::source_text::SourceText;

/// The filters that only leave items out of a list, so what's left is the same kind of thing.
const FILTERS_THAT_KEEP_ITEMS: [&str; 2] = ["where", "reject"];

pub struct LiquidFile {
    pub name: String,
    pub kind: FileKind,
    pub source: SourceText,
    /// Shopify's rules report the error itself.
    pub has_syntax_error: bool,
    /// Every use of a variable with something behind it, such as `product.title`.
    pub lookups: Vec<Lookup>,
    /// Tags and outputs that couldn't be read and mention `settings`.
    pub unread_settings: Vec<Span>,
    pub assignments: Vec<Assignment>,
    /// The parameters that its `{% doc %}` declares.
    pub parameters: Vec<String>,
    pub calls: Vec<Call>,
    pub schema: Schema,
    pub silenced: Vec<SilencedRange>,
}

/// A variable and what's read from it: `block.settings['size']` has the
/// variable `block` and the keys `settings` and `size`.
#[derive(Clone, Debug, PartialEq)]
pub struct Lookup {
    pub variable: String,
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    /// Nothing for a key that isn't written out, such as `[name]` or `[0]`.
    pub name: Option<String>,
    pub span: Span,
}

/// A name that the file gives a value, with `assign`, `capture`, a loop or a counter.
#[derive(Debug)]
pub struct Assignment {
    pub name: String,
    pub value: Value,
}

#[derive(Debug, PartialEq)]
pub enum Value {
    /// The same thing as this one: `assign s = block.settings`.
    SameAs(Lookup),
    /// Each item in turn: `for block in section.blocks`.
    ItemOf(Lookup),
    Other,
}

/// A place where the file renders another one of the theme's files.
#[derive(Debug)]
pub struct Call {
    pub kind: FileKind,
    /// Nothing when it can be any file of this kind.
    pub name: Option<String>,
    /// The names that the other file gets a value for.
    pub arguments: Vec<String>,
    /// `{% include %}` runs the other file as if its code stood here, so all
    /// names are shared, in both directions.
    pub shares_names: bool,
}

pub fn read_liquid_file(file: LiquidPath, text: String) -> LiquidFile {
    let source = SourceText::new(&file.path, text);
    // Shopify's parser refuses a whole file when the HTML in it is wrong. What the
    // file gives to others still counts then, so its Liquid is read by itself.
    let parsed = liquid_parser::parse(&source.text);
    let has_syntax_error = parsed.is_err();
    let document = parsed.or_else(|_| liquid_parser::parse_liquid(&source.text));

    let mut found = Found::default();
    let mut schema = Schema::Unreadable("the file has a syntax error".to_string());
    let mut silenced = Vec::new();
    match &document {
        Ok(document) => {
            let schema_tags = found.look_at_all(document);
            schema = read_schema(&schema_tags, &source);
            silenced = find_silenced_ranges(document, &source);
        }
        Err(_) => found.assume_every_word(&source.text),
    }
    LiquidFile {
        name: file.name,
        kind: file.kind,
        has_syntax_error,
        lookups: found.lookups,
        unread_settings: found.unread_settings,
        assignments: found.assignments,
        parameters: found.parameters,
        calls: found.calls,
        schema,
        silenced,
        source,
    }
}

/// What was found so far.
#[derive(Default)]
struct Found {
    lookups: Vec<Lookup>,
    unread_settings: Vec<Span>,
    assignments: Vec<Assignment>,
    parameters: Vec<String>,
    calls: Vec<Call>,
}

impl Found {
    /// Returns the schema tags, which are read separately.
    fn look_at_all<'a>(&mut self, document: &'a Document<'a>) -> Vec<&'a LiquidRawTag<'a>> {
        let mut schema_tags = Vec::new();
        visit_liquid(NodeRef::Document(document), |node, parents, is_exit| {
            if is_exit || parents.iter().any(|parent| is_plain_text(*parent)) {
                return;
            }
            match node {
                NodeRef::LiquidRawTag(tag) if tag.name == "schema" => schema_tags.push(tag),
                _ => self.look_at(node),
            }
        });
        schema_tags
    }

    fn look_at(&mut self, node: NodeRef) {
        match node {
            NodeRef::VariableLookup(lookup) if !lookup.lookups.is_empty() => {
                self.lookups.extend(to_lookup(lookup));
            }
            NodeRef::AssignMarkup(assign) => {
                self.assign(&assign.name, to_value(&assign.value));
            }
            NodeRef::ForMarkup(for_loop) => {
                let value = match for_loop.collection.as_ref() {
                    Node::VariableLookup(list) => {
                        to_lookup(list).map_or(Value::Other, Value::ItemOf)
                    }
                    _ => Value::Other,
                };
                self.assign(&for_loop.variable_name, value);
            }
            NodeRef::LiquidDocParamNode(parameter) => {
                self.parameters.push(parameter.param_name.value.to_string());
            }
            NodeRef::LiquidTag(tag) => self.look_at_tag(tag),
            NodeRef::LiquidBranch(branch) => {
                self.note_if_unread(&branch.markup, branch.markup_span)
            }
            NodeRef::LiquidVariableOutput(output) => {
                self.note_if_unread(&output.markup, output.markup_span);
            }
            _ => {}
        }
    }

    fn look_at_tag(&mut self, tag: &LiquidTag) {
        match &tag.markup {
            // An inline comment, such as `{% # settings.x %}`.
            _ if tag.name == "#" => {}
            Markup::Str(text) => {
                // The parser doesn't know the quotes in `{% capture 'name' %}`, but they're allowed.
                if !sets_its_markup(&tag.name) {
                    self.note_if_unread(&tag.markup, tag.markup_span);
                }
                self.assume_every_word_from(&tag.name, text);
            }
            Markup::Node(markup) => match markup.as_ref() {
                Node::VariableLookup(lookup) if sets_its_markup(&tag.name) => {
                    self.assign(lookup.name.as_deref().unwrap_or_default(), Value::Other);
                }
                Node::RenderMarkup(render) => {
                    self.calls.push(render_call(render, tag.name == "include"));
                }
                Node::ContentForMarkup(content_for) => self.calls.push(block_call(content_for)),
                Node::BlockMarkup(block) => self.calls.push(named_call(FileKind::Block, block)),
                Node::SectionMarkup(section) => {
                    self.calls.push(named_call(FileKind::Section, section));
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn assign(&mut self, name: &str, value: Value) {
        self.assignments.push(Assignment {
            name: name.to_string(),
            value,
        });
    }

    /// Notes a tag or output whose content Shopify's parser left as text.
    fn note_if_unread(&mut self, markup: &Markup, span: Span) {
        if let Markup::Str(text) = markup
            && words(text).any(|word| word == "settings")
        {
            self.unread_settings.push(span);
        }
    }

    /// For a tag that couldn't be read: takes every word in it for a name that
    /// it sets or passes on. That's too many, but it can't lead to a wrong report.
    fn assume_every_word_from(&mut self, tag_name: &str, text: &str) {
        let kind = match tag_name {
            "render" | "include" => FileKind::Snippet,
            "content_for" | "block" => FileKind::Block,
            "section" => FileKind::Section,
            _ => {
                if matches!(tag_name, "assign" | "for" | "tablerow") || sets_its_markup(tag_name) {
                    for word in words(text) {
                        self.assign(word, Value::Other);
                    }
                }
                return;
            }
        };
        self.calls.push(Call {
            kind,
            name: None,
            arguments: words(text).map(str::to_string).collect(),
            shares_names: false,
        });
    }

    /// The same for a file that couldn't be read at all.
    fn assume_every_word(&mut self, text: &str) {
        self.note_if_unread(&Markup::Str(text.into()), Span::new(0, 0));
        for tag_name in ["render", "block", "section", "assign"] {
            self.assume_every_word_from(tag_name, text);
        }
    }
}

/// Shopify serves the text in these two tags as it is, without running the Liquid in it.
fn is_plain_text(node: NodeRef) -> bool {
    match node {
        NodeRef::LiquidRawTag(tag) => tag.name == "javascript" || tag.name == "stylesheet",
        _ => false,
    }
}

/// Whether the tag gives a value to the name written in it.
fn sets_its_markup(tag_name: &str) -> bool {
    matches!(tag_name, "capture" | "increment" | "decrement")
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
}

/// Nothing for a lookup without a variable, such as `['product'].title`.
fn to_lookup(lookup: &VariableLookup) -> Option<Lookup> {
    let keys = lookup.lookups.iter().map(|key| Key {
        name: match key {
            Node::String(text) => Some(text.value.to_string()),
            _ => None,
        },
        span: key.span(),
    });
    Some(Lookup {
        variable: lookup.name.as_ref()?.to_string(),
        keys: keys.collect(),
    })
}

fn to_value(value: &LiquidVariable) -> Value {
    let keeps_items = value
        .filters
        .iter()
        .all(|filter| FILTERS_THAT_KEEP_ITEMS.contains(&filter.name.as_ref()));
    match value.expression.as_ref() {
        Node::VariableLookup(lookup) if keeps_items => {
            to_lookup(lookup).map_or(Value::Other, Value::SameAs)
        }
        _ => Value::Other,
    }
}

fn render_call(render: &RenderMarkup, shares_names: bool) -> Call {
    let name = match render.snippet.as_ref() {
        Node::String(name) => Some(name.value.to_string()),
        _ => None,
    };
    let mut arguments = argument_names(&render.args);
    if render.variable.is_some() {
        // `render 'card' with product as item` sets `item`, and without `as` it sets `card`.
        let alias = render.alias.as_ref().map(|alias| alias.value.to_string());
        arguments.extend(alias.or_else(|| name.clone()));
    }
    Call {
        kind: FileKind::Snippet,
        name,
        arguments,
        shares_names,
    }
}

/// `{% content_for 'block', type: 'price', id: 'a' %}` renders one block, and
/// `{% content_for 'blocks' %}` any of them.
fn block_call(content_for: &ContentForMarkup) -> Call {
    let block_type = content_for.args.iter().find(|arg| arg.name == "type");
    Call {
        kind: FileKind::Block,
        name: match block_type.map(|arg| arg.value.as_ref()) {
            Some(Node::String(name)) => Some(name.value.to_string()),
            _ => None,
        },
        arguments: argument_names(&content_for.args),
        shares_names: false,
    }
}

fn named_call(kind: FileKind, markup: &BlockMarkup) -> Call {
    Call {
        kind,
        name: Some(markup.name.value.to_string()),
        arguments: argument_names(&markup.args),
        shares_names: false,
    }
}

fn argument_names(arguments: &[NamedArgument]) -> Vec<String> {
    arguments.iter().map(|arg| arg.name.to_string()).collect()
}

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
use theme_check::visitor::walk;

use crate::core::project::files::FileKind;
use crate::core::project::files::LiquidPath;
use crate::core::shopify::effects::Effects;
use crate::core::shopify::effects::effects_of_code;
use crate::core::shopify::effects::effects_of_tag;
use crate::core::shopify::effects::mentions_settings;
use crate::core::shopify::schema::Schema;
use crate::core::shopify::schema::read_schema;
use crate::core::shopify::silencing::SilencedRange;
use crate::core::shopify::silencing::find_silenced_ranges;
use crate::core::shopify::source_text::SourceText;
use crate::core::shopify::steps::Step;
use crate::core::shopify::steps::read_steps;
use crate::core::shopify::type_names::TypeName;
use crate::core::shopify::type_names::read_type_name;

/// The filters that only leave items out of a list, so what's left is the same kind of thing.
const FILTERS_THAT_KEEP_ITEMS: [&str; 2] = ["where", "reject"];

pub struct LiquidFile {
    pub name: String,
    pub kind: FileKind,
    pub source: SourceText,
    /// Where Shopify's parser gave up on the file, if it did.
    pub syntax_error: Option<Span>,
    /// Every use of a variable with something behind it, such as `product.title`.
    pub lookups: Vec<Lookup>,
    /// Code that mentions `settings` and that Shopify's parser left as text.
    pub unread_settings: Vec<Span>,
    /// Every name that the file gives a value.
    pub setters: Vec<Setter>,
    /// Names that code left as text can set, among those above.
    pub names_in_unread_code: Vec<String>,
    /// What the file does, in order. Empty when nothing in it can be read.
    pub steps: Vec<Step>,
    /// The parameters that its `{% doc %}` declares.
    pub parameters: Vec<Parameter>,
    pub calls: Vec<Call>,
    /// Whether it's a template that says `{% layout none %}`.
    pub has_no_layout: bool,
    /// Whether it has `{% content_for 'block' %}`, or code left as text that can do the same.
    pub can_render_static_blocks: bool,
    /// Code left as text that can change what names mean, though none of Shopify's
    /// rules reports it.
    pub unread_code: Vec<Span>,
    /// Only sections and blocks have one.
    pub schema: Schema,
    /// Where the JSON of each `{% schema %}` is, whatever the kind of file. None in a file that
    /// can't be parsed.
    pub schema_json: Vec<Span>,
    pub silenced: Vec<SilencedRange>,
}

pub struct Parameter {
    pub name: String,
    /// Nothing when it has no type, or one that Shopify doesn't know.
    pub type_name: Option<TypeName>,
}

/// A variable and what's read from it: `block.settings['size']` has the
/// variable `block` and the keys `settings` and `size`.
#[derive(Clone, Debug)]
pub struct Lookup {
    /// Empty when it isn't written out, as in `[name].title`.
    pub variable: String,
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug)]
pub struct Key {
    /// Nothing for a key that isn't written out, such as `[name]` or `[0]`.
    pub name: Option<String>,
    /// Whether it's a number, as in `images[0]`.
    pub is_number: bool,
    /// The variable in the brackets of `images[name]`.
    pub variable: Option<Lookup>,
    /// Without the quotes, if it has any.
    pub span: Span,
}

/// A name that gets a value: with `assign`, `capture`, a loop or a counter, or as
/// an argument for another file.
#[derive(Clone, Debug)]
pub struct Setter {
    pub name: String,
    pub value: Value,
}

impl Setter {
    /// For a name that gets a value we know nothing about.
    pub fn to_anything(name: String) -> Setter {
        Setter {
            name,
            value: Value::MadeFrom(Vec::new()),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Value {
    /// The same thing as this one: `assign s = block.settings`.
    SameAs(Lookup),
    /// Each item in turn: `for block in section.blocks`.
    ItemOf(Lookup),
    /// One of these, or something else: `assign s = settings | default: product`.
    MadeFrom(Vec<Lookup>),
}

/// A place where the file renders another one of the theme's files.
#[derive(Debug)]
pub struct Call {
    pub kind: FileKind,
    /// Nothing when it can be any file of this kind.
    pub name: Option<String>,
    /// What the other file gets. One has an empty name in `{% include kind with product %}`,
    /// where it's called after the snippet, whichever that is.
    pub arguments: Vec<Setter>,
    /// `{% include %}` runs the other file as if its code stood here, so all
    /// names are shared, in both directions.
    pub shares_names: bool,
    /// Whether Shopify's parser left the tag as text, so it can pass less than `arguments`.
    pub is_unread: bool,
    /// `{% render block %}` renders an app's block or a `{% snippet %}` in the same file. Liquid
    /// only takes a written name for a snippet with its own file.
    pub is_app_block: bool,
}

pub fn read_liquid_file(file: LiquidPath, text: String) -> LiquidFile {
    let source = SourceText::new(&file.path, text);
    // Shopify's parser refuses a whole file when the HTML in it is wrong. What the
    // file gives to others still counts then, so its Liquid is read by itself.
    let parsed = liquid_parser::parse(&source.text);
    let syntax_error = parsed.as_ref().err();
    let syntax_error = syntax_error.map(|error| Span::new(error.range.start, error.range.end));
    let document = parsed.or_else(|_| liquid_parser::parse_liquid(&source.text));

    let mut found = Found::default();
    let mut schema = Schema::Missing;
    let mut schema_json = Vec::new();
    let mut silenced = Vec::new();
    let mut steps = Vec::new();
    let mut has_no_layout = false;
    match &document {
        Ok(document) => {
            let schema_tags = found.look_at_all(document, &source.text);
            schema = read_schema(&schema_tags, &source);
            let json_of = |tag: &&LiquidRawTag| Span::new(tag.start_tag.end, tag.end_tag.start);
            schema_json = schema_tags.iter().map(json_of).collect();
            silenced = find_silenced_ranges(document, &source);
            steps = read_steps(document, &source.text);
            has_no_layout = file.kind == FileKind::Template && says_layout_none(document);
        }
        Err(_) => {
            found.add_code_left_as_text(&source.text, Span::new(0, source.text.len()));
            // Nothing tells where a schema starts and ends in it.
            if source.text.contains("schema") {
                schema = Schema::Unreadable("the file has a syntax error".to_string());
            }
        }
    }
    if !matches!(file.kind, FileKind::Section | FileKind::Block) {
        // Shopify doesn't use it there.
        schema = Schema::Missing;
    }
    LiquidFile {
        name: file.name,
        kind: file.kind,
        syntax_error,
        lookups: found.lookups,
        unread_settings: found.unread_settings,
        setters: found.setters,
        names_in_unread_code: found.names_in_unread_code,
        steps,
        parameters: found.parameters,
        calls: found.calls,
        has_no_layout,
        can_render_static_blocks: found.can_render_static_blocks,
        unread_code: found.unread_code,
        schema,
        schema_json,
        silenced,
        source,
    }
}

/// What was found so far.
#[derive(Default)]
struct Found {
    lookups: Vec<Lookup>,
    unread_settings: Vec<Span>,
    setters: Vec<Setter>,
    names_in_unread_code: Vec<String>,
    parameters: Vec<Parameter>,
    calls: Vec<Call>,
    can_render_static_blocks: bool,
    unread_code: Vec<Span>,
}

impl Found {
    /// Returns the schema tags, which are read separately.
    fn look_at_all<'a>(
        &mut self,
        document: &'a Document<'a>,
        text: &str,
    ) -> Vec<&'a LiquidRawTag<'a>> {
        let mut schema_tags = Vec::new();
        visit_liquid(NodeRef::Document(document), |node, parents, is_exit| {
            if is_exit || parents.iter().any(|parent| does_not_run(*parent)) {
                return;
            }
            match node {
                NodeRef::LiquidRawTag(tag) if tag.name == "schema" => schema_tags.push(tag),
                NodeRef::LiquidRawTag(tag) if tag.name == "doc" => {
                    self.parameters.extend(parameters_of(tag));
                }
                _ => self.look_at(node, text),
            }
        });
        schema_tags
    }

    fn look_at(&mut self, node: NodeRef, text: &str) {
        match node {
            NodeRef::VariableLookup(lookup) if !lookup.lookups.is_empty() => {
                self.lookups.push(to_lookup(lookup));
            }
            NodeRef::AssignMarkup(assign) => self.set(&assign.name, assigned_value(&assign.value)),
            NodeRef::ForMarkup(for_loop) => {
                self.set(&for_loop.variable_name, item_of(&for_loop.collection));
            }
            NodeRef::LiquidTag(tag) => self.look_at_tag(tag),
            NodeRef::LiquidBranch(branch) => {
                self.note_unread_settings(&branch.markup, branch.markup_span);
            }
            NodeRef::LiquidVariableOutput(output) => {
                self.note_unread_settings(&output.markup, output.markup_span);
            }
            // The parser doesn't look for tags in these three.
            NodeRef::TextNode(_) | NodeRef::HtmlDoctype(_) | NodeRef::YAMLFrontmatter(_) => {
                let span = node.span();
                let text = text.get(span.start..span.end).unwrap_or("");
                if text.contains("{%") || text.contains("{{") {
                    self.add_code_left_as_text(text, span);
                    self.unread_code.push(span);
                }
            }
            _ => {}
        }
    }

    fn look_at_tag(&mut self, tag: &LiquidTag) {
        match &tag.markup {
            Markup::Str(text) => {
                // The parser doesn't know the quotes in `{% capture 'name' %}`, but they're allowed.
                if tag.name != "#" && tag.name != "capture" {
                    self.note_unread_settings(&tag.markup, tag.markup_span);
                }
                let effects = effects_of_tag(&tag.name, text);
                if effects.goes_unnoticed {
                    self.unread_code.push(tag.start_tag);
                }
                self.add(effects);
            }
            Markup::Node(markup) => match markup.as_ref() {
                Node::VariableLookup(lookup)
                    if matches!(tag.name.as_ref(), "capture" | "increment" | "decrement") =>
                {
                    let name = to_lookup(lookup).variable;
                    self.setters.push(Setter::to_anything(name));
                }
                Node::RenderMarkup(render) => {
                    let call = render_call(render, tag.name == "include");
                    if call.name.is_none() {
                        // It can be a `{% snippet %}` in this file, which reads names like these.
                        self.setters.extend(call.arguments.iter().cloned());
                    }
                    self.calls.push(call);
                }
                Node::ContentForMarkup(content_for) => {
                    if content_for.content_for_type.value == "block" {
                        self.can_render_static_blocks = true;
                    }
                    self.calls.push(block_call(content_for));
                }
                Node::BlockMarkup(block) => self.calls.push(named_call(FileKind::Block, block)),
                Node::SectionMarkup(section) => {
                    self.calls.push(named_call(FileKind::Section, section));
                }
                _ => {}
            },
            Markup::Nodes(_) | Markup::None => {}
        }
    }

    fn set(&mut self, name: &str, value: Value) {
        self.setters.push(Setter {
            name: name.to_string(),
            value,
        });
    }

    fn add(&mut self, effects: Effects) {
        let names = effects.names_set.iter().cloned();
        self.setters.extend(names.map(Setter::to_anything));
        self.names_in_unread_code.extend(effects.names_set);
        self.calls.extend(effects.calls);
        self.can_render_static_blocks |= effects.can_render_static_blocks;
    }

    fn add_code_left_as_text(&mut self, code: &str, span: Span) {
        if mentions_settings(code) {
            self.unread_settings.push(span);
        }
        self.add(effects_of_code(code));
    }

    /// Notes a tag or output when its content was left as text.
    fn note_unread_settings(&mut self, markup: &Markup, span: Span) {
        if let Markup::Str(text) = markup
            && mentions_settings(text)
        {
            self.unread_settings.push(span);
        }
    }
}

/// Whether what's inside is text for Shopify, even when it looks like Liquid.
pub fn does_not_run(node: NodeRef) -> bool {
    // `{% style %}` is the one raw tag with Liquid that runs.
    matches!(node, NodeRef::LiquidRawTag(tag) if tag.name != "style")
}

/// Only a tag that always runs counts, and only when it's the one tag of its kind.
fn says_layout_none(document: &Document) -> bool {
    let is_layout_tag =
        |node: &NodeRef| matches!(node, NodeRef::LiquidTag(tag) if tag.name == "layout");
    let nodes = walk(NodeRef::Document(document));
    let at_top = document.children.iter().any(|node| match node {
        Node::LiquidTag(tag) if tag.name == "layout" => match &tag.markup {
            Markup::Node(name) => {
                matches!(name.as_ref(), Node::VariableLookup(name) if to_lookup(name).variable == "none")
            }
            _ => false,
        },
        _ => false,
    });
    at_top && nodes.filter(is_layout_tag).count() == 1
}

fn parameters_of(doc_tag: &LiquidRawTag) -> Vec<Parameter> {
    let mut parameters = Vec::new();
    for node in walk(NodeRef::LiquidRawTag(doc_tag)) {
        if let NodeRef::LiquidDocParamNode(parameter) = node {
            let type_name = parameter.param_type.as_ref();
            parameters.push(Parameter {
                name: parameter.param_name.value.to_string(),
                type_name: type_name.and_then(|written| read_type_name(&written.value)),
            });
        }
    }
    parameters
}

pub fn to_lookup(lookup: &VariableLookup) -> Lookup {
    let mut keys: Vec<Key> = lookup.lookups.iter().map(to_key).collect();
    let variable = match &lookup.name {
        Some(name) => name.to_string(),
        // `['settings'].x` is the same as `settings.x`.
        None if !keys.is_empty() => keys.remove(0).name.unwrap_or_default(),
        None => String::new(),
    };
    Lookup { variable, keys }
}

fn to_key(key: &Node) -> Key {
    let Node::String(text) = key else {
        return Key {
            name: None,
            is_number: matches!(key, Node::Number(_)),
            variable: match key {
                Node::VariableLookup(lookup) => Some(to_lookup(lookup)),
                _ => None,
            },
            span: key.span(),
        };
    };
    // A name after a dot has no quotes.
    let quotes = if text.single.is_some() { 1 } else { 0 };
    Key {
        name: Some(text.value.to_string()),
        is_number: false,
        variable: None,
        span: Span::new(text.span.start + quotes, text.span.end - quotes),
    }
}

fn assigned_value(assigned: &LiquidVariable) -> Value {
    let keeps_items = assigned
        .filters
        .iter()
        .all(|filter| FILTERS_THAT_KEEP_ITEMS.contains(&filter.name.as_ref()));
    if keeps_items {
        to_value(&assigned.expression)
    } else {
        made_from(NodeRef::LiquidVariable(assigned))
    }
}

fn to_value(expression: &Node) -> Value {
    match expression {
        Node::VariableLookup(lookup) => Value::SameAs(to_lookup(lookup)),
        _ => made_from(expression.to_ref()),
    }
}

fn item_of(list: &Node) -> Value {
    match list {
        Node::VariableLookup(list) => Value::ItemOf(to_lookup(list)),
        _ => made_from(list.to_ref()),
    }
}

fn made_from(node: NodeRef) -> Value {
    let mut lookups = Vec::new();
    for part in walk(node) {
        if let NodeRef::VariableLookup(lookup) = part {
            lookups.push(to_lookup(lookup));
        }
    }
    Value::MadeFrom(lookups)
}

fn render_call(render: &RenderMarkup, shares_names: bool) -> Call {
    let name = match render.snippet.as_ref() {
        Node::String(name) => Some(name.value.to_string()),
        _ => None,
    };
    let mut arguments = to_setters(&render.args);
    if let Some(variable) = &render.variable {
        // `render 'card' with product as item` sets `item`, and without `as` it sets `card`.
        let alias = render.alias.as_ref().map(|alias| alias.value.to_string());
        arguments.push(Setter {
            name: alias.or_else(|| name.clone()).unwrap_or_default(),
            value: match variable.kind {
                "for" => item_of(&variable.name),
                _ => to_value(&variable.name),
            },
        });
    }
    Call {
        kind: FileKind::Snippet,
        is_app_block: name.is_none() && !shares_names,
        name,
        arguments,
        shares_names,
        is_unread: false,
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
        arguments: to_setters(&content_for.args),
        shares_names: false,
        is_unread: false,
        is_app_block: false,
    }
}

fn named_call(kind: FileKind, markup: &BlockMarkup) -> Call {
    Call {
        kind,
        name: Some(markup.name.value.to_string()),
        arguments: to_setters(&markup.args),
        shares_names: false,
        is_unread: false,
        is_app_block: false,
    }
}

fn to_setters(arguments: &[NamedArgument]) -> Vec<Setter> {
    let setters = arguments.iter().map(|argument| Setter {
        name: argument.name.to_string(),
        value: to_value(&argument.value),
    });
    setters.collect()
}

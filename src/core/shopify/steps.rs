//! Reads what a file's Liquid does as a list of steps, in the order in which it runs.
//! Type tracking follows these instead of the syntax tree.

use std::collections::BTreeSet;

use theme_check::ast::Comparison as ComparisonNode;
use theme_check::ast::Document;
use theme_check::ast::LiquidBranch;
use theme_check::ast::LiquidTag;
use theme_check::ast::LiquidVariable;
use theme_check::ast::LogicalExpression;
use theme_check::ast::Markup;
use theme_check::ast::Node;
use theme_check::ast::NodeRef;
use theme_check::ast::Span;

use crate::core::shopify::captured_text::captured_parts;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::to_expression;
use crate::core::shopify::expressions::variable_to_expression;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::liquid_file::does_not_run;
use crate::core::shopify::liquid_file::to_lookup;
use crate::core::shopify::render_tag::RenderTag;
use crate::core::shopify::render_tag::read_render_tag;

#[derive(Debug)]
pub enum Step {
    /// Something is read from a variable, as in `product.title`.
    Read {
        lookup: Lookup,
        /// Whether the code only asks if there's a value, as `{% if item.author %}` does.
        is_question: bool,
    },
    /// The same inside `{% snippet %}`, where names mean something else.
    ReadInSnippet(Lookup),
    /// `a == b`, and each value after a `{% when %}`.
    Compare(Comparison),
    /// `{% assign %}`
    Set { name: String, value: Expression },
    /// `{% capture %}`, which makes a text of what its content prints.
    Capture {
        name: String,
        body: Vec<Step>,
        /// The texts and values that it puts together. Nothing when it does more than that.
        parts: Option<Vec<Expression>>,
    },
    /// `{{ product.title }}` and `{% echo %}`
    Print(Expression),
    /// `{% increment %}` and `{% decrement %}`
    Count(String),
    /// `{% for %}` and `{% tablerow %}`
    Loop(Loop),
    /// `{% break %}` and `{% continue %}`
    LeaveLoop,
    /// `{% render %}` and `{% include %}`
    Render(RenderTag),
    /// Only one of the lists runs, as in `{% if %}` and `{% case %}`.
    Branches {
        branches: Vec<Vec<Step>>,
        /// Whether one of them always runs, because there's an `{% else %}`.
        one_always_runs: bool,
    },
    /// A tag that gives its content a variable with its own name: `form` or `paginate`.
    WithObject { name: &'static str, body: Vec<Step> },
}

#[derive(Clone, Debug)]
pub struct Comparison {
    pub left: Operand,
    /// `==`, `!=`, `<`, `<=`, `>`, `>=` or `contains`
    pub operator: &'static str,
    pub right: Operand,
    /// Whether it only asks if there's a value, as `a == blank` does.
    pub is_question: bool,
    /// Whether it's inside `{% snippet %}`, where names mean something else.
    pub is_in_snippet: bool,
}

/// One side of a comparison, or what a loop goes over.
#[derive(Clone, Debug)]
pub struct Operand {
    pub expression: Expression,
    /// A text without its quotes, a number or a word such as `true`. Empty for the rest.
    pub written: String,
    pub span: Span,
}

#[derive(Debug)]
pub struct Loop {
    pub variable: String,
    /// Nothing when the parser couldn't read the loop. The names that it seems to set are
    /// among those of the unread code then.
    pub list: Option<Operand>,
    pub is_in_snippet: bool,
    /// `forloop` or `tablerowloop`
    pub loop_object: &'static str,
    /// Whether it leaves some out with `limit` or `offset`.
    pub skips_items: bool,
    pub body: Vec<Step>,
    /// What `{% else %}` has for an empty list.
    pub when_empty: Vec<Step>,
}

/// `text` is the whole file.
pub fn read_steps(document: &Document, text: &str) -> Vec<Step> {
    let mut reader = StepReader {
        text,
        in_inline_snippet: false,
        in_question: false,
        names_asked_about: BTreeSet::new(),
    };
    loop {
        let asked_before = reader.names_asked_about.len();
        // The last reading can have ended inside a `{% snippet %}` that's never closed.
        reader.in_inline_snippet = false;
        let steps = reader.steps_in(NodeRef::Document(document));
        // The question can come after the `assign`, so then the file is read once more.
        if reader.names_asked_about.len() == asked_before {
            return steps;
        }
    }
}

struct StepReader<'a> {
    text: &'a str,
    /// Shopify's parser doesn't know `{% snippet %}`, so what's in it isn't inside the
    /// tag but after it.
    in_inline_snippet: bool,
    /// Whether this part of the code only asks if there's a value.
    in_question: bool,
    /// `x` in `{% assign x = item.author %}{% if x %}`, which asks for the author that way.
    names_asked_about: BTreeSet<String>,
}

impl StepReader<'_> {
    /// The steps in everything that's directly inside the node.
    fn steps_in(&mut self, node: NodeRef) -> Vec<Step> {
        let mut parts = node.children_visit_order();
        // The library doesn't give them in the order of the text.
        parts.sort_by_key(|part| part.span().start);
        let mut steps = Vec::new();
        for part in parts {
            steps.extend(self.steps_of(part));
        }
        steps
    }

    fn steps_of(&mut self, node: NodeRef) -> Vec<Step> {
        if does_not_run(node) {
            return Vec::new();
        }
        let mut steps = match node {
            NodeRef::LiquidTag(tag) => return self.steps_of_tag(tag),
            NodeRef::LogicalExpression(both) => return self.steps_of_logic(both),
            NodeRef::Comparison(comparison) => return self.steps_of_comparison(comparison),
            NodeRef::LiquidVariable(variable) => return self.steps_of_variable(variable),
            NodeRef::AssignMarkup(assign) => {
                let is_question = self.names_asked_about.contains(assign.name.as_ref());
                self.maybe_asking(is_question, |this| this.steps_in(node))
            }
            _ => self.steps_in(node),
        };
        if let NodeRef::VariableLookup(lookup) = node
            && self.in_question
        {
            self.names_asked_about.insert(to_lookup(lookup).variable);
        }
        match node {
            NodeRef::VariableLookup(lookup) if !lookup.lookups.is_empty() => {
                let lookup = to_lookup(lookup);
                steps.push(if self.in_inline_snippet {
                    Step::ReadInSnippet(lookup)
                } else {
                    Step::Read {
                        lookup,
                        is_question: self.in_question,
                    }
                });
            }
            NodeRef::AssignMarkup(assign) => {
                let value = variable_to_expression(&assign.value);
                // An inline snippet keeps the names that it sets to itself.
                if !self.in_inline_snippet {
                    let name = assign.name.to_string();
                    steps.push(Step::Set { name, value });
                }
            }
            NodeRef::LiquidVariableOutput(output) => self.print(&mut steps, &output.markup),
            _ => {}
        }
        steps
    }

    /// In `a and b`, the first one decides whether Liquid looks at the second.
    fn steps_of_logic(&mut self, both: &LogicalExpression) -> Vec<Step> {
        let mut steps = self.steps_of_condition(&both.left);
        let second = self.steps_of_condition(&both.right);
        if !second.is_empty() {
            steps.push(Step::Branches {
                branches: vec![second],
                one_always_runs: false,
            });
        }
        steps
    }

    /// `{% if item.author %}` asks for the author. The parts of a longer condition decide for
    /// themselves.
    fn steps_of_condition(&mut self, condition: &Node) -> Vec<Step> {
        let is_question = matches!(condition, Node::VariableLookup(_));
        self.maybe_asking(is_question, |this| this.steps_of(condition.to_ref()))
    }

    fn steps_of_comparison(&mut self, comparison: &ComparisonNode) -> Vec<Step> {
        let (left, right) = (&comparison.left, &comparison.right);
        let mut steps = self.maybe_asking(is_question(left, right), |this| {
            this.steps_in(NodeRef::Comparison(comparison))
        });
        steps.push(self.compare(left, comparison.comparator, right));
        steps
    }

    /// `item.image | default: item.logo` asks for both, because either can be the one that's
    /// there.
    fn steps_of_variable(&mut self, variable: &LiquidVariable) -> Vec<Step> {
        let has_default = variable.filters.iter().any(|one| one.name == "default");
        let mut steps = self.maybe_asking(has_default, |this| {
            this.steps_of(variable.expression.to_ref())
        });
        for filter in &variable.filters {
            steps.extend(self.maybe_asking(filter.name == "default", |this| {
                this.steps_in(NodeRef::LiquidFilter(filter))
            }));
        }
        steps
    }

    /// Reads a part of the code, which can be such a question itself or be inside one.
    fn maybe_asking(
        &mut self,
        is_question: bool,
        read: impl FnOnce(&mut Self) -> Vec<Step>,
    ) -> Vec<Step> {
        let around_it = self.in_question;
        self.in_question = around_it || is_question;
        let steps = read(self);
        self.in_question = around_it;
        steps
    }

    fn steps_of_tag(&mut self, tag: &LiquidTag) -> Vec<Step> {
        match tag.name.as_ref() {
            "snippet" => self.in_inline_snippet = true,
            "endsnippet" => self.in_inline_snippet = false,
            "break" | "continue" => return vec![Step::LeaveLoop],
            "if" | "unless" | "case" => return self.branches(tag),
            "ifchanged" => {
                return vec![Step::Branches {
                    branches: vec![self.steps_in(NodeRef::LiquidTag(tag))],
                    one_always_runs: false,
                }];
            }
            "for" => return self.loop_over(tag, "forloop"),
            "tablerow" => return self.loop_over(tag, "tablerowloop"),
            "form" => return self.with_object(tag, "form"),
            "paginate" => return self.with_object(tag, "paginate"),
            _ => {}
        }
        let mut steps = self.steps_in(NodeRef::LiquidTag(tag));
        steps.extend(read_render_tag(tag, self.in_inline_snippet).map(Step::Render));
        if self.in_inline_snippet {
            return steps;
        }
        if tag.name == "echo" {
            self.print(&mut steps, &tag.markup);
        }
        if let Markup::Node(markup) = &tag.markup
            && let Node::VariableLookup(name) = markup.as_ref()
        {
            let name = to_lookup(name).variable;
            match tag.name.as_ref() {
                "capture" => {
                    return vec![Step::Capture {
                        name,
                        body: steps,
                        parts: captured_parts(tag, self.text),
                    }];
                }
                "increment" | "decrement" => steps.push(Step::Count(name)),
                _ => {}
            }
        }
        steps
    }

    fn print(&self, steps: &mut Vec<Step>, markup: &Markup) {
        if let Markup::Node(markup) = markup
            && let Node::LiquidVariable(variable) = markup.as_ref()
        {
            steps.push(Step::Print(variable_to_expression(variable)));
        }
    }

    fn compare(&self, left: &Node, operator: &'static str, right: &Node) -> Step {
        Step::Compare(Comparison {
            left: to_operand(left),
            operator,
            right: to_operand(right),
            is_question: is_question(left, right),
            is_in_snippet: self.in_inline_snippet,
        })
    }

    /// `{% case size %}{% when 's', 'm' %}` compares `size` with both.
    fn compare_with_case(&self, case: &Markup, when: &Markup) -> Vec<Step> {
        let (Markup::Node(value), Markup::Nodes(choices)) = (case, when) else {
            return Vec::new();
        };
        let choices = choices.iter();
        choices
            .map(|choice| self.compare(value, "==", choice))
            .collect()
    }

    fn branches(&mut self, tag: &LiquidTag) -> Vec<Step> {
        let mut steps = if tag.name == "case" {
            let is_question = branches_of(tag)
                .into_iter()
                .any(|when| has_answer(&when.markup));
            self.maybe_asking(is_question, |this| this.steps_of_markup(&tag.markup))
        } else {
            self.steps_of_condition_in(&tag.markup)
        };
        let mut branches = Vec::new();
        let mut one_always_runs = false;
        for branch in branches_of(tag) {
            if tag.name == "case" && branch.name.is_none() {
                // Liquid never runs what stands before the first `{% when %}`.
                continue;
            }
            let mut in_branch = Vec::new();
            if tag.name == "case" {
                // Liquid compares with every `{% when %}`, also after one that fits.
                let is_question = has_answer(&tag.markup);
                steps.extend(
                    self.maybe_asking(is_question, |this| this.steps_of_markup(&branch.markup)),
                );
                steps.extend(self.compare_with_case(&tag.markup, &branch.markup));
            } else {
                in_branch.extend(self.steps_of_condition_in(&branch.markup));
            }
            in_branch.extend(self.steps_of_nodes(&branch.children));
            branches.push(in_branch);
            one_always_runs |= branch.name.as_deref() == Some("else");
        }
        steps.push(Step::Branches {
            branches,
            one_always_runs,
        });
        steps
    }

    /// What stands after `if`, `unless` and `elsif`.
    fn steps_of_condition_in(&mut self, markup: &Markup) -> Vec<Step> {
        match markup {
            Markup::Node(condition) => self.steps_of_condition(condition),
            _ => self.steps_of_markup(markup),
        }
    }

    fn loop_over(&mut self, tag: &LiquidTag, loop_object: &'static str) -> Vec<Step> {
        let mut steps = self.steps_of_markup(&tag.markup);
        let mut body = Vec::new();
        let mut when_empty = Vec::new();
        for branch in branches_of(tag) {
            let in_branch = self.steps_of_nodes(&branch.children);
            if branch.name.is_none() {
                body.extend(in_branch);
            } else {
                when_empty.extend(in_branch);
            }
        }
        let (variable, list, skips_items) = match &tag.markup {
            Markup::Node(markup) if let Node::ForMarkup(markup) = markup.as_ref() => {
                let mut arguments = markup.args.iter();
                (
                    markup.variable_name.to_string(),
                    Some(to_operand(&markup.collection)),
                    arguments.any(|argument| matches!(argument.name.as_ref(), "limit" | "offset")),
                )
            }
            _ => (String::new(), None, false),
        };
        steps.push(Step::Loop(Loop {
            variable,
            list,
            is_in_snippet: self.in_inline_snippet,
            loop_object,
            skips_items,
            body,
            when_empty,
        }));
        steps
    }

    fn with_object(&mut self, tag: &LiquidTag, name: &'static str) -> Vec<Step> {
        let mut steps = self.steps_of_markup(&tag.markup);
        let body = self.steps_of_nodes(tag.children.as_deref().unwrap_or(&[]));
        steps.push(Step::WithObject { name, body });
        steps
    }

    fn steps_of_markup(&mut self, markup: &Markup) -> Vec<Step> {
        match markup {
            Markup::Node(node) => self.steps_of(node.to_ref()),
            Markup::Nodes(nodes) => self.steps_of_nodes(nodes),
            Markup::Str(_) | Markup::None => Vec::new(),
        }
    }

    fn steps_of_nodes(&mut self, nodes: &[Node]) -> Vec<Step> {
        let mut steps = Vec::new();
        for node in nodes {
            steps.extend(self.steps_of(node.to_ref()));
        }
        steps
    }
}

fn is_question(left: &Node, right: &Node) -> bool {
    is_answer(left) || is_answer(right)
}

/// Whether comparing with it only tells if there's a value: `blank`, `empty`, `nil` or `''`.
fn is_answer(node: &Node) -> bool {
    match node {
        Node::LiquidLiteral(literal) => !matches!(literal.keyword, "true" | "false"),
        Node::String(text) => text.value.is_empty(),
        _ => false,
    }
}

fn has_answer(markup: &Markup) -> bool {
    match markup {
        Markup::Node(node) => is_answer(node),
        Markup::Nodes(nodes) => nodes.iter().any(is_answer),
        Markup::Str(_) | Markup::None => false,
    }
}

fn to_operand(node: &Node) -> Operand {
    let written = match node {
        Node::String(text) => text.value.to_string(),
        Node::Number(number) => number.value.to_string(),
        Node::LiquidLiteral(literal) => literal.keyword.to_string(),
        _ => String::new(),
    };
    Operand {
        expression: to_expression(node),
        written,
        span: node.span(),
    }
}

fn branches_of<'a>(tag: &'a LiquidTag<'a>) -> Vec<&'a LiquidBranch<'a>> {
    let mut branches = Vec::new();
    for child in tag.children.as_deref().unwrap_or(&[]) {
        if let Node::LiquidBranch(branch) = child {
            branches.push(branch);
        }
    }
    branches
}

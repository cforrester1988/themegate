//! Reads what a file's Liquid does as a list of steps, in the order in which it runs.
//! Type tracking follows these instead of the syntax tree.

use theme_check::ast::Document;
use theme_check::ast::LiquidBranch;
use theme_check::ast::LiquidTag;
use theme_check::ast::Markup;
use theme_check::ast::Node;
use theme_check::ast::NodeRef;

use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::to_expression;
use crate::core::shopify::expressions::variable_to_expression;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::liquid_file::does_not_run;
use crate::core::shopify::liquid_file::to_lookup;

#[derive(Debug)]
pub enum Step {
    /// Something is read from a variable, as in `product.title`.
    Read(Lookup),
    /// The same inside `{% snippet %}`, where names mean something else.
    ReadInSnippet(Lookup),
    /// `{% assign %}` and `{% capture %}`
    Set { name: String, value: Expression },
    /// `{% increment %}` and `{% decrement %}`
    Count(String),
    /// `{% for %}` and `{% tablerow %}`
    Loop(Loop),
    /// `{% break %}` and `{% continue %}`
    LeaveLoop,
    /// Only one of the lists runs, as in `{% if %}` and `{% case %}`.
    Branches {
        branches: Vec<Vec<Step>>,
        /// Whether one of them always runs, because there's an `{% else %}`.
        one_always_runs: bool,
    },
    /// A tag that gives its content a variable with its own name: `form` or `paginate`.
    WithObject { name: &'static str, body: Vec<Step> },
}

#[derive(Debug)]
pub struct Loop {
    pub variable: String,
    pub list: Expression,
    /// `forloop` or `tablerowloop`
    pub loop_object: &'static str,
    pub body: Vec<Step>,
    /// What `{% else %}` has for an empty list.
    pub when_empty: Vec<Step>,
}

pub fn read_steps(document: &Document) -> Vec<Step> {
    let mut reader = StepReader {
        in_inline_snippet: false,
    };
    reader.steps_in(NodeRef::Document(document))
}

struct StepReader {
    /// Shopify's parser doesn't know `{% snippet %}`, so what's in it isn't inside the
    /// tag but after it.
    in_inline_snippet: bool,
}

impl StepReader {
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
            _ => self.steps_in(node),
        };
        match node {
            NodeRef::VariableLookup(lookup) if !lookup.lookups.is_empty() => {
                let lookup = to_lookup(lookup);
                steps.push(if self.in_inline_snippet {
                    Step::ReadInSnippet(lookup)
                } else {
                    Step::Read(lookup)
                });
            }
            NodeRef::AssignMarkup(assign) => {
                let value = variable_to_expression(&assign.value);
                self.set(&mut steps, &assign.name, value);
            }
            _ => {}
        }
        steps
    }

    fn steps_of_tag(&mut self, tag: &LiquidTag) -> Vec<Step> {
        match tag.name.as_ref() {
            "snippet" => self.in_inline_snippet = true,
            "endsnippet" => self.in_inline_snippet = false,
            "break" | "continue" => return vec![Step::LeaveLoop],
            "if" | "unless" | "case" | "ifchanged" => return self.branches(tag),
            "for" => return self.loop_over(tag, "forloop"),
            "tablerow" => return self.loop_over(tag, "tablerowloop"),
            "form" => return self.with_object(tag, "form"),
            "paginate" => return self.with_object(tag, "paginate"),
            _ => {}
        }
        let mut steps = self.steps_in(NodeRef::LiquidTag(tag));
        if let Markup::Node(markup) = &tag.markup
            && let Node::VariableLookup(name) = markup.as_ref()
        {
            let name = to_lookup(name).variable;
            match tag.name.as_ref() {
                "capture" => self.set(&mut steps, &name, Expression::Text),
                "increment" | "decrement" if !self.in_inline_snippet => {
                    steps.push(Step::Count(name));
                }
                _ => {}
            }
        }
        steps
    }

    fn set(&self, steps: &mut Vec<Step>, name: &str, value: Expression) {
        // An inline snippet keeps the names that it sets to itself.
        if !self.in_inline_snippet {
            steps.push(Step::Set {
                name: name.to_string(),
                value,
            });
        }
    }

    fn branches(&mut self, tag: &LiquidTag) -> Vec<Step> {
        let mut steps = self.steps_of_markup(&tag.markup);
        let mut branches = Vec::new();
        let mut one_always_runs = false;
        for branch in branches_of(tag) {
            let mut in_branch = self.steps_of_markup(&branch.markup);
            in_branch.extend(self.steps_of_nodes(&branch.children));
            match branch.name.as_deref() {
                // What stands before the first `{% when %}` belongs to no branch.
                None if tag.name == "case" => steps.extend(in_branch),
                Some("else") => {
                    one_always_runs = true;
                    branches.push(in_branch);
                }
                _ => branches.push(in_branch),
            }
        }
        if branches.is_empty() {
            // `{% ifchanged %}` has its content directly in it.
            branches.push(self.steps_of_nodes(tag.children.as_deref().unwrap_or(&[])));
        }
        steps.push(Step::Branches {
            branches,
            one_always_runs,
        });
        steps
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
        let (variable, list) = match &tag.markup {
            Markup::Node(markup) if let Node::ForMarkup(markup) = markup.as_ref() => (
                markup.variable_name.to_string(),
                to_expression(&markup.collection),
            ),
            // The parser couldn't read this loop. The names that it seems to set are
            // among those of the unread code.
            _ => (String::new(), Expression::Nothing),
        };
        steps.push(Step::Loop(Loop {
            variable,
            list,
            loop_object,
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

fn branches_of<'a>(tag: &'a LiquidTag<'a>) -> Vec<&'a LiquidBranch<'a>> {
    let mut branches = Vec::new();
    for child in tag.children.as_deref().unwrap_or(&[]) {
        if let Node::LiquidBranch(branch) = child {
            branches.push(branch);
        }
    }
    branches
}

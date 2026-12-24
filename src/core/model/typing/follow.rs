//! Follows a file's code from top to bottom, and notes what each property is read from.
//!
//! In place of `buildSymbolsTable` and `inferLookupType` in Shopify's TypeSystem.ts at
//! 2c67a54. Unlike those, it keeps every type that a branch or a loop may have given.

use std::slice;

use crate::core::model::steps_inside::can_leave_loop;
use crate::core::model::typing::basis::Basis;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::expression::type_of;
use crate::core::model::typing::first_type::first_value;
use crate::core::model::typing::known_names::KnownNames;
use crate::core::model::typing::known_names::Value;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::known_texts::joined_texts;
use crate::core::model::typing::known_texts::texts_of;
use crate::core::model::typing::known_texts::texts_of_lookup;
use crate::core::model::typing::passed::SnippetCall;
use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::model::typing::property_reads::read_keys;
use crate::core::model::typing::snippet_call::snippet_call;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Origin;
use crate::core::objects::types::Type;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::variables_in;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::steps::Comparison;
use crate::core::shopify::steps::Loop;
use crate::core::shopify::steps::Operand;
use crate::core::shopify::steps::Step;

/// Each loop in a loop can double the rounds. The most that a file in Horizon or Dawn needs
/// is 25.
const MAX_ROUNDS: usize = 1_000;
/// How often a loop is followed before the texts that still change are taken for unknown.
const ROUNDS_FOR_TEXTS: usize = 2;

/// A comparison, with the type of each side.
#[derive(Clone, Debug)]
pub struct TypedComparison {
    pub left: TypedOperand,
    pub operator: &'static str,
    pub right: TypedOperand,
}

#[derive(Clone, Debug)]
pub struct TypedOperand {
    pub operand: Operand,
    pub its_type: Type,
    pub basis: Basis,
}

/// What a file does with values, in the order in which the code runs.
#[derive(Default)]
pub struct Uses {
    pub reads: Vec<PropertyRead>,
    pub comparisons: Vec<TypedComparison>,
    /// What each loop goes over.
    pub loops: Vec<TypedOperand>,
    /// The snippets that it renders by a name that's written out.
    pub calls: Vec<SnippetCall>,
}

pub fn find_uses(context: &Context) -> Uses {
    let mut follower = Follower {
        context,
        uses: Uses::default(),
        names_at_exits: Vec::new(),
        captures: Vec::new(),
        rounds: 0,
        gave_up: false,
        may_not_run: false,
    };
    follower.follow(&context.file.steps, KnownNames::new());
    if follower.has_too_many_rounds() {
        // Some loops weren't repeated enough. Once more, with every name unknown.
        follower.gave_up = true;
        follower.may_not_run = false;
        follower.uses = Uses::default();
        follower.follow(&context.file.steps, KnownNames::new());
    }
    follower.uses
}

struct Follower<'a> {
    context: &'a Context<'a>,
    uses: Uses,
    /// For each loop around the current step, the names at every `break` and `continue`
    /// so far. The last one is the innermost.
    names_at_exits: Vec<Vec<KnownNames>>,
    /// For each `{% capture %}` around the current step, whether it printed something from a
    /// metafield so far. The last one is the innermost.
    captures: Vec<bool>,
    /// How often any loop in the file was followed.
    rounds: usize,
    /// Whether that was too often, so every name is unknown.
    gave_up: bool,
    /// Whether a condition, a loop or the end of one can keep the code from running here.
    may_not_run: bool,
}

impl Follower<'_> {
    /// Returns what the names are after these steps.
    fn follow(&mut self, steps: &[Step], mut names: KnownNames) -> KnownNames {
        for step in steps {
            match step {
                Step::Read {
                    lookup,
                    is_question,
                } => {
                    let (mut reads, _) = self.look_up(lookup, &names);
                    for read in &mut reads {
                        read.basis.is_sure &= !is_question;
                    }
                    self.uses.reads.extend(reads);
                }
                Step::ReadInSnippet(lookup) => {
                    let unknown = Type::Unknown(Reason::InlineSnippet);
                    let (reads, _) =
                        read_keys(&lookup.keys, unknown, self.context, |_| Texts::unknown());
                    self.uses.reads.extend(reads);
                }
                Step::Compare(comparison) => self.compare(comparison, &names),
                Step::Set { name, value } => {
                    names.assign(name, self.value_here(value, &names));
                }
                Step::Capture { name, body, parts } => {
                    self.captures.push(false);
                    names = self.follow(body, names);
                    let has_metafield = self.captures.pop() == Some(true);
                    let text = if has_metafield {
                        Type::Text.with_origin(&Origin::Changed)
                    } else {
                        Type::Text
                    };
                    let variables = parts.iter().flatten().flat_map(Expression::variables);
                    let value = Value {
                        its_type: text,
                        texts: match parts {
                            Some(parts) => joined_texts(parts, &self.texts_in(&names)),
                            None => Texts::unknown(),
                        },
                        basis: self.basis_here(&variables.collect::<Vec<String>>(), &names),
                    };
                    names.assign(name, value);
                }
                Step::Print(value) => {
                    // Most of what a file prints is outside a capture, and needs no type.
                    if self.captures.last() == Some(&false)
                        && self.type_of(value, &names).is_from_metafield()
                        && let Some(has_metafield) = self.captures.last_mut()
                    {
                        *has_metafield = true;
                    }
                }
                Step::Count(name) => {
                    let is_parameter = self.context.meanings.is_given(name);
                    names.count(name, first_value(name, self.context), is_parameter);
                }
                Step::Render(tag) => {
                    let value_of = |expression: &Expression| self.value_here(expression, &names);
                    let call = snippet_call(tag, self.context, !self.may_not_run, &value_of);
                    self.uses.calls.extend(call);
                    self.may_not_run |= can_leave_loop(slice::from_ref(step));
                }
                Step::LeaveLoop => {
                    self.may_not_run = true;
                    if let Some(at_exits) = self.names_at_exits.last_mut() {
                        at_exits.push(names.clone());
                    }
                }
                Step::Loop(a_loop) => {
                    let item = self.item_of(a_loop, &names);
                    let after =
                        self.if_it_runs(step, |this| this.follow_loop(a_loop, &item, &names));
                    names = after.after_branch(&names, step);
                }
                Step::Branches {
                    branches,
                    one_always_runs,
                } => {
                    let after = self.if_it_runs(step, |this| {
                        this.follow_branches(branches, *one_always_runs, &names)
                    });
                    names = after.after_branch(&names, step);
                }
                Step::WithObject { name, body } => {
                    let count = names.count_temporary();
                    names.add_temporary(name, Value::of_type(Type::object(name)));
                    names = self.follow(body, names);
                    names.end_temporary(count);
                }
            }
        }
        names
    }

    /// Follows a step with code that may not run. That can end a loop around it, and then the
    /// code after it may not run either.
    fn if_it_runs(
        &mut self,
        step: &Step,
        follow: impl FnOnce(&mut Self) -> KnownNames,
    ) -> KnownNames {
        let may_not_run = self.may_not_run;
        self.may_not_run = true;
        let after = follow(self);
        self.may_not_run = may_not_run || can_leave_loop(slice::from_ref(step));
        after
    }

    fn follow_branches(
        &mut self,
        branches: &[Vec<Step>],
        one_always_runs: bool,
        before: &KnownNames,
    ) -> KnownNames {
        let before = before.in_branch();
        let mut after = (!one_always_runs).then(|| before.clone());
        for branch in branches {
            let after_branch = self.follow(branch, before.clone());
            after = Some(match after {
                Some(others) => self.either(&others, &after_branch),
                None => after_branch,
            });
        }
        after.unwrap_or(before)
    }

    /// What the loop's variable is, one at a time.
    fn item_of(&mut self, a_loop: &Loop, names: &KnownNames) -> Value {
        let Some(list) = &a_loop.list else {
            return Value::of_type(Type::Nothing);
        };
        let typed = self.type_operand(list, a_loop.is_in_snippet, names);
        let texts = texts_of(&list.expression, &self.texts_in(names));
        let takes_each = !a_loop.skips_items && !can_leave_loop(&a_loop.body);
        let item = Value {
            its_type: typed.its_type.item(),
            texts: texts.item(takes_each),
            basis: typed.basis.clone(),
        };
        self.uses.loops.push(typed);
        item
    }

    /// What a loop sets at its end can be read at its start the next time round. So
    /// this repeats the loop until its start has every type that the end can give.
    fn follow_loop(&mut self, a_loop: &Loop, item: &Value, before: &KnownNames) -> KnownNames {
        let before = before.in_branch();
        let before_body = self.count_uses();
        let mut at_start = before.clone();
        for round in 1.. {
            let mut next_start = self.follow_round(a_loop, item, &at_start);
            if round > ROUNDS_FOR_TEXTS {
                next_start.forget_texts_changed_since(&at_start);
            }
            if next_start == at_start || self.has_too_many_rounds() {
                break;
            }
            at_start = next_start;
            // The next round finds these again, with every type.
            self.forget_uses_after(before_body);
        }
        let when_empty = self.follow(&a_loop.when_empty, before);
        self.either(&at_start, &when_empty)
    }

    /// Follows a loop once. Returns what the names can be after it, whichever way the
    /// round ends, or when there's no round.
    fn follow_round(&mut self, a_loop: &Loop, item: &Value, at_start: &KnownNames) -> KnownNames {
        self.rounds += 1;
        let mut names = at_start.clone();
        let count = names.count_temporary();
        let loop_object = Type::object(a_loop.loop_object);
        names.add_temporary(a_loop.loop_object, Value::of_type(loop_object));
        names.add_temporary(&a_loop.variable, item.clone());

        self.names_at_exits.push(Vec::new());
        let at_end = self.follow(&a_loop.body, names);
        let at_exits = self.names_at_exits.pop().unwrap_or_default();

        let mut after = at_start.clone();
        for mut names in at_exits.into_iter().chain([at_end]) {
            names.end_temporary(count);
            after = self.either(&after, &names);
        }
        // Which of the texts a round starts with depends on how many there were before it.
        after.in_branch()
    }

    fn count_uses(&self) -> [usize; 4] {
        let uses = &self.uses;
        [
            uses.reads.len(),
            uses.comparisons.len(),
            uses.loops.len(),
            uses.calls.len(),
        ]
    }

    fn forget_uses_after(&mut self, [reads, comparisons, loops, calls]: [usize; 4]) {
        self.uses.calls.truncate(calls);
        self.uses.reads.truncate(reads);
        self.uses.comparisons.truncate(comparisons);
        self.uses.loops.truncate(loops);
    }

    fn compare(&mut self, comparison: &Comparison, names: &KnownNames) {
        let is_in_snippet = comparison.is_in_snippet;
        let mut typed = TypedComparison {
            left: self.type_operand(&comparison.left, is_in_snippet, names),
            operator: comparison.operator,
            right: self.type_operand(&comparison.right, is_in_snippet, names),
        };
        for side in [&mut typed.left, &mut typed.right] {
            side.basis.is_sure &= !comparison.is_question;
        }
        self.uses.comparisons.push(typed);
    }

    fn type_operand(
        &self,
        operand: &Operand,
        is_in_snippet: bool,
        names: &KnownNames,
    ) -> TypedOperand {
        if is_in_snippet {
            return TypedOperand {
                operand: operand.clone(),
                its_type: Type::Unknown(Reason::InlineSnippet),
                basis: Basis::none(),
            };
        }
        TypedOperand {
            operand: operand.clone(),
            its_type: self.type_of(&operand.expression, names),
            basis: self.basis_here(&operand.expression.variables(), names),
        }
    }

    fn value_here(&self, expression: &Expression, names: &KnownNames) -> Value {
        Value {
            its_type: self.type_of(expression, names),
            texts: texts_of(expression, &self.texts_in(names)),
            basis: self.basis_here(&expression.variables(), names),
        }
    }

    /// For something that's made from these variables, here in the code.
    fn basis_here(&self, variables: &[String], names: &KnownNames) -> Basis {
        // Only such a snippet has parameters that are followed.
        if !self.context.is_rendered {
            return Basis::none();
        }
        let mut basis = Basis::none();
        for variable in variables {
            basis = basis.and(&self.value_of_name(variable, names).basis);
        }
        // One file can pass the product and another one the key of `product[key]`.
        let may_not_meet =
            basis.parameters.len() > 1 && !self.context.always_gets(&basis.parameters);
        basis.is_sure &= !self.may_not_run && !may_not_meet;
        basis
    }

    fn has_too_many_rounds(&self) -> bool {
        self.rounds > MAX_ROUNDS
    }

    fn either(&self, one: &KnownNames, other: &KnownNames) -> KnownNames {
        one.or(other, |name| first_value(name, self.context))
    }

    fn type_of(&self, expression: &Expression, names: &KnownNames) -> Type {
        let type_of_lookup = |lookup: &Lookup| self.look_up(lookup, names).1;
        type_of(expression, &type_of_lookup, self.context.objects)
    }

    /// Gives what is known of the texts of a name.
    fn texts_in(&self, names: &KnownNames) -> impl Fn(&str) -> Texts {
        |name| self.value_of_name(name, names).texts
    }

    /// Each property that the lookup reads, and the type of the last one.
    fn look_up(&self, lookup: &Lookup, names: &KnownNames) -> (Vec<PropertyRead>, Type) {
        let variable = self.value_of_name(&lookup.variable, names).its_type;
        let (mut reads, last) = read_keys(&lookup.keys, variable, self.context, |key| {
            texts_of_lookup(key, &self.texts_in(names))
        });
        for (index, read) in reads.iter_mut().enumerate() {
            let variables = variables_in(&lookup.variable, &lookup.keys[..=index]);
            read.basis = self.basis_here(&variables, names);
        }
        (reads, last)
    }

    fn value_of_name(&self, name: &str, names: &KnownNames) -> Value {
        let known = names.get(name);
        match self.why_unknown(name) {
            // Something else can have set the name since the file gave it this value.
            Some(reason) if known.is_some_and(|known| known.its_type.is_from_metafield()) => {
                Value::of_type(Type::Unknown(reason).with_origin(&Origin::Unsure))
            }
            Some(reason) => Value::of_type(Type::Unknown(reason)),
            None => match known {
                Some(known) => known.clone(),
                None => first_value(name, self.context),
            },
        }
    }

    /// Why nothing is known about the name, whatever the file gives it.
    fn why_unknown(&self, name: &str) -> Option<Reason> {
        let file = self.context.file;
        if self.gave_up {
            return Some(Reason::TooManyRounds);
        }
        if file.syntax_error.is_some() {
            return Some(Reason::SyntaxError);
        }
        if name.is_empty() {
            // `[name].title`
            return Some(Reason::ComputedName);
        }
        if file.names_in_unread_code.iter().any(|other| other == name) {
            return Some(Reason::UnreadCode);
        }
        if self.context.meanings.is_shared(name) {
            return Some(Reason::FromOtherFile);
        }
        None
    }
}

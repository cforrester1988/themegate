//! Follows a file's code from top to bottom, and notes what each property is read from.
//!
//! In place of `buildSymbolsTable` and `inferLookupType` in Shopify's TypeSystem.ts at
//! 2c67a54. Unlike those, it keeps every type that a branch or a loop may have given.

use std::mem;

use crate::core::model::typing::context::Context;
use crate::core::model::typing::expression::type_of;
use crate::core::model::typing::first_type::first_type;
use crate::core::model::typing::known_names::KnownNames;
use crate::core::model::typing::property::property_of;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::FieldName;
use crate::core::objects::types::Origin;
use crate::core::objects::types::Type;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::liquid_file::Key;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::steps::Comparison;
use crate::core::shopify::steps::Loop;
use crate::core::shopify::steps::Operand;
use crate::core::shopify::steps::Step;

/// Each loop in a loop can double the rounds. The most that a file in Horizon or Dawn needs
/// is 25.
const MAX_ROUNDS: usize = 1_000;

/// One property that is read: `product.featured_image.width` has two.
#[derive(Clone, Debug)]
pub struct PropertyRead {
    pub key: Key,
    /// What it's read from.
    pub owner: Type,
    pub property: Property,
    /// The metafields it's read from without `.value`, when only their values have it.
    pub only_on_value_of: Vec<FieldName>,
    /// Whether nothing is read from it, as with `width` above.
    pub is_last: bool,
}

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
}

/// What a file does with values, in the order in which the code runs.
#[derive(Default)]
pub struct Uses {
    pub reads: Vec<PropertyRead>,
    pub comparisons: Vec<TypedComparison>,
    /// What each loop goes over.
    pub loops: Vec<TypedOperand>,
}

pub fn find_uses(context: &Context) -> Uses {
    let mut follower = Follower {
        context,
        uses: Uses::default(),
        names_at_exits: Vec::new(),
        captures: Vec::new(),
        rounds: 0,
        gave_up: false,
    };
    follower.follow(&context.file.steps, KnownNames::new());
    if follower.has_too_many_rounds() {
        // Some loops weren't repeated enough. Once more, with every name unknown.
        follower.gave_up = true;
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
}

impl Follower<'_> {
    /// Returns what the names are after these steps.
    fn follow(&mut self, steps: &[Step], mut names: KnownNames) -> KnownNames {
        for step in steps {
            match step {
                Step::Read(lookup) => {
                    let (reads, _) = self.look_up(lookup, &names);
                    self.uses.reads.extend(reads);
                }
                Step::ReadInSnippet(lookup) => {
                    let unknown = Type::Unknown(Reason::InlineSnippet);
                    let (reads, _) = read_keys(&lookup.keys, unknown, self.context);
                    self.uses.reads.extend(reads);
                }
                Step::Compare(comparison) => self.compare(comparison, &names),
                Step::Set { name, value } => {
                    let its_type = self.type_of(value, &names);
                    names.assign(name, its_type);
                }
                Step::Capture { name, body } => {
                    self.captures.push(false);
                    names = self.follow(body, names);
                    let has_metafield = self.captures.pop() == Some(true);
                    let text = if has_metafield {
                        Type::Text.with_origin(&Origin::Changed)
                    } else {
                        Type::Text
                    };
                    names.assign(name, text);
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
                Step::Count(name) => names.count(name, first_type(name, self.context)),
                Step::LeaveLoop => {
                    if let Some(at_exits) = self.names_at_exits.last_mut() {
                        at_exits.push(names.clone());
                    }
                }
                Step::Loop(a_loop) => names = self.follow_loop(a_loop, names),
                Step::Branches {
                    branches,
                    one_always_runs,
                } => names = self.follow_branches(branches, *one_always_runs, names),
                Step::WithObject { name, body } => {
                    let count = names.count_temporary();
                    names.add_temporary(name, Type::object(name));
                    names = self.follow(body, names);
                    names.end_temporary(count);
                }
            }
        }
        names
    }

    fn follow_branches(
        &mut self,
        branches: &[Vec<Step>],
        one_always_runs: bool,
        before: KnownNames,
    ) -> KnownNames {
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

    /// What a loop sets at its end can be read at its start the next time round. So
    /// this repeats the loop until its start has every type that the end can give.
    fn follow_loop(&mut self, a_loop: &Loop, before: KnownNames) -> KnownNames {
        let item = match &a_loop.list {
            Some(list) => {
                let typed = self.type_operand(list, a_loop.is_in_snippet, &before);
                let item = typed.its_type.item();
                self.uses.loops.push(typed);
                item
            }
            None => Type::Nothing,
        };
        let before_body = self.count_uses();
        let mut at_start = before.clone();
        loop {
            let next_start = self.follow_round(a_loop, &item, &at_start);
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
    fn follow_round(&mut self, a_loop: &Loop, item: &Type, at_start: &KnownNames) -> KnownNames {
        self.rounds += 1;
        let mut names = at_start.clone();
        let count = names.count_temporary();
        names.add_temporary(a_loop.loop_object, Type::object(a_loop.loop_object));
        names.add_temporary(&a_loop.variable, item.clone());

        self.names_at_exits.push(Vec::new());
        let at_end = self.follow(&a_loop.body, names);
        let at_exits = self.names_at_exits.pop().unwrap_or_default();

        let mut after = at_start.clone();
        for mut names in at_exits.into_iter().chain([at_end]) {
            names.end_temporary(count);
            after = self.either(&after, &names);
        }
        after
    }

    fn count_uses(&self) -> [usize; 3] {
        let uses = &self.uses;
        [uses.reads.len(), uses.comparisons.len(), uses.loops.len()]
    }

    fn forget_uses_after(&mut self, [reads, comparisons, loops]: [usize; 3]) {
        self.uses.reads.truncate(reads);
        self.uses.comparisons.truncate(comparisons);
        self.uses.loops.truncate(loops);
    }

    fn compare(&mut self, comparison: &Comparison, names: &KnownNames) {
        let is_in_snippet = comparison.is_in_snippet;
        let typed = TypedComparison {
            left: self.type_operand(&comparison.left, is_in_snippet, names),
            operator: comparison.operator,
            right: self.type_operand(&comparison.right, is_in_snippet, names),
        };
        self.uses.comparisons.push(typed);
    }

    fn type_operand(
        &self,
        operand: &Operand,
        is_in_snippet: bool,
        names: &KnownNames,
    ) -> TypedOperand {
        TypedOperand {
            operand: operand.clone(),
            its_type: if is_in_snippet {
                Type::Unknown(Reason::InlineSnippet)
            } else {
                self.type_of(&operand.expression, names)
            },
        }
    }

    fn has_too_many_rounds(&self) -> bool {
        self.rounds > MAX_ROUNDS
    }

    fn either(&self, one: &KnownNames, other: &KnownNames) -> KnownNames {
        one.or(other, |name| first_type(name, self.context))
    }

    fn type_of(&self, expression: &Expression, names: &KnownNames) -> Type {
        let type_of_lookup = |lookup: &Lookup| self.look_up(lookup, names).1;
        type_of(expression, &type_of_lookup, self.context.objects)
    }

    /// Each property that the lookup reads, and the type of the last one.
    fn look_up(&self, lookup: &Lookup, names: &KnownNames) -> (Vec<PropertyRead>, Type) {
        let variable = self.type_of_name(&lookup.variable, names);
        read_keys(&lookup.keys, variable, self.context)
    }

    fn type_of_name(&self, name: &str, names: &KnownNames) -> Type {
        let known = names.get(name);
        match self.why_unknown(name) {
            // Something else can have set the name since the file gave it this value.
            Some(reason) if known.is_some_and(Type::is_from_metafield) => {
                Type::Unknown(reason).with_origin(&Origin::Unsure)
            }
            Some(reason) => Type::Unknown(reason),
            None => match known {
                Some(known) => known.clone(),
                None => first_type(name, self.context),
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

fn read_keys(keys: &[Key], variable: Type, context: &Context) -> (Vec<PropertyRead>, Type) {
    let mut reads = Vec::new();
    let mut owner = variable;
    for (index, key) in keys.iter().enumerate() {
        let property = property_of(&owner, key.name.as_deref(), context);
        let its_type = match &property {
            Property::Exists(its_type) => its_type.clone(),
            Property::Missing => Type::Unknown(Reason::AfterMissingProperty),
            Property::Unknown(reason) => Type::Unknown(*reason),
        };
        reads.push(PropertyRead {
            key: key.clone(),
            only_on_value_of: match property {
                Property::Unknown(Reason::OnlyOnValue) => {
                    metafields_whose_value_has(&owner, key, context)
                }
                _ => Vec::new(),
            },
            owner: mem::replace(&mut owner, its_type).without_origin(),
            property,
            is_last: index + 1 == keys.len(),
        });
    }
    (reads, owner)
}

/// Empty when the owner itself isn't known, because a property before this one lacks `.value`.
fn metafields_whose_value_has(owner: &Type, key: &Key, context: &Context) -> Vec<FieldName> {
    let mut fields = Vec::new();
    for one in owner.without_origin().possible() {
        let property = property_of(one, key.name.as_deref(), context);
        if let Type::Metafield { name, .. } = one
            && property == Property::Unknown(Reason::OnlyOnValue)
        {
            fields.push(name.clone());
        }
    }
    fields
}

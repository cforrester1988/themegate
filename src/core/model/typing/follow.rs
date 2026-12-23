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
use crate::core::objects::types::Type;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::liquid_file::Key;
use crate::core::shopify::liquid_file::Lookup;
use crate::core::shopify::steps::Loop;
use crate::core::shopify::steps::Step;

/// One property that is read: `product.featured_image.width` has two.
#[derive(Clone, Debug)]
pub struct PropertyRead {
    pub key: Key,
    /// What it's read from.
    pub owner: Type,
    pub property: Property,
}

/// Every property that the file reads, in the order in which the code runs.
pub fn find_property_reads(context: &Context) -> Vec<PropertyRead> {
    let mut follower = Follower {
        context,
        reads: Vec::new(),
        left_loop_with: Vec::new(),
    };
    follower.follow(&context.file.steps, KnownNames::new());
    follower.reads
}

struct Follower<'a> {
    context: &'a Context<'a>,
    reads: Vec<PropertyRead>,
    /// The names at each `break` and `continue` in the innermost loop.
    left_loop_with: Vec<KnownNames>,
}

impl Follower<'_> {
    /// Returns what the names are after these steps.
    fn follow(&mut self, steps: &[Step], mut names: KnownNames) -> KnownNames {
        for step in steps {
            match step {
                Step::Read(lookup) => {
                    let (reads, _) = self.look_up(lookup, &names);
                    self.reads.extend(reads);
                }
                Step::ReadInSnippet(lookup) => {
                    let unknown = Type::Unknown(Reason::InlineSnippet);
                    let (reads, _) = read_keys(&lookup.keys, unknown, self.context);
                    self.reads.extend(reads);
                }
                Step::Set { name, value } => {
                    let its_type = self.type_of(value, &names);
                    names.assign(name, its_type);
                }
                Step::Count(name) => names.count(name),
                Step::LeaveLoop => self.left_loop_with.push(names.clone()),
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
        let count = before.count_temporary();
        let item = self.type_of(&a_loop.list, &before).item();
        let reads_before = self.reads.len();
        let mut at_start = before.clone();
        loop {
            let mut names = at_start.clone();
            names.add_temporary(a_loop.loop_object, Type::object(a_loop.loop_object));
            names.add_temporary(&a_loop.variable, item.clone());
            let of_outer_loop = mem::take(&mut self.left_loop_with);
            let at_end = self.follow(&a_loop.body, names);
            let mut ways_to_end = mem::replace(&mut self.left_loop_with, of_outer_loop);
            ways_to_end.push(at_end);

            let mut next_start = at_start.clone();
            for mut names in ways_to_end {
                names.end_temporary(count);
                next_start = self.either(&next_start, &names);
            }
            if next_start == at_start {
                break;
            }
            at_start = next_start;
            // The next round finds these again, with better types.
            self.reads.truncate(reads_before);
        }
        let when_empty = self.follow(&a_loop.when_empty, before);
        self.either(&at_start, &when_empty)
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
        let file = self.context.file;
        if file.syntax_error.is_some() {
            return Type::Unknown(Reason::SyntaxError);
        }
        if name.is_empty() {
            // `[name].title`
            return Type::Unknown(Reason::ComputedName);
        }
        if file.names_in_unread_code.iter().any(|other| other == name) {
            return Type::Unknown(Reason::UnreadCode);
        }
        if self.context.meanings.is_shared(name) {
            return Type::Unknown(Reason::FromOtherFile);
        }
        match names.get(name) {
            Some(known) => known.clone(),
            None => first_type(name, self.context),
        }
    }
}

fn read_keys(keys: &[Key], variable: Type, context: &Context) -> (Vec<PropertyRead>, Type) {
    let mut reads = Vec::new();
    let mut owner = variable;
    for key in keys {
        let property = property_of(&owner, key.name.as_deref(), context);
        let its_type = match &property {
            Property::Exists(its_type) => its_type.clone(),
            Property::Missing => Type::Unknown(Reason::AfterMissingProperty),
            Property::Unknown(reason) => Type::Unknown(*reason),
        };
        reads.push(PropertyRead {
            key: key.clone(),
            owner: mem::replace(&mut owner, its_type),
            property,
        });
    }
    (reads, owner)
}

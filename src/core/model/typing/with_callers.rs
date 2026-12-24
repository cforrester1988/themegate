//! What a file does with values, by itself and with what other files pass to it.
//!
//! A snippet is followed both ways. What it says by itself wins, so another file never takes
//! away or weakens what gate can tell from the snippet alone. Only the rest is from callers.

use crate::core::model::typing::basis::Basis;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::TypedComparison;
use crate::core::model::typing::follow::TypedOperand;
use crate::core::model::typing::follow::Uses;
use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::objects::list::Property;
use crate::core::report::Place;

/// Why something is known that the snippet doesn't say itself.
#[derive(Clone, Debug)]
pub struct FromCallers {
    /// The parameters it's made from, each with a place that passes it.
    pub arguments: Vec<(String, Place)>,
    /// Whether the code surely uses what those files pass, and doesn't only ask if it's there.
    pub is_sure: bool,
}

/// What following a file gave.
pub struct Followed {
    pub alone: Uses,
    /// Only for a snippet that gate knows a file of that renders it.
    pub with_callers: Option<Uses>,
}

/// Each use, with nothing beside it when the file itself says enough.
pub struct AllUses {
    pub reads: Vec<(PropertyRead, Option<FromCallers>)>,
    pub comparisons: Vec<(TypedComparison, Option<FromCallers>)>,
    pub loops: Vec<(TypedOperand, Option<FromCallers>)>,
}

/// Chooses between the two for each use.
pub fn combine_uses(followed: Followed, context: &Context) -> AllUses {
    let mut all = AllUses {
        reads: Vec::new(),
        comparisons: Vec::new(),
        loops: Vec::new(),
    };
    let alone = followed.alone;
    let Some(with_callers) = followed.with_callers else {
        all.reads
            .extend(alone.reads.into_iter().map(|read| (read, None)));
        let comparisons = alone.comparisons.into_iter();
        all.comparisons.extend(comparisons.map(|one| (one, None)));
        all.loops
            .extend(alone.loops.into_iter().map(|one| (one, None)));
        return all;
    };

    // Both times the same steps are followed, so the uses are in the same order.
    debug_assert_eq!(alone.reads.len(), with_callers.reads.len());
    debug_assert_eq!(alone.comparisons.len(), with_callers.comparisons.len());
    debug_assert_eq!(alone.loops.len(), with_callers.loops.len());
    for (alone, passed) in alone.reads.into_iter().zip(with_callers.reads) {
        all.reads.push(choose_read(alone, passed, context));
    }
    let comparisons = alone.comparisons.into_iter();
    for (alone, passed) in comparisons.zip(with_callers.comparisons) {
        let (left, left_callers) = choose_operand(alone.left, passed.left, context);
        let (right, right_callers) = choose_operand(alone.right, passed.right, context);
        let comparison = TypedComparison {
            left,
            operator: alone.operator,
            right,
        };
        let callers = both(left_callers, right_callers);
        all.comparisons.push((comparison, callers));
    }
    for (alone, passed) in alone.loops.into_iter().zip(with_callers.loops) {
        all.loops.push(choose_operand(alone, passed, context));
    }
    all
}

fn choose_read(
    alone: PropertyRead,
    passed: PropertyRead,
    context: &Context,
) -> (PropertyRead, Option<FromCallers>) {
    let is_open = matches!(alone.property, Property::Unknown(_));
    let is_same = alone.owner == passed.owner && alone.property == passed.property;
    // Reading from a name that nothing gives a value stays unchecked.
    if !is_open || is_same || passed.owner.has_no_value() {
        return (alone, None);
    }
    let callers = from_callers(&passed.basis, context);
    (passed, Some(callers))
}

fn choose_operand(
    alone: TypedOperand,
    passed: TypedOperand,
    context: &Context,
) -> (TypedOperand, Option<FromCallers>) {
    // `x | append: ''` is a text whatever `x` is, and only the callers know which metafield.
    let is_open = alone.its_type.leaves_something_open()
        || passed.its_type.is_from_metafield() && !alone.its_type.is_from_metafield();
    if !is_open || alone.its_type == passed.its_type || passed.its_type.has_no_value() {
        return (alone, None);
    }
    let callers = from_callers(&passed.basis, context);
    (passed, Some(callers))
}

fn from_callers(basis: &Basis, context: &Context) -> FromCallers {
    let mut arguments = Vec::new();
    for name in &basis.parameters {
        let passed = context.passed.get(name);
        if let Some(place) = passed.and_then(|passed| passed.argument.clone()) {
            arguments.push((name.clone(), place));
        }
    }
    FromCallers {
        arguments,
        is_sure: basis.is_sure,
    }
}

fn both(left: Option<FromCallers>, right: Option<FromCallers>) -> Option<FromCallers> {
    match (left, right) {
        (Some(left), Some(right)) => Some(FromCallers {
            arguments: [left.arguments, right.arguments].concat(),
            is_sure: left.is_sure && right.is_sure,
        }),
        (left, right) => left.or(right),
    }
}

//! Finds the arguments that keep code in a snippet from being checked, because nobody can tell
//! what they hold.

use crate::core::model::typing::context::Context;
use crate::core::model::typing::theme_types::PlacedUses;
use crate::core::model::typing::with_callers::FromCallers;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::report::Place;

/// Those that the uses in one snippet are made from.
pub fn unclear_arguments(uses: &PlacedUses, context: &Context) -> Vec<Place> {
    let mut found: Vec<&FromCallers> = Vec::new();
    for placed in &uses.reads {
        // An item such as `images[0]` isn't counted.
        if is_unclear(&placed.read.owner) && !placed.read.key.is_number {
            found.extend(&placed.from_callers);
        }
    }
    // Of these, only the ones with a metafield are counted.
    let is_counted = |one: &Type| is_unclear(one) && one.is_from_metafield();
    for placed in &uses.comparisons {
        let comparison = &placed.comparison;
        if is_counted(&comparison.left.its_type) || is_counted(&comparison.right.its_type) {
            found.extend(&placed.from_callers);
        }
    }
    for placed in &uses.loops {
        if is_counted(&placed.list.its_type) {
            found.extend(&placed.from_callers);
        }
    }

    let mut places = Vec::new();
    for from_callers in found {
        for (name, place) in &from_callers.arguments {
            let passed = context.passed.get(name);
            if passed.is_some_and(|passed| is_unclear(&passed.its_type)) {
                places.push(place.clone());
            }
        }
    }
    places
}

/// Whether a file that renders the snippet passes something unknown.
pub fn is_unclear(its_type: &Type) -> bool {
    its_type.without_origin() == Type::Unknown(Reason::UnclearArgument)
}

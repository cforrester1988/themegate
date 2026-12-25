//! Keeps which of a snippet's parameters a value is made from. What other files pass today says
//! nothing about code that waits for something else, as in `{% if type == 'article' %}`, so
//! a mistake that rests on it counts only where the code surely runs. Nor about code that asks
//! which it is, as in `{% if item.author %}`.

use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Basis {
    /// Those whose value is known from the files that render this one.
    pub parameters: BTreeSet<String>,
    /// Whether it's surely used like this with what those files pass. A condition, or a loop
    /// over an empty list, can keep it from that. Asking if there's a value isn't using it.
    pub is_sure: bool,
}

impl Basis {
    /// For what doesn't depend on another file.
    pub fn none() -> Basis {
        Basis {
            parameters: BTreeSet::new(),
            is_sure: true,
        }
    }

    pub fn and(&self, other: &Basis) -> Basis {
        Basis {
            parameters: self.parameters.union(&other.parameters).cloned().collect(),
            is_sure: self.is_sure && other.is_sure,
        }
    }
}

//! The names that a file has set so far, and the type of each.

use std::collections::BTreeMap;

use crate::core::objects::types::Type;

#[derive(Clone, Debug, PartialEq)]
pub struct KnownNames {
    /// Set by `assign` or `capture`, and kept to the end of the file.
    assigned: BTreeMap<String, Type>,
    /// Set by a loop, `form` or `paginate`, and gone after it. The last one is the
    /// innermost, and comes before an assigned one with the same name.
    temporary: Vec<(String, Type)>,
}

impl KnownNames {
    pub fn new() -> KnownNames {
        KnownNames {
            assigned: BTreeMap::new(),
            temporary: Vec::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Type> {
        let mut innermost_first = self.temporary.iter().rev();
        let temporary = innermost_first.find(|(other, _)| other == name);
        match temporary {
            Some((_, its_type)) => Some(its_type),
            None => self.assigned.get(name),
        }
    }

    /// Inside a loop over `product`, `assign product = 1` only counts after the loop.
    pub fn assign(&mut self, name: &str, its_type: Type) {
        self.assigned.insert(name.to_string(), its_type);
    }

    /// For `increment` and `decrement`. Liquid keeps counters apart, and an assigned
    /// name comes before a counter with the same name. `first_type` is what the name has
    /// without either: when that's unknown, another file may have assigned it.
    pub fn count(&mut self, name: &str, first_type: Type) {
        let assigned = match (self.assigned.get(name), first_type) {
            (Some(assigned), _) => assigned.clone(),
            (None, Type::Unknown(reason)) => Type::Unknown(reason),
            (None, _) => Type::Nothing,
        };
        self.assign(name, Type::one_of(vec![assigned, Type::Number]));
    }

    pub fn add_temporary(&mut self, name: &str, its_type: Type) {
        self.temporary.push((name.to_string(), its_type));
    }

    pub fn count_temporary(&self) -> usize {
        self.temporary.len()
    }

    /// Takes out the temporary names that were added after there were `count`.
    pub fn end_temporary(&mut self, count: usize) {
        self.temporary.truncate(count);
    }

    /// The names when the code ran in one of two ways. `first_type` gives the type of
    /// a name that only one of them has assigned.
    pub fn or(&self, other: &KnownNames, first_type: impl Fn(&str) -> Type) -> KnownNames {
        let mut assigned = BTreeMap::new();
        for name in self.assigned.keys().chain(other.assigned.keys()) {
            let mut possible = Vec::new();
            for way in [self, other] {
                let its_type = way.assigned.get(name).cloned();
                possible.push(its_type.unwrap_or_else(|| first_type(name)));
            }
            assigned.insert(name.clone(), Type::one_of(possible));
        }
        KnownNames {
            assigned,
            // They're the same in both, because each tag takes out its own.
            temporary: self.temporary.clone(),
        }
    }
}

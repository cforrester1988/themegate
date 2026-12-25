//! The names that a file has set so far, and what each of them can hold.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::slice;

use crate::core::model::steps_inside::can_leave_loop;
use crate::core::model::steps_inside::for_each_name_set;
use crate::core::model::typing::basis::Basis;
use crate::core::model::typing::known_texts::Texts;
use crate::core::objects::types::Type;
use crate::core::shopify::steps::Step;

/// What a name can hold.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub its_type: Type,
    pub texts: Texts,
    pub basis: Basis,
}

/// Every branch and every round of a loop starts with its own copy of this. Those from a page
/// builder can have hundreds of names, so the copies share what didn't change.
#[derive(Clone, Debug, PartialEq)]
pub struct KnownNames {
    /// Set by `assign` or `capture`, and kept to the end of the file.
    assigned: BTreeMap<Rc<str>, Rc<Value>>,
    /// Set by a loop, `form` or `paginate`, and gone after it. The last one is the
    /// innermost, and comes before an assigned one with the same name.
    temporary: Vec<(String, Rc<Value>)>,
}

impl Value {
    /// For a value whose texts aren't written out.
    pub fn of_type(its_type: Type) -> Value {
        Value {
            its_type,
            texts: Texts::unknown(),
            basis: Basis::none(),
        }
    }

    /// `texts` are nothing when the name holds no value.
    pub fn at_first(first_type: Type) -> Value {
        let texts = if first_type.has_no_value() {
            Texts::nothing()
        } else {
            Texts::unknown()
        };
        Value {
            its_type: first_type,
            texts,
            basis: Basis::none(),
        }
    }

    fn or(&self, other: &Value) -> Value {
        Value {
            its_type: Type::one_of(vec![self.its_type.clone(), other.its_type.clone()]),
            texts: self.texts.or(&other.texts),
            basis: self.basis.and(&other.basis),
        }
    }
}

impl KnownNames {
    pub fn new() -> KnownNames {
        KnownNames {
            assigned: BTreeMap::new(),
            temporary: Vec::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        let mut innermost_first = self.temporary.iter().rev();
        let temporary = innermost_first.find(|(other, _)| other == name);
        match temporary {
            Some((_, value)) => Some(value),
            None => self.assigned.get(name).map(Rc::as_ref),
        }
    }

    /// Inside a loop over `product`, `assign product = 1` only counts after the loop.
    pub fn assign(&mut self, name: &str, value: Value) {
        self.assigned.insert(name.into(), Rc::new(value));
    }

    /// For `increment` and `decrement`. Liquid keeps counters apart, and an assigned name or a
    /// parameter comes before a counter with the same name. `first_value` is what the name has
    /// without either: when that's unknown, another file may have assigned it.
    pub fn count(&mut self, name: &str, first_value: Value, is_parameter: bool) {
        let assigned = match (self.assigned.get(name), &first_value.its_type) {
            (Some(assigned), _) => Value::clone(assigned),
            (None, Type::Unknown(_)) => first_value,
            (None, _) if is_parameter => first_value,
            (None, _) => Value::of_type(Type::Nothing),
        };
        self.assign(name, assigned.or(&Value::of_type(Type::Number)));
    }

    pub fn add_temporary(&mut self, name: &str, value: Value) {
        self.temporary.push((name.to_string(), Rc::new(value)));
    }

    pub fn count_temporary(&self) -> usize {
        self.temporary.len()
    }

    /// Takes out the temporary names that were added after there were `count`.
    pub fn end_temporary(&mut self, count: usize) {
        self.temporary.truncate(count);
    }

    /// The names when the code ran in one of two ways. `first_value` gives what a name holds
    /// that only one of them has assigned.
    pub fn or(&self, other: &KnownNames, first_value: impl Fn(&str) -> Value) -> KnownNames {
        let mut assigned = other.assigned.clone();
        for (name, value) in &mut assigned {
            if !self.assigned.contains_key(name) {
                *value = Rc::new(first_value(name).or(value));
            }
        }
        for (name, value) in &self.assigned {
            let either = match other.assigned.get(name) {
                Some(same) if Rc::ptr_eq(value, same) => continue,
                Some(other) => value.or(other),
                None => value.or(&first_value(name)),
            };
            assigned.insert(name.clone(), Rc::new(either));
        }
        KnownNames {
            assigned,
            // They're the same in both, because each tag takes out its own.
            temporary: self.temporary.clone(),
        }
    }

    /// The names where a branch or a loop starts. What decides whether it runs can depend on
    /// one of the texts.
    pub fn in_branch(&self) -> KnownNames {
        let mut names = self.clone();
        for value in names.values_mut() {
            if value.texts.changes_in_branch() {
                Rc::make_mut(value).texts = value.texts.in_branch();
            }
        }
        names
    }

    /// The names after a step with branches or a loop. What it didn't set can be each of its
    /// texts again, as it was before.
    pub fn after_branch(mut self, before: &KnownNames, step: &Step) -> KnownNames {
        let step = slice::from_ref(step);
        let mut unchanged = before.assigned.clone();
        for_each_name_set(step, &mut |name| {
            unchanged.remove(name);
        });
        self.assigned.extend(unchanged);
        self.temporary.clone_from(&before.temporary);
        if can_leave_loop(step) {
            // Then the code after it doesn't always run.
            self = self.in_branch();
        }
        self
    }

    /// Forgets texts that the last round of a loop added to. In
    /// `assign all = all | append: size` every round would add more.
    pub fn forget_texts_changed_since(&mut self, earlier: &KnownNames) {
        for (name, value) in &mut self.assigned {
            let before = earlier.assigned.get(name);
            if before.is_none_or(|before| before.texts != value.texts) {
                Rc::make_mut(value).texts = Texts::unknown();
            }
        }
    }

    fn values_mut(&mut self) -> impl Iterator<Item = &mut Rc<Value>> {
        let temporary = self.temporary.iter_mut().map(|(_, value)| value);
        self.assigned.values_mut().chain(temporary)
    }
}

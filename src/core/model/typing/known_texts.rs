//! Keeps the texts that a name can hold when all of them are written out in the code, such
//! as `s_label` and `m_label` after `assign key = size | append: '_label'`.

use std::collections::BTreeSet;

use crate::core::objects::reason::Reason;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::expressions::Filter;
use crate::core::shopify::liquid_file::Lookup;

/// A longer list is more likely a store's content than code.
const MOST_TEXTS: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Texts {
    Known(KnownTexts),
    /// It can hold anything else, or too much.
    Unknown(Reason),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KnownTexts {
    /// `None` is for `nil`.
    possible: BTreeSet<Option<String>>,
    /// For a list, what the texts are split by. It's kept like that because each of them is
    /// one whole list, and a condition can only rule out a whole one.
    split_by: Option<String>,
    /// Whether no code before this place can have ruled some of them out, as
    /// `{% if size == 'm' %}` does with the others.
    none_ruled_out: bool,
}

impl Texts {
    pub fn unknown() -> Texts {
        Texts::Unknown(Reason::ComputedName)
    }

    /// For what a snippet gets, before the files that render it have been looked at.
    pub fn none_yet() -> Texts {
        Texts::known(BTreeSet::new(), None, true)
    }

    /// For a name that holds no value.
    pub fn nothing() -> Texts {
        Texts::known([None].into(), None, true)
    }

    pub fn one(text: &str) -> Texts {
        Texts::known([Some(text.to_string())].into(), None, true)
    }

    fn known(
        possible: BTreeSet<Option<String>>,
        split_by: Option<String>,
        none_ruled_out: bool,
    ) -> Texts {
        if possible.len() > MOST_TEXTS {
            return Texts::Unknown(Reason::TooManyTexts);
        }
        Texts::Known(KnownTexts {
            possible,
            split_by,
            none_ruled_out,
        })
    }

    /// What a loop over it gives, one at a time. `takes_each` is whether the loop gets to every
    /// item: nothing ends it early.
    pub fn item(&self, takes_each: bool) -> Texts {
        let list = match self {
            Texts::Known(list) => list,
            Texts::Unknown(reason) => return Texts::Unknown(*reason),
        };
        let Some(separator) = &list.split_by else {
            return Texts::unknown();
        };
        let mut items = BTreeSet::new();
        for text in list.possible.iter().flatten() {
            items.extend(split_text(text, separator).into_iter().map(Some));
        }
        Texts::known(items, None, takes_each && list.each_occurs())
    }

    /// The texts when the code ran in one of two ways.
    pub fn or(&self, other: &Texts) -> Texts {
        let (one, other) = match (self, other) {
            (Texts::Known(one), Texts::Known(other)) if one.split_by == other.split_by => {
                (one, other)
            }
            (Texts::Unknown(reason), _) | (_, Texts::Unknown(reason)) => {
                return Texts::Unknown(*reason);
            }
            _ => return Texts::unknown(),
        };
        let each_occurs = one.each_occurs() && other.each_occurs();
        let possible = one.possible.union(&other.possible).cloned().collect();
        Texts::known(possible, one.split_by.clone(), each_occurs)
    }

    /// Whether `in_branch` makes a difference.
    pub fn changes_in_branch(&self) -> bool {
        matches!(self, Texts::Known(known) if known.none_ruled_out)
    }

    /// The same texts where something may rule some of them out.
    pub fn in_branch(&self) -> Texts {
        match self {
            Texts::Known(known) => Texts::Known(KnownTexts {
                none_ruled_out: false,
                ..known.clone()
            }),
            Texts::Unknown(_) => self.clone(),
        }
    }

    fn followed_by(&self, end: &Texts) -> Texts {
        self.combined_with(end, |start, end| format!("{start}{end}"))
    }

    /// `'type_[size]' | replace: '[size]', size`
    fn with_replaced(&self, searched: &Texts, replacement: &Texts, only_first: bool) -> Texts {
        let searched = searched.only_text().unwrap_or_default();
        // In Ruby, which runs Liquid, `\1` in a replacement stands for something else.
        let is_plain = |texts: &KnownTexts| texts.texts().iter().all(|text| !text.contains('\\'));
        match replacement {
            Texts::Known(texts) if is_plain(texts) && !searched.is_empty() => {}
            _ => return Texts::unknown(),
        }
        self.combined_with(replacement, |text, new| {
            if only_first {
                text.replacen(searched, new, 1)
            } else {
                text.replace(searched, new)
            }
        })
    }

    /// Each text of one combined with each of the other. `nil` prints nothing.
    fn combined_with(&self, other: &Texts, combine: impl Fn(&str, &str) -> String) -> Texts {
        let (one, other) = match (self, other) {
            (Texts::Known(one), Texts::Known(other)) if !one.is_list() && !other.is_list() => {
                (one, other)
            }
            (Texts::Unknown(reason), _) | (_, Texts::Unknown(reason)) => {
                return Texts::Unknown(*reason);
            }
            _ => return Texts::unknown(),
        };
        let mut possible = BTreeSet::new();
        for first in &one.possible {
            for second in &other.possible {
                let first = first.as_deref().unwrap_or_default();
                let second = second.as_deref().unwrap_or_default();
                possible.insert(Some(combine(first, second)));
            }
        }
        // With several of both, some pairs may never come together.
        let is_one_fixed = one.possible.len() == 1 || other.possible.len() == 1;
        let each_occurs = is_one_fixed && one.each_occurs() && other.each_occurs();
        Texts::known(possible, None, each_occurs)
    }

    /// `'s,m' | split: ','`
    fn split(&self, separator: &Texts) -> Texts {
        let Texts::Known(whole) = self else {
            return self.clone();
        };
        let separator = separator.only_text().unwrap_or_default();
        if whole.is_list() || separator.is_empty() {
            return Texts::unknown();
        }
        Texts::Known(KnownTexts {
            split_by: Some(separator.to_string()),
            ..whole.clone()
        })
    }

    fn only_text(&self) -> Option<&str> {
        match self {
            Texts::Known(known) if known.possible.len() == 1 && !known.is_list() => {
                known.possible.first()?.as_deref()
            }
            _ => None,
        }
    }
}

impl KnownTexts {
    pub fn texts(&self) -> Vec<&String> {
        self.possible.iter().flatten().collect()
    }

    pub fn is_list(&self) -> bool {
        self.split_by.is_some()
    }

    /// Whether each of them is really there when the code gets to this place. Only then is it a
    /// mistake when one doesn't work.
    pub fn each_occurs(&self) -> bool {
        // Nothing can rule out the only one.
        self.possible.len() == 1 || self.none_ruled_out
    }
}

/// As Ruby does it: without empty texts at the end, and a space stands for any space.
fn split_text(text: &str, separator: &str) -> Vec<String> {
    if separator == " " {
        return text.split_whitespace().map(str::to_string).collect();
    }
    let mut items: Vec<String> = text.split(separator).map(str::to_string).collect();
    while items.last().is_some_and(String::is_empty) {
        items.pop();
    }
    items
}

/// `texts_of_name` gives what is known about a variable.
pub fn texts_of(expression: &Expression, texts_of_name: &impl Fn(&str) -> Texts) -> Texts {
    match expression {
        Expression::Text(text) => Texts::one(text),
        Expression::Nothing => Texts::nothing(),
        Expression::Lookup(lookup) => texts_of_lookup(lookup, texts_of_name),
        Expression::Filtered { value, filters } => {
            let mut texts = texts_of(value, texts_of_name);
            for filter in filters {
                texts = apply(filter, &texts, texts_of_name);
            }
            texts
        }
        Expression::Number | Expression::Boolean | Expression::Range => Texts::unknown(),
    }
}

pub fn texts_of_lookup(lookup: &Lookup, texts_of_name: &impl Fn(&str) -> Texts) -> Texts {
    if lookup.keys.is_empty() {
        texts_of_name(&lookup.variable)
    } else {
        Texts::unknown()
    }
}

/// What a `{% capture %}` makes of the things that it prints.
pub fn joined_texts(parts: &[Expression], texts_of_name: &impl Fn(&str) -> Texts) -> Texts {
    let mut all = Texts::one("");
    for part in parts {
        all = all.followed_by(&texts_of(part, texts_of_name));
    }
    all
}

fn apply(filter: &Filter, texts: &Texts, texts_of_name: &impl Fn(&str) -> Texts) -> Texts {
    let Some(argument) = &filter.argument else {
        return Texts::unknown();
    };
    let argument = texts_of(argument, texts_of_name);
    match filter.name.as_str() {
        "append" => texts.followed_by(&argument),
        "prepend" => argument.followed_by(texts),
        "split" => texts.split(&argument),
        "replace" | "replace_first" => match filter.other_arguments.as_slice() {
            [replacement] => {
                let replacement = texts_of(replacement, texts_of_name);
                texts.with_replaced(&argument, &replacement, filter.name == "replace_first")
            }
            _ => Texts::unknown(),
        },
        _ => Texts::unknown(),
    }
}

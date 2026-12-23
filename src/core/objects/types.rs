//! What kind of value something in Liquid is: a text, a product, a list of images.

use crate::core::objects::reason::Reason;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Text,
    Number,
    Boolean,
    /// `nil`, or a name that got no value.
    Nothing,
    /// One of Shopify's objects, by its name in Shopify's list, such as `product`.
    Object(String),
    Settings(SettingsOf),
    List(Box<Type>),
    /// A list whose items can also be read by their handle, as in `collections['sale']`.
    ListByHandle(Box<Type>),
    /// It depends on what happens while the page is built.
    OneOf(Vec<Type>),
    Unknown(Reason),
}

/// Whose settings they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsOf {
    Theme,
    Section,
    Block,
}

impl Type {
    pub fn object(name: &str) -> Type {
        Type::Object(name.to_string())
    }

    pub fn list_of(item: Type) -> Type {
        Type::List(Box::new(item))
    }

    /// The type of something that can be any of these.
    ///
    /// If one of them is unknown, so is the result. Nothing is left out, because any
    /// value in Liquid can be missing: `product` is nothing on a page without a product.
    pub fn one_of(types: Vec<Type>) -> Type {
        let mut possible = Vec::new();
        let mut without_value = Type::Nothing;
        for one_type in types {
            match one_type {
                Type::Nothing => {}
                Type::Unknown(Reason::Undeclared) => without_value = one_type,
                Type::Unknown(_) => return one_type,
                Type::OneOf(more) => add_new(&mut possible, more),
                _ => add_new(&mut possible, vec![one_type]),
            }
        }
        match possible.len() {
            0 => without_value,
            1 => possible.remove(0),
            _ => Type::OneOf(possible),
        }
    }

    /// What a loop over this gives, one at a time.
    pub fn item(&self) -> Type {
        match self {
            Type::List(item) | Type::ListByHandle(item) => *item.clone(),
            // Liquid takes a text for a list with one item, and a number for an empty one.
            Type::Text => Type::Text,
            Type::Number | Type::Boolean | Type::Nothing => Type::Nothing,
            Type::OneOf(types) => Type::one_of(types.iter().map(Type::item).collect()),
            Type::Object(_) | Type::Settings(_) => Type::Unknown(Reason::NotAList),
            Type::Unknown(reason) => Type::Unknown(*reason),
        }
    }
}

fn add_new(types: &mut Vec<Type>, more: Vec<Type>) {
    for one_type in more {
        if !types.contains(&one_type) {
            types.push(one_type);
        }
    }
}

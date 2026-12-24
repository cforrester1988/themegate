//! What kind of value something in Liquid is: a text, a product, a list of images.

use std::slice;

use crate::core::objects::reason::Reason;
use crate::core::shopify::type_names::TypeName;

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
    /// `product.metafields`, with the kind of owner: `product`.
    Metafields(String),
    /// `product.metafields.custom`
    MetafieldNamespace {
        kind: String,
        namespace: String,
    },
    /// A defined metafield, with the type of its `value`.
    Metafield {
        name: FieldName,
        value: Box<Type>,
    },
    /// What the `value` of a metafield holds, or an item of it when that's a list.
    ValueOf(Box<StoredValue>),
    /// `metaobjects`, which has every entry by its type and handle.
    Metaobjects,
    /// `closest.metaobject`, which has one entry for each type.
    ClosestMetaobjects,
    /// `metaobjects.author`: all entries of a type, with what each of them is.
    EntriesOf(Box<Type>),
    /// One entry of the type with this name. The type may not be defined.
    Metaobject(String),
    /// An entry whose type isn't known, for this reason.
    UnclearMetaobject(Reason),
    List(Box<Type>),
    /// What a metafield with several references holds. It isn't a plain list: it has a
    /// `count` and no `size`.
    References(Box<Type>),
    /// A list whose items can also be read by their handle, as in `collections['sale']`.
    ListByHandle(Box<Type>),
    /// It depends on what happens while the page is built.
    OneOf(Vec<Type>),
    Unknown(Reason),
}

/// A metafield, or the field of a metaobject, by its place in the definitions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldName {
    Metafield {
        kind: String,
        namespace: String,
        key: String,
    },
    MetaobjectField {
        metaobject: String,
        field: String,
    },
}

/// A value together with the metafield that it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredValue {
    pub field: FieldName,
    pub holds: Type,
    /// Whether it went through a filter, so it may be something else by now.
    pub is_filtered: bool,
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

    /// What a value from this metafield is. It has no origin to keep when nothing is known
    /// about it, or when it can be the metafield itself.
    pub fn value_of(field: &FieldName, holds: Type, is_filtered: bool) -> Type {
        let has_nothing_to_keep = holds.possible().iter().any(|one| {
            matches!(
                one,
                Type::Unknown(_) | Type::Nothing | Type::Metafield { .. }
            )
        });
        if has_nothing_to_keep {
            return holds;
        }
        Type::ValueOf(Box::new(StoredValue {
            field: field.clone(),
            holds,
            is_filtered,
        }))
    }

    /// The types in a `OneOf`, or else this one alone.
    pub fn possible(&self) -> &[Type] {
        match self {
            Type::OneOf(types) => types,
            _ => slice::from_ref(self),
        }
    }

    /// The metafield that it is or comes from, or the first one of several.
    pub fn field(&self) -> Option<&FieldName> {
        self.possible().iter().find_map(|one| match one {
            Type::Metafield { name, .. } => Some(name),
            Type::ValueOf(stored) => Some(&stored.field),
            _ => None,
        })
    }

    /// The same type without the metafield that a value comes from.
    pub fn without_origin(&self) -> Type {
        match self {
            Type::ValueOf(stored) => stored.holds.clone(),
            Type::OneOf(types) => Type::one_of(types.iter().map(Type::without_origin).collect()),
            _ => self.clone(),
        }
    }

    /// The type with this name in Shopify's list.
    pub fn from_name(name: &str) -> Type {
        match name {
            "string" => Type::Text,
            "number" => Type::Number,
            "boolean" => Type::Boolean,
            "" | "untyped" => Type::Unknown(Reason::NoTypeInList),
            "metaobjects" => Type::Metaobjects,
            "metaobject" => Type::UnclearMetaobject(Reason::UnknownMetaobjectType),
            _ => Type::object(name),
        }
    }

    /// The type as it's written in a `{% doc %}`, such as `product[]`.
    pub fn from_written(written: &TypeName) -> Type {
        match written {
            TypeName::FixedTexts => Type::Text,
            TypeName::Single(name) => Type::from_name(name),
            TypeName::ListOf(name) => Type::list_of(Type::from_name(name)),
        }
    }

    /// The type of something that can be any of these. If one of them is unknown, so is
    /// the result.
    ///
    /// Types without a value are left out, because any value in Liquid can be missing:
    /// `product` is nothing on a page without a product.
    pub fn one_of(types: Vec<Type>) -> Type {
        // The answer when none has a value. It keeps the reason, such as a misspelled name.
        let first = types.first().cloned().unwrap_or(Type::Nothing);
        let mut with_value = Vec::new();
        for one_type in types {
            match one_type {
                Type::OneOf(more) => with_value.extend(more),
                _ if one_type.has_no_value() => {}
                _ => with_value.push(one_type),
            }
        }

        let mut different: Vec<Type> = Vec::new();
        for one_type in with_value {
            if matches!(one_type, Type::Unknown(_)) {
                return one_type;
            }
            if !different.contains(&one_type) {
                different.push(one_type);
            }
        }
        match different.len() {
            0 => first,
            1 => different.remove(0),
            _ => Type::OneOf(different),
        }
    }

    /// `nil`, or a name that nothing sets, which is `nil` in Liquid too.
    fn has_no_value(&self) -> bool {
        matches!(self, Type::Nothing | Type::Unknown(Reason::Undeclared))
    }

    /// What a loop over this gives, one at a time.
    pub fn item(&self) -> Type {
        match self {
            Type::List(item) | Type::ListByHandle(item) | Type::References(item) => *item.clone(),
            Type::ValueOf(stored) => {
                Type::value_of(&stored.field, stored.holds.item(), stored.is_filtered)
            }
            // Liquid takes a text for a list with one item, and a number for an empty one.
            Type::Text => Type::Text,
            Type::Number | Type::Boolean | Type::Nothing => Type::Nothing,
            Type::OneOf(types) => Type::one_of(types.iter().map(Type::item).collect()),
            Type::Metafields(_)
            | Type::MetafieldNamespace { .. }
            | Type::Metaobjects
            | Type::ClosestMetaobjects => Type::Unknown(Reason::StoreDefinition),
            // Shopify only documents a loop over `metaobjects.author.values`.
            Type::EntriesOf(_) => Type::UnclearMetaobject(Reason::Undocumented),
            Type::Object(_)
            | Type::Settings(_)
            | Type::Metafield { .. }
            | Type::Metaobject(_)
            | Type::UnclearMetaobject(_) => Type::Unknown(Reason::NotAList),
            Type::Unknown(reason) => Type::Unknown(*reason),
        }
    }
}

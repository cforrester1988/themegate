//! What kind of value something in Liquid is: a text, a product, a list of images.

use std::slice;

use crate::core::objects::reason::Reason;
use crate::core::shopify::type_names::TypeName;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    /// What the `value` of a metafield holds, an item of it when that's a list, or
    /// something made from those.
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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

/// A value together with where it comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StoredValue {
    pub origin: Origin,
    /// Unknown for JSON, for example.
    pub holds: Type,
}

/// What a value has to do with metafields.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// It's exactly what this metafield holds, or an item of that.
    Metafield(FieldName),
    /// It went through a filter, or into another text, so it may be something else by now.
    Changed,
    /// It's from a metafield, or else from something that isn't known.
    Unsure,
}

/// Whose settings they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

    /// The same type, for a value that comes from a metafield in this way.
    pub fn with_origin(&self, origin: &Origin) -> Type {
        match self.without_origin() {
            // No value, so nothing that comes from anywhere.
            Type::Nothing => Type::Nothing,
            holds => Type::ValueOf(Box::new(StoredValue {
                origin: origin.clone(),
                holds,
            })),
        }
    }

    /// Whether it's a metafield or comes from one, or can be.
    pub fn is_from_metafield(&self) -> bool {
        self.possible().iter().any(|one| match one {
            Type::Metafield { .. } | Type::ValueOf(_) => true,
            Type::Unknown(reason) => reason.is_about_definitions(),
            _ => false,
        })
    }

    /// The types in a `OneOf`, or else this one alone.
    pub fn possible(&self) -> &[Type] {
        match self {
            Type::OneOf(types) => types,
            _ => slice::from_ref(self),
        }
    }

    /// The same type without where a value comes from.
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
    /// the result, which still tells that it can come from a metafield.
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

        if let Some(unknown) = with_value.iter().find(|one| one.is_unknown()) {
            let can_be_from_metafield = with_value.iter().any(Type::is_from_metafield);
            return if can_be_from_metafield && !unknown.is_from_metafield() {
                unknown.with_origin(&Origin::Unsure)
            } else {
                unknown.clone()
            };
        }

        let mut different: Vec<Type> = Vec::new();
        for one_type in with_value {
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

    /// Whether something else can say more about it. What a list holds only matters where an item
    /// is read, so that doesn't count.
    pub fn leaves_something_open(&self) -> bool {
        match self {
            Type::Unknown(_) | Type::UnclearMetaobject(_) => true,
            Type::ValueOf(stored) => stored.holds.leaves_something_open(),
            _ => false,
        }
    }

    pub fn is_unknown(&self) -> bool {
        match self {
            Type::Unknown(_) => true,
            Type::ValueOf(stored) => stored.holds.is_unknown(),
            _ => false,
        }
    }

    /// `nil`, or a name that nothing sets, which is `nil` in Liquid too.
    pub fn has_no_value(&self) -> bool {
        matches!(self, Type::Nothing | Type::Unknown(Reason::Undeclared))
    }

    /// What a snippet can get from `include 'card' with this`. Liquid passes some lists item
    /// by item there, and nobody knows which of Shopify's.
    pub fn itself_or_item(&self) -> Type {
        let mut passed = Vec::new();
        for one in self.possible() {
            passed.push(one.clone());
            if one.is_list() {
                passed.push(one.item());
            }
        }
        Type::one_of(passed)
    }

    pub fn is_list(&self) -> bool {
        match self {
            Type::List(_) | Type::ListByHandle(_) | Type::References(_) => true,
            Type::ValueOf(stored) => stored.holds.is_list(),
            _ => false,
        }
    }

    /// What a snippet gets from `render 'card' for this`. Unlike a loop, that passes on what
    /// isn't a list.
    pub fn passed_item(&self) -> Type {
        let mut passed = Vec::new();
        for one in self.possible() {
            passed.push(match one.without_origin() {
                Type::Text | Type::Number | Type::Boolean => one.clone(),
                _ => one.item(),
            });
        }
        Type::one_of(passed)
    }

    /// What a loop over this gives, one at a time.
    pub fn item(&self) -> Type {
        match self {
            Type::List(item) | Type::ListByHandle(item) | Type::References(item) => *item.clone(),
            Type::ValueOf(stored) => stored.holds.item().with_origin(&stored.origin),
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

//! Finds the properties that code like `product.images[index].width` reads, one after another.

use crate::core::model::typing::basis::Basis;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::known_texts::KnownTexts;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::property::any_of;
use crate::core::model::typing::property::property_of;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::FieldName;
use crate::core::objects::types::Type;
use crate::core::shopify::liquid_file::Key;
use crate::core::shopify::liquid_file::Lookup;

/// One property that is read: `product.featured_image.width` has two.
#[derive(Clone, Debug)]
pub struct PropertyRead {
    pub key: Key,
    /// What it's read from.
    pub owner: Type,
    pub property: Property,
    /// The metafields it's read from without `.value`, when only their values have it.
    pub only_on_value_of: Vec<FieldName>,
    /// Whether nothing is read from it, as with `width` above.
    pub is_last: bool,
    /// For a key like `[size]`, when it's known which texts that can be. `property` is what
    /// the read gives with any of them.
    pub by_text: Option<ReadsByText>,
    /// All the texts that the key can be, when it's one of those reads.
    pub texts_of_key: Vec<String>,
    /// What the owner and the key are made from.
    pub basis: Basis,
}

impl PropertyRead {
    /// Takes out what the key already is at another time, since nobody meant that by it.
    pub fn leave_out_other_texts(&self, names: &mut Vec<&str>) {
        names.retain(|name| !self.texts_of_key.iter().any(|text| text == name));
    }
}

/// The same read once for each text that its key can be, with that text as the key's name.
#[derive(Clone, Debug)]
pub struct ReadsByText {
    pub reads: Vec<PropertyRead>,
    /// Whether the key is really each of the texts at some time. If not, one that doesn't work
    /// isn't a mistake for sure.
    pub each_occurs: bool,
}

/// Also returns the type of the last one. `texts_of_variable` gives the texts of a variable in
/// brackets.
pub fn read_keys(
    keys: &[Key],
    variable: Type,
    context: &Context,
    texts_of_variable: impl Fn(&Lookup) -> Texts,
) -> (Vec<PropertyRead>, Type) {
    let mut reads = Vec::new();
    let mut owner = variable;
    for (index, key) in keys.iter().enumerate() {
        let is_last = index + 1 == keys.len();
        let texts = key.variable.as_ref().map(&texts_of_variable);
        let read = match texts {
            // `[size]` gives any item of a list, whatever it is.
            _ if has_list(&owner) => read_key(key, &owner, is_last, context),
            Some(Texts::Known(texts)) if !texts.is_list() && !texts.texts().is_empty() => {
                read_each_text(key, &texts, &owner, is_last, context)
            }
            Some(Texts::Unknown(Reason::TooManyTexts)) => {
                with_too_many_texts(read_key(key, &owner, is_last, context))
            }
            _ => read_key(key, &owner, is_last, context),
        };
        owner = match &read.property {
            Property::Exists(its_type) => its_type.clone(),
            Property::Missing => Type::Unknown(Reason::AfterMissingProperty),
            Property::Unknown(reason) => Type::Unknown(*reason),
        };
        reads.push(read);
    }
    (reads, owner)
}

fn has_list(owner: &Type) -> bool {
    let owner = owner.without_origin();
    let mut possible = owner.possible().iter();
    possible.any(|one| matches!(one, Type::List(_) | Type::References(_)))
}

fn read_key(key: &Key, owner: &Type, is_last: bool, context: &Context) -> PropertyRead {
    let property = property_of(owner, key.name.as_deref(), context);
    PropertyRead {
        key: key.clone(),
        only_on_value_of: match property {
            Property::Unknown(Reason::OnlyOnValue) => {
                metafields_whose_value_has(owner, key, context)
            }
            _ => Vec::new(),
        },
        owner: owner.without_origin(),
        property,
        is_last,
        by_text: None,
        texts_of_key: Vec::new(),
        basis: Basis::none(),
    }
}

fn read_each_text(
    key: &Key,
    texts: &KnownTexts,
    owner: &Type,
    is_last: bool,
    context: &Context,
) -> PropertyRead {
    let mut reads = Vec::new();
    for text in texts.texts() {
        let key = Key {
            name: Some(text.clone()),
            ..key.clone()
        };
        reads.push(PropertyRead {
            texts_of_key: texts.texts().into_iter().cloned().collect(),
            ..read_key(&key, owner, is_last, context)
        });
    }
    PropertyRead {
        key: key.clone(),
        owner: owner.without_origin(),
        property: any_of(reads.iter().map(|read| read.property.clone()).collect()),
        only_on_value_of: Vec::new(),
        is_last,
        by_text: Some(ReadsByText {
            reads,
            each_occurs: texts.each_occurs(),
        }),
        texts_of_key: Vec::new(),
        basis: Basis::none(),
    }
}

fn with_too_many_texts(read: PropertyRead) -> PropertyRead {
    match read.property {
        Property::Unknown(Reason::ComputedName) => PropertyRead {
            property: Property::Unknown(Reason::TooManyTexts),
            ..read
        },
        _ => read,
    }
}

/// Empty when the owner itself isn't known, because a property before this one lacks `.value`.
fn metafields_whose_value_has(owner: &Type, key: &Key, context: &Context) -> Vec<FieldName> {
    let mut fields = Vec::new();
    for one in owner.without_origin().possible() {
        let property = property_of(one, key.name.as_deref(), context);
        if let Type::Metafield { name, .. } = one
            && property == Property::Unknown(Reason::OnlyOnValue)
        {
            fields.push(name.clone());
        }
    }
    fields
}

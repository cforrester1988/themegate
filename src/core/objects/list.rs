//! Shopify's list of objects and filters, with our corrections, ready to look things up in.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;

use crate::core::objects::corrections::Corrections;
use crate::core::objects::entries::to_entries;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::shopify::docset::Docset;
use crate::core::shopify::docset::read_docset;

/// What these hold is defined in each store, so only a store's definitions can tell
/// what's missing from them.
const DEFINED_IN_STORE: [&str; 3] = ["metafield_namespace", "metafields", "metaobjects"];

/// The answer to "what is `product.title`?"
#[derive(Clone, Debug, PartialEq)]
pub enum Property {
    /// It exists. Its type can still be unknown.
    Exists(Type),
    /// It's known what the owner is, and that has no such property.
    Missing,
    /// It isn't known what the owner is, or which properties that has.
    Unknown(Reason),
}

/// All properties of an object, for the Liquid engine. It gets them in advance and gives
/// the same answers as `ObjectList::property`.
#[derive(Debug, Serialize)]
pub struct PropertyNames {
    pub documented: Vec<String>,
    /// They may exist.
    pub uncertain: Vec<String>,
    /// Whether any other may exist too.
    pub is_open: bool,
}

pub struct ObjectList {
    pub(super) objects: BTreeMap<String, Object>,
    pub(super) filters: BTreeMap<String, Type>,
}

pub struct Object {
    pub(super) properties: BTreeMap<String, Type>,
    /// Properties that it may have, though Shopify's documentation doesn't say so.
    pub(super) doubtful: BTreeSet<String>,
    /// Whether it has more properties than anyone has written down.
    pub(super) is_incomplete: bool,
    /// What a variable with the object's name holds. For `collections` that's a list.
    pub(super) variable: Type,
    /// Whether every file has that variable, though it can be empty on some pages.
    pub(super) is_in_every_file: bool,
}

impl ObjectList {
    /// `folder` is the one with Shopify's `objects.json` and `filters.json`.
    pub fn read(folder: &Path) -> Result<ObjectList, String> {
        let mut list = ObjectList::without_corrections(read_docset(folder)?)?;
        Corrections::read()?.apply(&mut list);
        Ok(list)
    }

    pub fn without_corrections(docset: Docset) -> Result<ObjectList, String> {
        let mut objects = BTreeMap::new();
        for entry in to_entries(docset.objects)? {
            objects.insert(entry.name.clone(), entry.into_object());
        }
        let filters = to_entries(docset.filters)?.into_iter();
        Ok(ObjectList {
            objects,
            filters: filters
                .map(|filter| (filter.name.clone(), filter.result()))
                .collect(),
        })
    }

    pub fn has(&self, object: &str) -> bool {
        self.objects.contains_key(object)
    }

    pub fn property_names(&self, object: &str) -> Vec<&str> {
        match self.objects.get(object) {
            Some(object) => object.properties.keys().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    pub fn has_property(&self, object: &str, property: &str) -> bool {
        self.property_names(object).contains(&property)
    }

    pub fn property(&self, object: &str, property: &str) -> Property {
        let known = self.objects.get(object);
        if let Some(known) = known
            && let Some(property) = known.properties.get(property)
        {
            return Property::Exists(property.clone());
        }
        if object == "metaobject" {
            return Property::Unknown(Reason::MetaobjectField);
        }
        if DEFINED_IN_STORE.contains(&object) {
            return Property::Unknown(Reason::StoreDefinition);
        }
        match known {
            Some(known) if known.properties.is_empty() => {
                Property::Unknown(Reason::NoPropertiesInList)
            }
            // `form_errors` is an object and a list of texts at once.
            Some(known)
                if matches!(known.variable, Type::List(_))
                    && matches!(property, "first" | "last" | "size") =>
            {
                Property::Unknown(Reason::NoTypeInList)
            }
            Some(known) if known.may_have(property) => Property::Unknown(Reason::Undocumented),
            Some(_) => Property::Missing,
            None => Property::Unknown(Reason::NoPropertiesInList),
        }
    }

    /// Every object with its properties.
    pub fn all_property_names(&self) -> BTreeMap<String, PropertyNames> {
        let objects = self.objects.iter();
        objects
            .map(|(name, object)| (name.clone(), self.names_in(name, object)))
            .collect()
    }

    fn names_in(&self, name: &str, object: &Object) -> PropertyNames {
        let mut candidates: Vec<String> = object.doubtful.iter().cloned().collect();
        candidates.extend(["empty?", "first", "last", "size"].map(str::to_string));
        for property in object.properties.keys() {
            candidates.push(match property.strip_suffix('?') {
                Some(without) => without.to_string(),
                None => format!("{property}?"),
            });
        }
        candidates
            .retain(|candidate| matches!(self.property(name, candidate), Property::Unknown(_)));
        // A name that no object has gets the answer for all names that aren't listed.
        let not_listed = self.property(name, "a name that no object has");
        let is_open = matches!(not_listed, Property::Unknown(_));
        PropertyNames {
            documented: object.properties.keys().cloned().collect(),
            uncertain: if is_open { Vec::new() } else { candidates },
            is_open,
        }
    }

    pub fn filter_names(&self) -> Vec<String> {
        self.filters.keys().cloned().collect()
    }

    /// The variables that Shopify gives to every file, with what they hold.
    pub fn variables_in_every_file(&self) -> BTreeMap<&str, &Type> {
        let objects = self.objects.iter();
        objects
            .filter(|(_, object)| object.is_in_every_file)
            .map(|(name, object)| (name.as_str(), &object.variable))
            .collect()
    }

    /// What a variable holds that Shopify gives to every file.
    pub fn variable_in_every_file(&self, name: &str) -> Option<Type> {
        let object = self.objects.get(name)?;
        object.is_in_every_file.then(|| object.variable.clone())
    }

    /// What a variable holds that Shopify gives only to some files, such as `section`.
    pub fn variable_in_some_files(&self, name: &str) -> Option<Type> {
        self.objects.get(name).map(|object| object.variable.clone())
    }

    pub fn result_of_filter(&self, filter: &str) -> Type {
        let result = self.filters.get(filter).cloned();
        result.unwrap_or(Type::Unknown(Reason::NoTypeInList))
    }
}

impl Object {
    /// For a property that Shopify's list doesn't have.
    fn may_have(&self, property: &str) -> bool {
        self.is_incomplete || self.doubtful.contains(property) || self.may_answer(property)
    }

    /// The code behind most objects isn't public, so it may have a question that the list
    /// lacks. A text, a number or a list has none, as Liquid's public code shows.
    fn may_answer(&self, property: &str) -> bool {
        match property.strip_suffix('?') {
            // Shopify documents `empty?` only for the cart.
            Some("empty") => true,
            Some(name) => self.properties.contains_key(name),
            // Shopify's themes read `recommendations.performed`, and the list has
            // `performed?`.
            None => self.properties.contains_key(&format!("{property}?")),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::ObjectList;
    use super::Property;
    use crate::core::objects::reason::Reason;
    use crate::core::objects::types::Type;

    fn reference_list() -> ObjectList {
        let folder =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes/theme-liquid-docs/data");
        ObjectList::read(&folder).unwrap()
    }

    #[test]
    fn a_property_exists_is_missing_or_is_not_known() {
        let list = reference_list();
        for (object, property, expected) in [
            ("product", "title", Property::Exists(Type::Text)),
            ("product", "titel", Property::Missing),
            // The entry is there, without a type.
            (
                "product",
                "options_by_name",
                Property::Exists(Type::Unknown(Reason::NoTypeInList)),
            ),
            (
                "content_for_header",
                "x",
                Property::Unknown(Reason::NoPropertiesInList),
            ),
            ("wrong", "x", Property::Unknown(Reason::NoPropertiesInList)),
            (
                "metaobject",
                "price",
                Property::Unknown(Reason::MetaobjectField),
            ),
            ("form", "context", Property::Unknown(Reason::Undocumented)),
            ("order", "currency", Property::Unknown(Reason::Undocumented)),
            ("customer", "b2b", Property::Unknown(Reason::Undocumented)),
            (
                "form_errors",
                "size",
                Property::Unknown(Reason::NoTypeInList),
            ),
        ] {
            let found = list.property(object, property);
            assert_eq!(found, expected, "{object}.{property}");
        }
    }

    #[test]
    fn the_names_for_the_engine_give_the_same_answers() {
        let list = reference_list();
        let all = list.all_property_names();
        for (object, property) in [
            ("product", "title"),
            ("product", "titel"),
            ("cart", "empty?"),
            ("cart", "total_discounts"),
            ("recommendations", "performed"),
            ("form_errors", "size"),
            ("form", "context"),
            ("metaobject", "price"),
            ("content_for_header", "x"),
        ] {
            let names = &all[object];
            let property_name = property.to_string();
            let answer = list.property(object, property);
            let expected = match answer {
                Property::Exists(_) => names.documented.contains(&property_name),
                Property::Unknown(_) => names.is_open || names.uncertain.contains(&property_name),
                Property::Missing => {
                    !names.is_open
                        && !names.documented.contains(&property_name)
                        && !names.uncertain.contains(&property_name)
                }
            };
            assert!(expected, "{object}.{property}: {names:?}");
        }
    }

    #[test]
    fn several_types_in_the_list_stay_apart_only_when_they_differ() {
        let list = reference_list();
        // One text for each kind of media.
        let one = list.property("media", "media_type");
        assert_eq!(one, Property::Exists(Type::Text));
        // Shopify's list has "untyped" beside the real types.
        let unclear = list.property("link", "object");
        let unknown = Type::Unknown(Reason::NoTypeInList);
        assert_eq!(unclear, Property::Exists(unknown));
        // `media` stands for an image, a model or a video, each with other properties.
        let sources = Property::Exists(Type::OneOf(vec![
            Type::list_of(Type::object("model_source")),
            Type::list_of(Type::object("video_source")),
        ]));
        assert_eq!(list.property("media", "sources"), sources);
    }

    #[test]
    fn filters_have_their_other_names_too() {
        let list = reference_list();
        assert_eq!(list.result_of_filter("t"), Type::Text);
        assert_eq!(list.result_of_filter("times"), Type::Number);
        for without_type in ["first", "weight", "wrong"] {
            let unknown = Type::Unknown(Reason::NoTypeInList);
            assert_eq!(list.result_of_filter(without_type), unknown);
        }
    }
}

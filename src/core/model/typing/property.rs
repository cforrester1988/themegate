//! Answers what `a.b` is when the type of `a` is known.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `inferArrayTypeLookupType` and
//! `inferPseudoTypePropertyType`. Those give the same answer for a property that
//! doesn't exist and for one that can't be decided. Here they're apart.

use crate::core::model::setting_reads::Undecided;
use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::metafields::metafield;
use crate::core::model::typing::metafields::property_of_metafield;
use crate::core::model::typing::metaobjects::entry_of_type;
use crate::core::model::typing::metaobjects::property_of_entries;
use crate::core::model::typing::metaobjects::property_of_metaobject;
use crate::core::model::typing::metaobjects::property_of_references;
use crate::core::model::typing::metaobjects::property_of_unclear;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::SettingsOf;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;
use crate::core::shopify::schema::Setting;
use crate::core::shopify::type_names::type_name_of_setting;

/// `name` is nothing for a key that isn't written out, such as `[0]` or `[name]`.
pub fn property_of(owner: &Type, name: Option<&str>, context: &Context) -> Property {
    match owner {
        Type::Unknown(reason) => Property::Unknown(*reason),
        // Reading from nothing gives nothing again, without an error.
        Type::Nothing => Property::Exists(Type::Nothing),
        Type::OneOf(types) => property_of_any(types, name, context),
        Type::ValueOf(stored) => match property_of(&stored.holds, name, context) {
            // `sizes.value.first`, which is one of the texts in the metafield.
            Property::Exists(item)
                if matches!(stored.holds, Type::List(_)) && name != Some("size") =>
            {
                Property::Exists(item.with_origin(&stored.origin))
            }
            property => property,
        },
        Type::List(item) | Type::ListByHandle(item) => {
            let is_by_handle = matches!(owner, Type::ListByHandle(_));
            property_of_list(item, is_by_handle, name)
        }
        Type::References(item) => property_of_references(item, name),
        Type::Metaobjects => Property::Exists(Type::EntriesOf(Box::new(entry_of_type(name)))),
        Type::ClosestMetaobjects => Property::Exists(entry_of_type(name)),
        Type::EntriesOf(entry) => property_of_entries(entry, name),
        _ => match name {
            Some(name) => named_property(owner, name, context),
            None => Property::Unknown(Reason::ComputedName),
        },
    }
}

fn property_of_any(types: &[Type], name: Option<&str>, context: &Context) -> Property {
    let properties = types.iter().map(|one| property_of(one, name, context));
    any_of(properties.collect())
}

/// What a property is that can be any of these. It's missing only when all of them are.
pub fn any_of(properties: Vec<Property>) -> Property {
    let mut found = Vec::new();
    let mut undefined = None;
    for property in properties {
        match property {
            Property::Exists(its_type) => found.push(its_type),
            Property::Missing => {}
            // A metafield that one kind of owner lacks can still be defined for another, and so
            // can the field of a metaobject.
            Property::Unknown(
                reason @ (Reason::NoDefinition | Reason::NoMetaobjectField | Reason::OnlyOnValue),
            ) => {
                undefined = Some(reason);
            }
            Property::Unknown(reason) => return Property::Unknown(reason),
        }
    }
    if !found.is_empty() {
        return Property::Exists(Type::one_of(found));
    }
    undefined.map_or(Property::Missing, Property::Unknown)
}

fn property_of_list(item: &Type, is_by_handle: bool, name: Option<&str>) -> Property {
    match name {
        None | Some("first" | "last") => Property::Exists(item.clone()),
        Some("size") => Property::Exists(Type::Number),
        // A list from a setting has it and others don't, and the type is the same for both.
        Some("count") => Property::Unknown(Reason::NoTypeInList),
        Some(_) if is_by_handle => Property::Exists(item.clone()),
        // Some of these have named values too, such as `item.properties.message`.
        Some(_) if matches!(item, Type::Unknown(_)) => Property::Unknown(Reason::NoTypeInList),
        Some(_) => Property::Missing,
    }
}

fn named_property(owner: &Type, name: &str, context: &Context) -> Property {
    match owner {
        Type::Text => match name {
            "first" | "last" => Property::Exists(Type::Text),
            "size" => Property::Exists(Type::Number),
            _ => Property::Missing,
        },
        Type::Number if name == "size" => Property::Exists(Type::Number),
        Type::Object(object) => property_of_object(object, name, context),
        Type::Metafields(kind) => Property::Exists(Type::MetafieldNamespace {
            kind: kind.clone(),
            namespace: name.to_string(),
        }),
        Type::MetafieldNamespace { kind, namespace } => metafield(kind, namespace, name, context),
        Type::Metafield { name: field, value } => {
            property_of_metafield(field, value, name, context)
        }
        Type::Metaobject(metaobject) => property_of_metaobject(metaobject, name, context),
        Type::UnclearMetaobject(reason) => property_of_unclear(*reason, name, context),
        Type::Settings(settings_of) => property_of_settings(*settings_of, name, context),
        _ => Property::Missing,
    }
}

fn property_of_object(object: &str, name: &str, context: &Context) -> Property {
    let kind = context.file.kind;
    match (object, name) {
        ("section", "settings") => Property::Exists(Type::Settings(SettingsOf::Section)),
        ("block", "settings") => Property::Exists(Type::Settings(SettingsOf::Block)),
        // These are the blocks of a section in another file, not the one that `block`
        // stands for here.
        ("section", "blocks") if kind != FileKind::Section => {
            let block = Type::Unknown(Reason::Setting(Undecided::OtherFile.text()));
            Property::Exists(Type::list_of(block))
        }
        // What stands between `{% block %}` and `{% endblock %}`. A block can pass itself to a
        // snippet.
        ("block", "content") if matches!(kind, FileKind::Block | FileKind::Snippet) => {
            Property::Exists(Type::Text)
        }
        // Shopify's list calls it one metaobject, and the documentation on dynamic sources
        // has `closest.metaobject[<definition_type>]`.
        ("closest", "metaobject") => Property::Exists(Type::ClosestMetaobjects),
        // Shopify's list has one type for the metafields of all objects.
        (_, "metafields") if context.objects.has_property(object, name) => {
            Property::Exists(Type::Metafields(object.to_string()))
        }
        _ => context.objects.property(object, name),
    }
}

/// What the setting with this ID holds.
pub fn property_of_settings(settings_of: SettingsOf, id: &str, context: &Context) -> Property {
    let path = context.file.source.path.clone();
    let scope = match settings_of {
        SettingsOf::Theme => Scope::Theme,
        SettingsOf::Section => Scope::Section(path),
        SettingsOf::Block if context.file.kind == FileKind::Section => Scope::BlocksOfSection(path),
        SettingsOf::Block => Scope::ThemeBlock(path),
    };
    let found = match context.settings.find(&scope, id) {
        Ok(found) => found,
        Err(reason) => return Property::Unknown(Reason::Setting(reason.text())),
    };
    if found.is_empty() {
        return Property::Missing;
    }
    // In a section with a static block, that block isn't among those found. It can have a
    // setting with the same ID and another type.
    if let Some(Defined::InPart(_, reason)) = context.settings.defined_in(&scope) {
        return Property::Exists(Type::Unknown(Reason::Setting(reason.text())));
    }
    let types = found.iter().map(|setting| value_of_setting(setting));
    Property::Exists(Type::one_of(types.collect()))
}

/// Shopify's `settingReturnType`, and the type of metaobject.
fn value_of_setting(setting: &Setting) -> Type {
    let metaobject = match &setting.metaobject_type {
        Some(metaobject) => Type::Metaobject(metaobject.name.clone()),
        None => Type::UnclearMetaobject(Reason::UnknownMetaobjectType),
    };
    match setting.type_name.as_str() {
        "metaobject" => return metaobject,
        "metaobject_list" => return Type::list_of(metaobject),
        _ => {}
    }
    match type_name_of_setting(&setting.type_name) {
        Some(name) => Type::from_written(&name),
        None => Type::Unknown(Reason::SettingType),
    }
}

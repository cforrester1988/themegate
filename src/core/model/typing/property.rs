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
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::SettingsOf;
use crate::core::objects::types::Type;
use crate::core::project::files::FileKind;
use crate::core::shopify::type_names::type_name_of_setting;

/// `name` is nothing for a key that isn't written out, such as `[0]` or `[name]`.
pub fn property_of(owner: &Type, name: Option<&str>, context: &Context) -> Property {
    match owner {
        Type::Unknown(reason) => Property::Unknown(*reason),
        // Reading from nothing gives nothing again, without an error.
        Type::Nothing => Property::Exists(Type::Nothing),
        Type::OneOf(types) => property_of_any(types, name, context),
        Type::List(item) | Type::ListByHandle(item) => {
            let is_by_handle = matches!(owner, Type::ListByHandle(_));
            property_of_list(item, is_by_handle, name)
        }
        _ => match name {
            Some(name) => named_property(owner, name, context),
            None => Property::Unknown(Reason::ComputedName),
        },
    }
}

/// The property is missing only when none of the types has it.
fn property_of_any(types: &[Type], name: Option<&str>, context: &Context) -> Property {
    let mut found = Vec::new();
    let mut undefined = None;
    for one_type in types {
        match property_of(one_type, name, context) {
            Property::Exists(its_type) => found.push(its_type),
            Property::Missing => {}
            // A metafield that one kind of owner lacks can still be defined for another.
            Property::Unknown(Reason::NoDefinition) => {
                undefined = undefined.or(Some(Reason::NoDefinition));
            }
            Property::Unknown(Reason::NotInReducedFile) => {
                undefined = Some(Reason::NotInReducedFile);
            }
            Property::Unknown(reason) => return Property::Unknown(reason),
        }
    }
    match undefined {
        _ if !found.is_empty() => Property::Exists(Type::one_of(found)),
        Some(reason) => Property::Unknown(reason),
        None => Property::Missing,
    }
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
        Type::Metafield(value) => property_of_metafield(value, name, context),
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
        // What stands between `{% block %}` and `{% endblock %}`.
        ("block", "content") if kind == FileKind::Block => Property::Exists(Type::Text),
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
    let types = found
        .iter()
        .map(|setting| value_of_setting(&setting.type_name));
    Property::Exists(Type::one_of(types.collect()))
}

/// Shopify's `settingReturnType`.
fn value_of_setting(setting_type: &str) -> Type {
    match type_name_of_setting(setting_type) {
        Some(name) => Type::from_written(&name),
        None => Type::Unknown(Reason::SettingType),
    }
}

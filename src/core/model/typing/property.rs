//! Answers what `a.b` is when the type of `a` is known.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `inferArrayTypeLookupType` and
//! `inferPseudoTypePropertyType`. Those give the same answer for a property that
//! doesn't exist and for one that can't be decided. Here they're apart.

use crate::core::model::setting_reads::Undecided;
use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::typing::context::Context;
use crate::core::objects::list::Property;
use crate::core::objects::list::written_type;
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
    for one_type in types {
        match property_of(one_type, name, context) {
            Property::Exists(its_type) => found.push(its_type),
            Property::Missing => {}
            Property::Unknown(reason) => return Property::Unknown(reason),
        }
    }
    if found.is_empty() {
        Property::Missing
    } else {
        Property::Exists(Type::one_of(found))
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
        Type::Settings(settings_of) => match type_of_setting(name, *settings_of, context) {
            Ok(Some(setting)) => Property::Exists(setting),
            Ok(None) => Property::Missing,
            Err(reason) => Property::Unknown(Reason::Setting(reason)),
        },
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
            let block = Type::Unknown(Reason::Setting(Undecided::OtherFile));
            Property::Exists(Type::list_of(block))
        }
        // What stands between `{% block %}` and `{% endblock %}`.
        ("block", "content") if kind == FileKind::Block => Property::Exists(Type::Text),
        _ => context.objects.property(object, name),
    }
}

/// The type of the setting with this ID, or nothing when it isn't defined. Fails when
/// it can't be known which setting that is.
pub fn type_of_setting(
    id: &str,
    settings_of: SettingsOf,
    context: &Context,
) -> Result<Option<Type>, Undecided> {
    let path = context.file.source.path.clone();
    let scope = match settings_of {
        SettingsOf::Theme => Scope::Theme,
        SettingsOf::Section => Scope::Section(path),
        SettingsOf::Block if context.file.kind == FileKind::Section => Scope::BlocksOfSection(path),
        SettingsOf::Block => Scope::ThemeBlock(path),
    };
    let found = context.settings.find(&scope, id)?;
    if found.is_empty() {
        return Ok(None);
    }
    if let Some(Defined::InPart(_, reason)) = context.settings.defined_in(&scope) {
        // Another block can have a setting with the same ID and another type.
        return Ok(Some(Type::Unknown(Reason::Setting(*reason))));
    }
    let types = found
        .iter()
        .map(|setting| value_of_setting(&setting.type_name));
    Ok(Some(Type::one_of(types.collect())))
}

/// Shopify's `settingReturnType`.
fn value_of_setting(setting_type: &str) -> Type {
    match type_name_of_setting(setting_type) {
        Some(name) => written_type(&name),
        None => Type::Unknown(Reason::SettingType),
    }
}

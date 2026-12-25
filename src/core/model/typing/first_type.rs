//! The type of a name at the start of a file, before the file itself sets anything.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `seedSymbolsTable`, `getContextualEntries`,
//! `themeBlockVariableTypes` and `inferLiquidDocParamType`.

use crate::core::model::typing::basis::Basis;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::known_names::Value;
use crate::core::model::typing::known_texts::Texts;
use crate::core::model::typing::property::property_of_settings;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::SettingsOf;
use crate::core::objects::types::Type;
use crate::core::project::FolderKind;
use crate::core::project::files::FileKind;
use crate::core::shopify::type_names::TypeName;

/// Shopify's documentation doesn't have these any more. `locale` and the like are texts.
const CHECKOUT_LAYOUT: &str = "layout/checkout.liquid";
const CHECKOUT_VARIABLES: [&str; 13] = [
    "alternative_payment_methods",
    "breadcrumb",
    "checkout_html_classes",
    "checkout_scripts",
    "checkout_stylesheets",
    "content_for_footer",
    "content_for_logo",
    "content_for_order_summary",
    "direction",
    "locale",
    "order_summary_toggle",
    "skip_to_content_link",
    "tracking_code",
];

const SECTION_VARIABLES: [&str; 4] = ["section", "predictive_search", "recommendations", "comment"];
const BLOCK_VARIABLES: [&str; 4] = ["app", "section", "recommendations", "block"];

/// With what the files that render this one pass, when the file itself doesn't say.
pub fn first_value(name: &str, context: &Context) -> Value {
    let declared = first_type(name, context);
    let Some(passed) = context.passed.get(name) else {
        if context.is_rendered && declared == Type::Unknown(Reason::MaybePassed) {
            return passed_by_nobody(name);
        }
        return Value::at_first(declared);
    };
    let can_come_from_callers = match &declared {
        Type::Unknown(reason) => is_left_to_callers(*reason),
        _ => true,
    };
    if !can_come_from_callers {
        return Value::at_first(declared);
    }
    let mut its_type = passed.its_type.clone();
    let mut texts = passed.texts.clone();
    if passed.is_left_out
        && let Some(without_it) = type_when_left_out(name, context)
    {
        its_type = Type::one_of(vec![its_type, without_it]);
        texts = Texts::unknown();
    }
    Value {
        its_type: narrowed(declared, its_type),
        texts,
        basis: Basis {
            parameters: [name.to_string()].into(),
            is_sure: passed.is_sure,
        },
    }
}

/// `x` before `{% if a %}{% assign x = product %}{% endif %}`: every file that renders the
/// snippet is known, and none passes it. One that isn't written yet can, so a mistake can't
/// rest on that.
fn passed_by_nobody(name: &str) -> Value {
    Value {
        its_type: Type::Nothing,
        texts: Texts::nothing(),
        basis: Basis {
            parameters: [name.to_string()].into(),
            is_sure: false,
        },
    }
}

/// Whether the file only says that others give the name a value, not which. `MaybePassed` isn't
/// here, because `first_type` only says it about a name that no other file passes. With any other
/// reason, something else can still set the name, whatever the callers pass.
fn is_left_to_callers(reason: Reason) -> bool {
    matches!(
        reason,
        Reason::FromOtherFile
            | Reason::ParameterType
            | Reason::TextParameter
            // `forloop`, from `render 'card' for products`
            | Reason::NotInThisFile
    )
}

/// A type in the `{% doc %}` wins, except where it leaves something open.
fn narrowed(declared: Type, passed: Type) -> Type {
    // Nobody knows more than the file itself.
    if passed == Type::Unknown(Reason::FromOtherFile) {
        return declared;
    }
    let is_metaobject = |one: &Type| {
        let one = one.without_origin();
        matches!(one, Type::Metaobject(_) | Type::UnclearMetaobject(_))
    };
    let fits = match &declared {
        Type::Unknown(_) => true,
        Type::UnclearMetaobject(_) => passed.possible().iter().all(is_metaobject),
        // `{string[]}` or `{metaobject[]}`
        Type::List(item) if matches!(**item, Type::Unknown(_) | Type::UnclearMetaobject(_)) => {
            passed.possible().iter().all(Type::is_list)
        }
        _ => false,
    };
    if fits { passed } else { declared }
}

fn first_type(name: &str, context: &Context) -> Type {
    if context.template_names.has(name) {
        return Type::Unknown(Reason::MaybeSetInTemplate);
    }
    if context.file.kind == FileKind::Block
        && let Some(block_variable) = block_variable(name, context)
    {
        return block_variable;
    }
    let mut parameters = context.file.parameters.iter();
    if let Some(parameter) = parameters.find(|parameter| parameter.name == name) {
        return parameter_type(parameter.type_name.as_ref(), context);
    }
    if context.is_given(name) {
        return Type::Unknown(Reason::FromOtherFile);
    }
    if let Some(from_shopify) = type_from_shopify(name, context) {
        return from_shopify;
    }
    let without_value = match context.file.kind {
        _ if is_known_elsewhere(name) => Reason::NotInThisFile,
        // So `link | default: false` isn't surely a boolean.
        FileKind::Snippet | FileKind::Block => Reason::MaybePassed,
        FileKind::Layout | FileKind::Section | FileKind::Template => Reason::Undeclared,
    };
    Type::Unknown(without_value)
}

/// What the name holds in this file when no other file gives it a value.
fn type_from_shopify(name: &str, context: &Context) -> Option<Type> {
    if name == "settings" {
        return Some(Type::Settings(SettingsOf::Theme));
    }
    if name == "metaobject" {
        return Some(context.metaobject.clone());
    }
    if variables_of(context).contains(&name) {
        context.objects.variable_in_some_files(name)
    } else {
        context.objects.variable_in_every_file(name)
    }
}

/// What a snippet has when a file that renders it doesn't pass the name. Nothing when that's
/// surely no value.
fn type_when_left_out(name: &str, context: &Context) -> Option<Type> {
    let elsewhere = || is_known_elsewhere(name).then_some(Type::Unknown(Reason::NotInThisFile));
    type_from_shopify(name, context).or_else(elsewhere)
}

/// Whether Shopify gives the name to other files, or to the content of a tag.
fn is_known_elsewhere(name: &str) -> bool {
    let in_a_tag = ["form", "forloop", "paginate", "tablerowloop"];
    [
        &SECTION_VARIABLES[..],
        &BLOCK_VARIABLES,
        &CHECKOUT_VARIABLES,
        &in_a_tag,
    ]
    .iter()
    .any(|names| names.contains(&name))
}

/// A theme block's settings are also variables in its file, and so is `content`, the
/// text between `{% block %}` and `{% endblock %}`. They win over a `{% doc %}`.
fn block_variable(name: &str, context: &Context) -> Option<Type> {
    if context.settings.kind == FolderKind::Extension {
        // An app block with a text setting `product` can still mean the product of the page.
        let setting = property_of_settings(SettingsOf::Block, name, context);
        let is_missing = matches!(setting, Property::Missing);
        return (!is_missing).then_some(Type::Unknown(Reason::AppBlockVariable));
    }
    if name == "content" {
        return Some(Type::Text);
    }
    match property_of_settings(SettingsOf::Block, name, context) {
        Property::Exists(setting) => Some(setting),
        Property::Missing => None,
        // Any name can be a setting when the schema can't be read.
        Property::Unknown(reason) => Some(Type::Unknown(reason)),
    }
}

fn parameter_type(written: Option<&TypeName>, context: &Context) -> Type {
    let Some(written) = written else {
        return Type::Unknown(Reason::ParameterType);
    };
    if let TypeName::Single(name) | TypeName::ListOf(name) = written {
        if name == "string" {
            // Horizon passes colors to a `{string}` and then reads their `rgb`, in
            // snippets/contrast-override.liquid.
            return like_written(written, Type::Unknown(Reason::TextParameter));
        }
        let is_basic = matches!(name.as_str(), "string" | "number" | "boolean");
        // That leaves `object`, which can be anything, and names that Shopify doesn't have.
        if !is_basic && !context.objects.has(name) {
            return Type::Unknown(Reason::ParameterType);
        }
        // It's one from another file, not the section or block of this one, so nothing is
        // known about its settings.
        if matches!(name.as_str(), "section" | "block") {
            return like_written(written, Type::Unknown(Reason::FromOtherFile));
        }
    }
    Type::from_written(written)
}

/// A list of it, if the `{% doc %}` says that it's a list.
fn like_written(written: &TypeName, item: Type) -> Type {
    match written {
        TypeName::ListOf(_) => Type::list_of(item),
        _ => item,
    }
}

/// The variables that only some kinds of files have.
fn variables_of(context: &Context) -> &'static [&'static str] {
    match context.file.kind {
        FileKind::Section => &SECTION_VARIABLES,
        FileKind::Block => &BLOCK_VARIABLES,
        // Shopify's code leaves out the last two, but a snippet can read those of the
        // section or block that renders it.
        FileKind::Snippet => &["app", "section", "block"],
        FileKind::Layout if context.file.source.path == CHECKOUT_LAYOUT => &CHECKOUT_VARIABLES,
        FileKind::Layout | FileKind::Template => &[],
    }
}

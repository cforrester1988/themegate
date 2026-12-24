//! The type of a name at the start of a file, before the file itself sets anything.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `seedSymbolsTable`, `getContextualEntries`,
//! `themeBlockVariableTypes` and `inferLiquidDocParamType`.

use crate::core::model::typing::context::Context;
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

pub fn first_type(name: &str, context: &Context) -> Type {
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
    if context.meanings.is_given(name) {
        return Type::Unknown(Reason::FromOtherFile);
    }
    if name == "settings" {
        return Type::Settings(SettingsOf::Theme);
    }
    if name == "metaobject" {
        return context.metaobject.clone();
    }
    let from_shopify = if variables_of(context).contains(&name) {
        context.objects.variable_in_some_files(name)
    } else {
        context.objects.variable_in_every_file(name)
    };
    let without_value = match context.file.kind {
        _ if is_known_elsewhere(name) => Reason::NotInThisFile,
        // So `link | default: false` isn't surely a boolean.
        FileKind::Snippet | FileKind::Block => Reason::MaybePassed,
        FileKind::Layout | FileKind::Section | FileKind::Template => Reason::Undeclared,
    };
    from_shopify.unwrap_or(Type::Unknown(without_value))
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

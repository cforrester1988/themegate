//! Why the type of something isn't known.

use crate::core::model::setting_reads::Undecided;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Nothing gives the name a value, as far as gate can see.
    Undeclared,
    /// The file gets the value from one that renders it, and its `{% doc %}` doesn't
    /// say what it is.
    FromOtherFile,
    /// The `{% doc %}` gives no type, or one that says too little, such as `object`.
    ParameterType,
    /// Code that Shopify's parser left as text can set the name.
    UnreadCode,
    SyntaxError,
    /// Inside `{% snippet %}`, whose names aren't those of the file around it.
    InlineSnippet,
    /// `product[name]`
    ComputedName,
    /// Shopify's list doesn't say what the property holds or what the filter gives.
    NoTypeInList,
    /// Shopify's list has the object without any properties, or doesn't have it.
    NoPropertiesInList,
    /// Metafields and metaobjects are defined in each store.
    StoreDefinition,
    /// `product.titel.size`: there is no `titel` to read from.
    AfterMissingProperty,
    /// A loop over something that isn't a list.
    NotAList,
    /// Shopify doesn't say what a setting of this type holds.
    SettingType,
    /// It isn't known which setting is read.
    Setting(Undecided),
}

impl Reason {
    pub fn text(self) -> &'static str {
        match self {
            Reason::Undeclared => "nothing gives the name a value",
            Reason::FromOtherFile => "the value comes from the file that renders this one",
            Reason::ParameterType => "the `{% doc %}` doesn't say what the parameter holds",
            Reason::UnreadCode => "code that can't be read may set the name",
            Reason::SyntaxError => "the file has a syntax error",
            Reason::InlineSnippet => "it's inside a `{% snippet %}` tag",
            Reason::ComputedName => "the property's name is only known when the page is built",
            Reason::NoTypeInList => "Shopify's list doesn't say what it holds",
            Reason::NoPropertiesInList => "Shopify's list doesn't say which properties it has",
            Reason::StoreDefinition => "metafields and metaobjects are defined in each store",
            Reason::AfterMissingProperty => "the property before it doesn't exist",
            Reason::NotAList => "it comes from a loop over something that isn't a list",
            Reason::SettingType => "Shopify doesn't say what this type of setting holds",
            Reason::Setting(reason) => reason.text(),
        }
    }
}

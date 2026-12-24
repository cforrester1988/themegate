//! Why the type of something isn't known.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Nothing gives the name a value, as far as gate can see.
    Undeclared,
    /// The same in a snippet or block, but a file that renders it can pass a value: one that
    /// isn't written yet, or that gate can't follow.
    MaybePassed,
    /// Shopify gives the name to other files, or inside a tag, such as `forloop`. A snippet
    /// may still see it.
    NotInThisFile,
    /// The file gets the value from one that renders it, and its `{% doc %}` doesn't
    /// say what it is.
    FromOtherFile,
    /// The `{% doc %}` gives no type, or one that says too little, such as `object`.
    ParameterType,
    /// The `{% doc %}` says `string`. Shopify's own themes write that for colors too, so
    /// it doesn't prove that it's a text.
    TextParameter,
    /// Code that Shopify's parser left as text can set the name.
    UnreadCode,
    SyntaxError,
    /// Inside `{% snippet %}`, whose names aren't those of the file around it.
    InlineSnippet,
    /// `product[name]`
    ComputedName,
    /// Shopify's list doesn't say what the property holds or what the filter gives.
    NoTypeInList,
    /// It may exist, but Shopify's documentation doesn't say so.
    Undocumented,
    /// Shopify's list has the object without any properties, or doesn't have it.
    NoPropertiesInList,
    /// Metafields and metaobjects are defined in each store.
    StoreDefinition,
    /// No definitions file covers the metafield.
    DefinitionNotRead,
    /// The same for a namespace that an app reserved. The app can hide its definitions.
    AppDefinition,
    /// The metafield isn't in a file that should have it. Its check reports that.
    NoDefinition,
    /// The same, but that file holds only the names that some code used.
    NotInReducedFile,
    /// Two definitions files give the metafield different types.
    ConflictingDefinitions,
    /// `product.metafields.custom.size` is a metafield, or else the number of metafields.
    BuiltInName,
    /// Shopify doesn't say exactly what a metafield of this type holds.
    MetafieldType,
    /// Nothing compares the fields of metaobjects with their definitions yet.
    MetaobjectField,
    /// `product.titel.size`: there is no `titel` to read from.
    AfterMissingProperty,
    /// A loop over something that isn't a list.
    NotAList,
    /// Shopify doesn't say what a setting of this type holds.
    SettingType,
    /// It isn't known which setting is read, for the reason in this text.
    Setting(&'static str),
    /// Loops in loops that would take too long to follow.
    TooManyRounds,
}

impl Reason {
    pub fn text(self) -> &'static str {
        match self {
            Reason::Undeclared => "nothing gives the name a value",
            Reason::MaybePassed => "nothing here gives the name a value, but another file may",
            Reason::NotInThisFile => "Shopify gives the name only to some files and tags",
            Reason::FromOtherFile => "the value comes from the file that renders this one",
            Reason::ParameterType => "the `{% doc %}` doesn't say what the parameter holds",
            Reason::TextParameter => "the `{% doc %}` says `string`, which can also be a color",
            Reason::UnreadCode => "code that can't be read may set the name",
            Reason::SyntaxError => "the file has a syntax error",
            Reason::InlineSnippet => "it's inside a `{% snippet %}` tag",
            Reason::ComputedName => "the property's name is only known when the page is built",
            Reason::NoTypeInList => "Shopify's list doesn't say what it holds",
            Reason::Undocumented => "Shopify doesn't document whether the property exists",
            Reason::NoPropertiesInList => "Shopify's list doesn't say which properties it has",
            Reason::StoreDefinition => "metafields and metaobjects are defined in each store",
            Reason::DefinitionNotRead => "no definitions file covers these metafields",
            Reason::AppDefinition => "an app can hide its definitions, and no file covers them",
            Reason::NoDefinition | Reason::NotInReducedFile => "the metafield isn't defined",
            Reason::ConflictingDefinitions => "definitions files give the metafield two types",
            Reason::BuiltInName => {
                "`size`, `first` and `last` also work without a metafield of that name"
            }
            Reason::MetafieldType => "Shopify doesn't say what this type of metafield holds",
            Reason::MetaobjectField => "gate doesn't check the fields of metaobjects yet",
            Reason::AfterMissingProperty => "the property before it doesn't exist",
            Reason::NotAList => "it comes from a loop over something that isn't a list",
            Reason::SettingType => "Shopify doesn't say what this type of setting holds",
            Reason::Setting(text) => text,
            Reason::TooManyRounds => "the file has too many loops inside each other",
        }
    }
}

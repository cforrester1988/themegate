//! Why the type of something isn't known.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// Nothing gives the name a value, as far as gate can see.
    Undeclared,
    /// The same in a snippet or block, but a file that renders it can pass a value: one that
    /// isn't written yet, or that gate can't follow.
    MaybePassed,
    /// A Liquid template sets the name, and that's still there when its layout runs.
    MaybeSetInTemplate,
    /// Shopify gives the name to other files, or inside a tag, such as `forloop`. A snippet
    /// may still see it.
    NotInThisFile,
    /// The file gets the value from one that renders it, and its `{% doc %}` doesn't
    /// say what it is.
    FromOtherFile,
    /// The same, and one of those files passes something that isn't known there either.
    UnclearArgument,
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
    /// The same when the name is put together from written texts, but it can be too many.
    TooManyTexts,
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
    /// Two definitions files give the metafield, or the metaobject's field, different types.
    ConflictingDefinitions,
    /// `product.metafields.custom.size` is a metafield, or else the number of metafields.
    BuiltInName,
    /// It's read from the metafield itself, and only its `value` has it. The check on values
    /// reports that.
    OnlyOnValue,
    /// Shopify doesn't say exactly what a metafield of this type holds.
    MetafieldType,
    /// Nothing says which type of metaobject it is: a metafield's definition without a target,
    /// or a `{% doc %}` that only says `metaobject`.
    UnknownMetaobjectType,
    /// No definitions file covers this type of metaobject.
    MetaobjectNotRead,
    /// The same for a type of Shopify's own. Its definition isn't always among a store's.
    StandardMetaobject,
    /// The type isn't in a file that should have it. The check on metaobjects reports that,
    /// where the type is named.
    NoMetaobjectType,
    /// The type is defined without this field. The same check reports that.
    NoMetaobjectField,
    /// `metaobject` in a file that isn't a metaobject template or a section.
    MetaobjectOfPage,
    /// `metaobject` in a section that the theme editor can add to any template.
    SectionWithPresets,
    /// `metaobject` in a section that isn't only on templates of one type.
    SectionOnOtherPages,
    /// `metaobject` in a section that no file uses.
    UnusedSection,
    /// `metaobject` in a section that may be on a template with broken JSON, or used by code
    /// that Shopify's parser left as text.
    SectionInUnreadCode,
    /// `product.titel.size`: there is no `titel` to read from.
    AfterMissingProperty,
    /// A loop over something that isn't a list.
    NotAList,
    /// Shopify doesn't say what a setting of this type holds.
    SettingType,
    /// It isn't known which setting is read, for the reason in this text.
    Setting(&'static str),
    /// Shopify documents for theme blocks that a setting is also a variable, not for app blocks.
    AppBlockVariable,
    /// Loops in loops that would take too long to follow.
    TooManyRounds,
}

impl Reason {
    /// Whether only something from a metafield or metaobject can be unknown for this reason.
    pub fn is_about_definitions(self) -> bool {
        matches!(
            self,
            Reason::StoreDefinition
                | Reason::DefinitionNotRead
                | Reason::AppDefinition
                | Reason::NoDefinition
                | Reason::ConflictingDefinitions
                | Reason::BuiltInName
                | Reason::OnlyOnValue
                | Reason::MetafieldType
                | Reason::UnknownMetaobjectType
                | Reason::MetaobjectNotRead
                | Reason::StandardMetaobject
                | Reason::NoMetaobjectType
                | Reason::NoMetaobjectField
                | Reason::MetaobjectOfPage
                | Reason::SectionWithPresets
                | Reason::SectionOnOtherPages
                | Reason::UnusedSection
                | Reason::SectionInUnreadCode
        )
    }

    pub fn text(self) -> &'static str {
        match self {
            Reason::Undeclared => "nothing gives the name a value",
            Reason::MaybePassed => "nothing here gives the name a value, but another file may",
            Reason::MaybeSetInTemplate => "a template may have given the name another value",
            Reason::NotInThisFile => "Shopify gives the name only to some files and tags",
            Reason::FromOtherFile => "the value comes from the file that renders this one",
            Reason::UnclearArgument => "a file that renders this one passes something unknown",
            Reason::ParameterType => "the `{% doc %}` doesn't say what the parameter holds",
            Reason::TextParameter => "the `{% doc %}` says `string`, which can also be a color",
            Reason::UnreadCode => "code that can't be read may set the name",
            Reason::SyntaxError => "the file has a syntax error",
            Reason::InlineSnippet => "it's inside a `{% snippet %}` tag",
            Reason::ComputedName => "the property's name is only known when the page is built",
            Reason::TooManyTexts => "the property's name can be more texts than gate follows",
            Reason::NoTypeInList => "Shopify's list doesn't say what it holds",
            Reason::Undocumented => "Shopify doesn't document whether the property exists",
            Reason::NoPropertiesInList => "Shopify's list doesn't say which properties it has",
            Reason::StoreDefinition => "metafields and metaobjects are defined in each store",
            Reason::DefinitionNotRead => "no definitions file covers these metafields",
            Reason::AppDefinition => "an app can hide its definitions, and no file covers them",
            Reason::NoDefinition => "the metafield isn't defined",
            Reason::ConflictingDefinitions => "definitions files give it two types",
            Reason::BuiltInName => {
                "`size`, `first` and `last` also work without a metafield of that name"
            }
            Reason::OnlyOnValue => "only the metafield's `value` has the property",
            Reason::MetafieldType => "Shopify doesn't say what this type of metafield holds",
            Reason::UnknownMetaobjectType => "nothing says which type of metaobject it is",
            Reason::MetaobjectNotRead => "no definitions file covers this type of metaobject",
            Reason::StandardMetaobject => {
                "Shopify can leave out definitions of its own, and no file has this one"
            }
            Reason::NoMetaobjectType => "the metaobject's type isn't defined",
            Reason::NoMetaobjectField => "the metaobject's field isn't defined",
            Reason::MetaobjectOfPage => {
                "which type the page's metaobject has is only known in its template and sections"
            }
            Reason::SectionWithPresets => {
                "the section has presets, so it can be added to a template of another type"
            }
            Reason::SectionOnOtherPages => {
                "the section isn't only on templates of one type of metaobject"
            }
            Reason::UnusedSection => "no template uses the section",
            Reason::SectionInUnreadCode => "code that can't be read may use the section",
            Reason::AfterMissingProperty => "the property before it doesn't exist",
            Reason::NotAList => "it comes from a loop over something that isn't a list",
            Reason::SettingType => "Shopify doesn't say what this type of setting holds",
            Reason::Setting(text) => text,
            Reason::AppBlockVariable => {
                "Shopify doesn't say whether an app block's settings are also variables"
            }
            Reason::TooManyRounds => "the file has too many loops inside each other",
        }
    }
}

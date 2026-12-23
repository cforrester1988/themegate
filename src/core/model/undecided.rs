//! The reasons why it can't be decided which setting a piece of code reads.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Undecided {
    /// `settings[name]`
    ComputedName,
    /// `section.settings.x` in a snippet, or `block.settings.x` in a layout.
    OtherFile,
    /// `s.x`, where `s` can hold settings and something else, or `settings.x` in
    /// a snippet that gets its `settings` from the file that renders it.
    UnclearOwner,
    /// `block.settings.x` in a section that takes blocks from the `blocks` folder.
    SharedBlocks,
    /// `settings.checkout_x`, when the theme doesn't define it.
    CheckoutSetting,
    BrokenSchema,
    SyntaxError,
}

impl Undecided {
    pub fn text(self) -> &'static str {
        match self {
            Undecided::ComputedName => "the setting's name is only known when the page is built",
            Undecided::OtherFile => "the section or block is in another file",
            Undecided::UnclearOwner => "it isn't clear whose settings they are",
            Undecided::SharedBlocks => "the section accepts blocks from the blocks folder",
            Undecided::CheckoutSetting => "Shopify can add checkout settings by itself",
            Undecided::BrokenSchema => "the schema can't be read",
            Undecided::SyntaxError => "the code has a syntax error",
        }
    }
}

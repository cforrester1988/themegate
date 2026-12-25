//! What one file passes to a snippet that it renders, and what a snippet gets from all of them.

use crate::core::model::typing::known_names::Value;
use crate::core::model::typing::known_texts::Texts;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::Type;
use crate::core::report::Place;

/// `{% render %}` or `{% include %}`
#[derive(Clone, Debug)]
pub struct SnippetCall {
    pub snippet: String,
    pub arguments: Vec<PassedArgument>,
    /// Whether this file surely gets here with what it passes on from other files.
    pub is_sure: bool,
}

#[derive(Clone, Debug)]
pub struct PassedArgument {
    pub name: String,
    pub value: Value,
    /// Whether it has a value, whichever file renders this one.
    pub is_always_given: bool,
    pub place: Place,
}

/// What the files that render a snippet give one of its names.
#[derive(Clone, Debug, PartialEq)]
pub struct Passed {
    /// Everything that any of them passes, together.
    pub its_type: Type,
    pub texts: Texts,
    /// Whether some of them don't name it at all. Then the snippet has Shopify's own object of
    /// that name, if there is one. After `x: nil` it hasn't.
    pub is_left_out: bool,
    /// Whether all of them give it something that isn't `nil`. So this can be false though none
    /// of them leaves it out.
    pub is_always_given: bool,
    /// Whether at least one of them surely does. A snippet can render another one for a kind of
    /// thing that nothing passes to it yet.
    pub is_sure: bool,
    /// The argument to look at: the first that nobody can tell the type of, or else the first
    /// with a value.
    pub argument: Option<Place>,
}

impl Passed {
    /// Before any file has been looked at.
    pub fn nothing_yet() -> Passed {
        Passed {
            its_type: Type::Nothing,
            texts: Texts::none_yet(),
            is_left_out: false,
            is_always_given: false,
            is_sure: false,
            argument: None,
        }
    }

    pub fn unknown(reason: Reason) -> Passed {
        Passed {
            its_type: Type::Unknown(reason),
            texts: Texts::unknown(),
            ..Passed::nothing_yet()
        }
    }
}

//! `UnknownProperty` reports a property that a section, a block, `forloop`, a text, a
//! number, a boolean or a list doesn't have, such as `section.width`. Liquid gives no
//! error for it and prints nothing.

use crate::check::own_check::OwnCheck;
use crate::check::property_reads::Owners;
use crate::check::property_reads::look_at_reads;
use crate::core::report::Severity;

pub const CHECK: OwnCheck = OwnCheck {
    name: "UnknownProperty",
    severity: Severity::Warning,
    is_on_by_default: false,
    uses_types: true,
    looks_at: "property reads",
    run: |theme, _| look_at_reads(theme, Owners::WellKnown),
};

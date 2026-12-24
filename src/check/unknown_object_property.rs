//! `UnknownObjectProperty` reports a property that one of Shopify's other objects doesn't
//! have, such as `product.titel`. It's apart from `UnknownProperty` because Shopify's list
//! of these objects has gaps, so many of its reports are wrong.

use crate::check::own_check::OwnCheck;
use crate::check::property_reads::Owners;
use crate::check::property_reads::look_at_reads;
use crate::core::report::Severity;

pub const CHECK: OwnCheck = OwnCheck {
    name: "UnknownObjectProperty",
    severity: Severity::Warning,
    is_on_by_default: false,
    uses_types: true,
    looks_at: "reads from known objects",
    run: |theme, _| look_at_reads(theme, Owners::OtherObjects),
};

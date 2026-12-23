//! Every property that a theme reads, with its place in the code. This is where a check
//! that uses types starts.

use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::PropertyRead;
use crate::core::model::typing::follow::find_property_reads;
use crate::core::objects::list::ObjectList;
use crate::core::report::Place;

pub struct ThemeTypes {
    pub objects: ObjectList,
    pub reads: Vec<PlacedRead>,
}

pub struct PlacedRead {
    pub read: PropertyRead,
    /// The property's name.
    pub place: Place,
}

/// The property reads of one file.
pub fn find_placed_reads(context: &Context) -> Vec<PlacedRead> {
    let mut placed = Vec::new();
    for read in find_property_reads(context) {
        let span = read.key.span;
        placed.push(PlacedRead {
            read,
            place: context.file.source.place(span.start, span.end),
        });
    }
    placed
}

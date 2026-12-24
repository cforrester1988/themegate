//! Every property that a theme reads, with its place in the code. This is where a check
//! that uses types starts.

use crate::core::model::definitions::Definitions;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::PropertyRead;
use crate::core::model::typing::follow::find_property_reads;
use crate::core::objects::list::ObjectList;
use crate::core::report::Place;

/// What types are worked out from, besides the theme.
pub struct TypeSources {
    pub objects: ObjectList,
    pub definitions: Definitions,
}

pub struct ThemeTypes {
    pub objects: ObjectList,
    pub definitions: Definitions,
    pub reads: Vec<PlacedRead>,
    /// Those in the settings of JSON templates and section groups, where the theme editor
    /// connects a setting to a metafield.
    pub reads_in_json: Vec<PlacedRead>,
    /// JSON files that can't be opened, or that mention metafields and have broken JSON.
    pub unread_json: Vec<Place>,
}

impl ThemeTypes {
    /// Without any reads yet.
    pub fn new(sources: TypeSources) -> ThemeTypes {
        ThemeTypes {
            objects: sources.objects,
            definitions: sources.definitions,
            reads: Vec::new(),
            reads_in_json: Vec::new(),
            unread_json: Vec::new(),
        }
    }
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

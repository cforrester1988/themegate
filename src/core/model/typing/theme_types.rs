//! Every property that a theme reads, with its place in the code. This is where a check
//! that uses types starts.

use crate::core::model::definitions::Definitions;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::PropertyRead;
use crate::core::model::typing::follow::find_property_reads;
use crate::core::objects::list::ObjectList;
use crate::core::report::Place;
use crate::core::shopify::schema::NamedMetaobject;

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
    /// connects a setting to a metafield or the field of a metaobject.
    pub reads_in_json: Vec<PlacedRead>,
    pub unread_json: Vec<UnreadJson>,
    /// The types of metaobject that schemas and the names of templates have in them.
    pub named_metaobjects: Vec<NamedMetaobject>,
}

/// A JSON file that can't be opened, or that has broken JSON.
pub struct UnreadJson {
    pub place: Place,
    pub may_read_metafields: bool,
    pub may_read_metaobjects: bool,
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
            named_metaobjects: Vec::new(),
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

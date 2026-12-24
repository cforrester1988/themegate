//! What a theme does with values: every property that it reads, every comparison and every
//! loop, with its place in the code. This is where a check that uses types starts.

use crate::core::model::definitions::Definitions;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::follow::TypedComparison;
use crate::core::model::typing::follow::TypedOperand;
use crate::core::model::typing::follow::find_uses;
use crate::core::model::typing::property_reads::PropertyRead;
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
    pub comparisons: Vec<PlacedComparison>,
    pub loops: Vec<PlacedLoop>,
    /// The reads in the settings of JSON templates and section groups, where the theme editor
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
            comparisons: Vec::new(),
            loops: Vec::new(),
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

pub struct PlacedComparison {
    pub comparison: TypedComparison,
    pub left: Place,
    pub right: Place,
}

pub struct PlacedLoop {
    pub list: TypedOperand,
    pub place: Place,
}

/// What one file does with values.
#[derive(Default)]
pub struct PlacedUses {
    pub reads: Vec<PlacedRead>,
    pub comparisons: Vec<PlacedComparison>,
    pub loops: Vec<PlacedLoop>,
}

pub fn find_placed_uses(context: &Context) -> PlacedUses {
    let source = &context.file.source;
    let place_of = |typed: &TypedOperand| {
        let span = typed.operand.span;
        source.place(span.start, span.end)
    };
    let uses = find_uses(context);
    let mut placed = PlacedUses::default();
    for read in uses.reads {
        let span = read.key.span;
        placed.reads.push(PlacedRead {
            read,
            place: source.place(span.start, span.end),
        });
    }
    for comparison in uses.comparisons {
        placed.comparisons.push(PlacedComparison {
            left: place_of(&comparison.left),
            right: place_of(&comparison.right),
            comparison,
        });
    }
    for list in uses.loops {
        placed.loops.push(PlacedLoop {
            place: place_of(&list),
            list,
        });
    }
    placed
}

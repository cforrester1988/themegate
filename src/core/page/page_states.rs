//! The states of a page that gate tries beside the usual one, such as a product page with a
//! sold-out product. Each belongs to the one kind of page that it changes.

use std::collections::BTreeSet;

/// The page shows another object of the sample store than usual.
#[derive(Debug, PartialEq)]
pub struct PageState {
    /// Of its folder in the one for the HTML.
    pub name: &'static str,
    /// The kind of page, which is also the kind of the object and the name that files read it by.
    pub page_type: &'static str,
    pub handle: &'static str,
    /// Follows the place of a finding, as in `templates/product.json (main) with a sold-out
    /// product`.
    pub words: &'static str,
}

const STATES: [PageState; 7] = [
    PageState {
        page_type: "product",
        name: "sold-out",
        handle: "cotton-scarf",
        words: "with a sold-out product",
    },
    PageState {
        page_type: "product",
        name: "one-variant",
        handle: "clay-mug",
        words: "with a product that has one variant",
    },
    PageState {
        page_type: "product",
        name: "no-picture",
        handle: "paper-notebook",
        words: "with a product without a picture",
    },
    PageState {
        page_type: "collection",
        name: "empty-collection",
        handle: "coming-soon",
        words: "with an empty collection",
    },
    PageState {
        page_type: "cart",
        name: "empty-cart",
        handle: "empty",
        words: "with an empty cart",
    },
    PageState {
        page_type: "search",
        name: "no-results",
        handle: "no-results",
        words: "without results",
    },
    PageState {
        page_type: "search",
        name: "before-search",
        handle: "not-performed",
        words: "before a search",
    },
];

impl PageState {
    /// Whether the layout is rendered in this state too. Many headers show the cart. They rarely
    /// read the other objects, and a layout takes long.
    pub fn is_for_layout(&self) -> bool {
        self.page_type == "cart"
    }
}

/// The names of the objects that are another one in some state, such as `product`.
pub fn changed_objects() -> BTreeSet<&'static str> {
    STATES.iter().map(|state| state.page_type).collect()
}

/// The usual state, which is `None`, and the others of this kind of page.
pub fn states_of(page_type: &str) -> Vec<Option<&'static PageState>> {
    let others = STATES.iter().filter(|state| state.page_type == page_type);
    let mut states = vec![None];
    states.extend(others.map(Some));
    states
}

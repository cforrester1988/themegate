//! The states of a page that gate tries beside the usual one, such as a product page with a
//! sold-out product. Each belongs to the one kind of page that it changes.

use crate::core::engine::store::Store;

/// The page shows another object of the sample store than usual.
#[derive(Debug, PartialEq)]
pub struct PageState {
    /// Of its folder in the one for the HTML.
    pub name: &'static str,
    /// The kind of page, which is also the kind of the object and the name that files read it by.
    pub page_type: &'static str,
    /// Nothing for the cart, which is the usual one without its lines.
    pub handle: Option<&'static str>,
    /// Properties of the object with their values as JSON. The theme's own data can change them,
    /// and then the words would be wrong.
    is_true_when: &'static [(&'static str, &'static str)],
    /// Follows the place of a finding, as in `templates/product.json (main) with a sold-out
    /// product`.
    pub words: &'static str,
}

const STATES: [PageState; 7] = [
    PageState {
        page_type: "product",
        name: "sold-out",
        handle: Some("cotton-scarf"),
        is_true_when: &[("available", "false")],
        words: "with a sold-out product",
    },
    PageState {
        page_type: "product",
        name: "one-variant",
        handle: Some("clay-mug"),
        is_true_when: &[("has_only_default_variant", "true")],
        words: "with a product that has one variant",
    },
    PageState {
        page_type: "product",
        name: "no-picture",
        handle: Some("paper-notebook"),
        is_true_when: &[("media", "[]")],
        words: "with a product without a picture",
    },
    PageState {
        page_type: "collection",
        name: "empty-collection",
        handle: Some("coming-soon"),
        is_true_when: &[("products", "[]")],
        words: "with an empty collection",
    },
    PageState {
        page_type: "cart",
        name: "empty-cart",
        handle: None,
        is_true_when: &[],
        words: "with an empty cart",
    },
    PageState {
        page_type: "search",
        name: "no-results",
        handle: Some("no-results"),
        is_true_when: &[("performed", "true"), ("results", "[]")],
        words: "without results",
    },
    PageState {
        page_type: "search",
        name: "before-search",
        handle: Some("not-performed"),
        is_true_when: &[("performed", "false")],
        words: "before a search",
    },
];

impl PageState {
    pub fn is_true_in(&self, store: &Store) -> bool {
        let Some(handle) = self.handle else {
            return true;
        };
        self.is_true_when.iter().all(|(property, expected)| {
            let value = store.property(self.page_type, handle, property);
            value.is_some_and(|value| value.to_string().as_str() == *expected)
        })
    }
}

pub fn all_states() -> impl Iterator<Item = &'static PageState> {
    STATES.iter()
}

/// The usual state, which is `None`, and the others of this kind of page.
pub fn states_of(page_type: &str) -> Vec<Option<&'static PageState>> {
    let others = STATES.iter().filter(|state| state.page_type == page_type);
    let mut states = vec![None];
    states.extend(others.map(Some));
    states
}

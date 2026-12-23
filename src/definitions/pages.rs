//! Joins the saved pages of one list, and notices when one is missing.
//!
//! A page doesn't say which page came before it. So the next page is always asked for from the
//! last definition but one: it then starts with a definition the page before it also has, and
//! a gap shows.

use crate::core::error::Error;
use crate::definitions::saved_result::Connection;
use crate::definitions::saved_result::Node;

#[derive(Debug)]
pub enum Joined {
    Complete(Vec<Node>),
    /// The page after this cursor is missing. Without a cursor it's the first page.
    Missing {
        after: Option<String>,
    },
}

/// The pages can come in any order.
pub fn join(pages: &[Connection]) -> Result<Joined, Error> {
    let first = pages.iter().find(|page| !page.page_info.has_previous_page);
    let Some(mut page) = first else {
        return Ok(Joined::Missing { after: None });
    };

    let mut nodes: Vec<Node> = Vec::new();
    for edge in &page.edges {
        nodes.push(edge.node.clone());
    }
    // Each round adds one page, so more rounds than pages means they go in a circle.
    for _ in pages {
        if !page.page_info.has_next_page {
            return Ok(Joined::Complete(nodes));
        }
        let [.., before_last, last] = page.edges.as_slice() else {
            return Err(Error::new(
                "A page holds fewer than two definitions, so the next one can't be matched to it. \
                 Save the pages again with a pageSize of at least 2",
            ));
        };
        let next = pages.iter().find(|page| {
            let first = page.edges.first();
            page.page_info.has_previous_page
                && first.is_some_and(|edge| edge.node.id == last.node.id)
        });
        let Some(next) = next else {
            return Ok(Joined::Missing {
                after: Some(before_last.cursor.clone()),
            });
        };
        for edge in next.edges.iter().skip(1) {
            nodes.push(edge.node.clone());
        }
        page = next;
    }
    Err(Error::new(
        "The saved pages don't follow each other. Save them again, starting with the first",
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Definitions numbered from `first` to `last`, out of a list of 1 to 7.
    fn page(first: u32, last: u32) -> Connection {
        let mut edges = Vec::new();
        for number in first..=last {
            edges.push(json!({ "cursor": format!("after {number}"), "node": { "id": number.to_string() } }));
        }
        let info = json!({ "hasPreviousPage": first > 1, "hasNextPage": last < 7 });
        serde_json::from_value(json!({ "pageInfo": info, "edges": edges })).unwrap()
    }

    #[test]
    fn pages_in_any_order_become_one_list() {
        let pages = [page(5, 7), page(1, 3), page(1, 3), page(3, 5)];

        let Joined::Complete(nodes) = join(&pages).unwrap() else {
            panic!("not complete");
        };
        let ids: Vec<String> = nodes.into_iter().map(|node| node.id).collect();
        assert_eq!(ids, ["1", "2", "3", "4", "5", "6", "7"]);
    }

    #[test]
    fn a_missing_page_is_noticed_wherever_it_was() {
        let cases = [
            (vec![page(1, 3)], Some("after 2")),
            (vec![page(1, 3), page(5, 7)], Some("after 2")),
            (vec![page(1, 3), page(3, 5)], Some("after 4")),
            (vec![page(3, 5), page(5, 7)], None),
        ];
        for (pages, expected) in cases {
            let Joined::Missing { after } = join(&pages).unwrap() else {
                panic!("complete without the page after {expected:?}");
            };
            assert_eq!(after.as_deref(), expected);
        }
    }
}

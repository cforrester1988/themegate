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

/// The pages can come in any order, and the same page can come twice: every run of the query
/// repeats the first page of the lists that were already finished.
pub fn join(pages: &[Connection]) -> Result<Joined, Error> {
    let mut unused: Vec<Connection> = Vec::new();
    for page in pages {
        if !unused.contains(page) {
            unused.push(page.clone());
        }
    }

    let Some(mut current) = take_page(&mut unused, None)? else {
        return Ok(Joined::Missing { after: None });
    };
    let mut nodes: Vec<Node> = Vec::new();
    for edge in &current.edges {
        nodes.push(edge.node.clone());
    }
    while current.page_info.has_next_page {
        let [.., before_last, last] = current.edges.as_slice() else {
            return Err(Error::new(
                "A page holds fewer than two definitions, so the next one can't be matched to it. \
                 Save the pages again with a pageSize of at least 2",
            ));
        };
        let Some(next) = take_page(&mut unused, Some(&last.node.id))? else {
            return Ok(Joined::Missing {
                after: Some(before_last.cursor.clone()),
            });
        };
        // Both pages have this definition, so it can only differ if it changed in between.
        if next.edges[0].node != last.node {
            return Err(mixed_results());
        }
        for edge in next.edges.iter().skip(1) {
            nodes.push(edge.node.clone());
        }
        current = next;
    }

    // A page that fits nowhere comes from another time, and so might the ones that did fit.
    if !unused.is_empty() {
        return Err(mixed_results());
    }
    Ok(Joined::Complete(nodes))
}

/// Takes out the page that starts with this definition or, without one, the first page.
/// Two different pages for one place are an older and a newer result, and nothing says which.
fn take_page(
    unused: &mut Vec<Connection>,
    starts_with: Option<&str>,
) -> Result<Option<Connection>, Error> {
    let mut found = None;
    for (index, page) in unused.iter().enumerate() {
        let first_id = page.edges.first().map(|edge| edge.node.id.as_str());
        let fits = match starts_with {
            Some(id) => page.page_info.has_previous_page && first_id == Some(id),
            None => !page.page_info.has_previous_page,
        };
        if fits && found.is_some() {
            return Err(mixed_results());
        }
        if fits {
            found = Some(index);
        }
    }
    Ok(found.map(|index| unused.remove(index)))
}

fn mixed_results() -> Error {
    Error::new(
        "The files hold results from different times or page sizes, which don't fit together. \
         Delete the old results and save them again, starting with the first page and with the \
         same pageSize for every page",
    )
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

    /// The same page after its last definition was replaced in the store.
    fn changed(mut page: Connection) -> Connection {
        page.edges.last_mut().unwrap().node.id = "8".to_string();
        page
    }

    /// The same page after its first definition got another key. Its ID stays the same.
    fn edited_first(mut page: Connection) -> Connection {
        page.edges[0].node.details = json!({ "key": "renamed" });
        page
    }

    #[test]
    fn results_from_different_times_are_refused_in_any_order() {
        let cases = [
            // Two complete results.
            vec![page(1, 7), changed(page(1, 7))],
            // An old and a new second page.
            vec![page(1, 4), page(4, 7), changed(page(4, 7))],
            // An old page that nothing leads to.
            vec![page(1, 7), page(3, 7)],
            // The definition both pages have was edited between them.
            vec![page(1, 4), edited_first(page(4, 7))],
        ];
        for mut pages in cases {
            for _ in 0..2 {
                let message = join(&pages).unwrap_err().to_string();
                assert!(message.contains("Delete the old results"), "{message}");
                pages.reverse();
            }
        }
    }
}

//! Renders a real theme in every state twice: as `gate render` does it, and with the parts that it
//! leaves out because the state can't change them. Those have to be the same as usual.

use std::collections::BTreeMap;
use std::path::Path;

use super::{PageChoice, ThemePages, read_pages};
use crate::core::engine::Rendered;
use crate::core::engine::store::sample::sample_store;
use crate::core::engine::tests::engine;
use crate::core::engine::unknown_tests::reference_list;

type Place = (Option<&'static str>, Option<String>, String);

fn read_theme(skips_unchanged: bool) -> ThemePages {
    let themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let list = reference_list();
    let store = sample_store(&list).unwrap();
    let wanted = PageChoice {
        language: "en",
        states: true,
        skips_unchanged,
        strict_names: true,
    };
    let list_folder = themes.join("theme-liquid-docs/data");
    read_pages(&themes.join("dawn"), &list_folder, &list, store, &wanted)
        .map_err(|problem| problem.message)
        .unwrap()
}

/// The state, the page and the place there.
fn places(pages: &ThemePages) -> Vec<Place> {
    let parts = pages.parts.iter();
    let place = parts.map(|part| {
        let state = part.state.map(|state| state.name);
        (state, part.page.clone(), part.written_in())
    });
    place.collect()
}

#[test]
fn what_a_state_leaves_out_is_the_same_as_usual() {
    let rendered_places = places(&read_theme(true));
    let pages = read_theme(false);
    let renders: Vec<_> = pages.parts.iter().map(|part| part.render.clone()).collect();
    let results = engine().render_side_by_side(&pages.shared, &renders, 4);
    let results: Vec<Rendered> = results.unwrap().into_iter().map(Result::unwrap).collect();
    let all: BTreeMap<Place, (usize, &Rendered)> = places(&pages)
        .into_iter()
        .zip(results.iter().enumerate())
        .collect();

    let mut left_out = 0;
    for (place, (index, in_state)) in &all {
        if rendered_places.contains(place) {
            continue;
        }
        left_out += 1;
        let (_, page, name) = place;
        let usual_place = (None, page.clone(), name.clone());
        let (usual_index, usual) = &all[&usual_place];
        assert_eq!(in_state.text, usual.text, "{place:?}");
        assert_eq!(in_state.errors, usual.errors, "{place:?}");
        assert_eq!(in_state.layout_tags, usual.layout_tags, "{place:?}");
        let asked_for = |index: usize| {
            let asked_by = pages.parts[index].asked_by.as_ref()?;
            results[asked_by.part].asked_for.get(&asked_by.file)
        };
        assert_eq!(asked_for(*index), asked_for(*usual_index), "{place:?}");
    }
    assert!(left_out > 0);
}

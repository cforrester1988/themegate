//! Works out which names a file gets from outside: from the files that render
//! it, and through `{% include %}`. Their values aren't known.

use std::collections::BTreeSet;

use crate::core::shopify::liquid_file::Call;
use crate::core::shopify::liquid_file::LiquidFile;

/// For each file, in the same order, the names that something else can set.
pub fn find_given_names(files: &[LiquidFile]) -> Vec<BTreeSet<String>> {
    let mut given: Vec<BTreeSet<String>> = files
        .iter()
        .map(|file| file.parameters.iter().cloned().collect())
        .collect();
    let mut includes = Vec::new();
    for (caller, file) in files.iter().enumerate() {
        for call in &file.calls {
            for target in targets_of(call, files) {
                given[target].extend(call.arguments.iter().cloned());
                if call.shares_names {
                    includes.push((caller, target));
                }
            }
        }
    }
    share_through_includes(files, &includes, &mut given);
    given
}

/// The files that a call can render. That's one, unless its name isn't known.
fn targets_of(call: &Call, files: &[LiquidFile]) -> Vec<usize> {
    let matches = |file: &LiquidFile| {
        file.kind == call.kind && call.name.as_ref().is_none_or(|name| *name == file.name)
    };
    (0..files.len())
        .filter(|index| matches(&files[*index]))
        .collect()
}

/// An included snippet sees the names of the file that includes it, and sets
/// names there. `includes` holds pairs of such a file and its snippet.
fn share_through_includes(
    files: &[LiquidFile],
    includes: &[(usize, usize)],
    given: &mut [BTreeSet<String>],
) {
    // What each file sets, by itself or through the snippets it includes.
    let mut set_by: Vec<BTreeSet<String>> = files.iter().map(names_it_sets).collect();
    // A snippet can include another one, so this goes on until nothing is added.
    // First from the snippets to the files that include them.
    let mut changed = true;
    while changed {
        changed = false;
        for (caller, snippet) in includes {
            let names = set_by[*snippet].clone();
            changed |= add_all(&mut set_by[*caller], &names);
            add_all(&mut given[*caller], &names);
        }
    }
    // Then from those files to the snippets.
    changed = true;
    while changed {
        changed = false;
        for (caller, snippet) in includes {
            let names: BTreeSet<String> = given[*caller].union(&set_by[*caller]).cloned().collect();
            changed |= add_all(&mut given[*snippet], &names);
        }
    }
}

fn names_it_sets(file: &LiquidFile) -> BTreeSet<String> {
    file.assignments
        .iter()
        .map(|assignment| assignment.name.clone())
        .collect()
}

/// Whether any of the names was new.
fn add_all(names: &mut BTreeSet<String>, more: &BTreeSet<String>) -> bool {
    let before = names.len();
    names.extend(more.iter().cloned());
    names.len() > before
}

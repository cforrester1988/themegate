# What Shopify offers in Rust, and what is worth copying

Checked and measured on 2026-12-23. Probes: `../prototype/native-check/`, `impact.rs`, `fail.rs`, `ls.mjs`. theme-tools `2c67a54`, `theme-check` 0.2.0 from crates.io, Horizon `4a79bff`, Dawn `ff017e5`.

## What Shopify publishes
- source: https://crates.io (the `shopify-cargo` account) and https://github.com/Shopify, Rust repositories

| Offering | Use here |
| --- | --- |
| `liquid-parser`, `liquid-ast` | Yes: parsing, exact positions, `{% doc %}` parameters |
| `theme-check`: every check, safe fixes, config files, in-memory files, cancelling | Yes: run it, and add our checks to it |
| The theme graph inside `theme-check` | Not yet: marked internal, and see "What a change affects" |
| `shopify_function`, `function-runner`, the Function Wasm API | Only for Shopify Functions. No Function source was found in the local projects. |
| `bluejay` (GraphQL) | No. It suits an app written in Rust. |
| `rubydex`, `cypher-parser`, `toml-patch`, cache and Wasm tools | No |

Not published in Rust: the renderer and its Liquid engine, the formatter, the language server, and the code that tracks types.

## Measured: running Theme Check as a library

| | Time | Memory |
| --- | --- | --- |
| `shopify theme check`, large customised theme | 10.2 to 11.2 s | 630 to 760 MB |
| Rust library plus our settings check, same theme | 0.74 s | 95 MB |
| Same, Horizon | 0.67 s | 87 MB |
| Same, Dawn | 0.44 s | 76 MB |

- On the large theme the CLI and the library gave the same 52 findings: same file, lines, check and message.
- Our settings check runs as one of Shopify's own checks in about 25 dense lines. It found the same 22 in Horizon and 4 in Dawn as the first probe.
- It uses only the crate's public functions: `check` for Shopify's checks with the theme's own config, then a `Checker` for ours.
- `{% # theme-check-disable UndefinedSetting %}` silences it, with no code of our own.

## Limits of the library
- **A check that crashes looks like a clean result.** Tested: a check that always fails returned an empty report. The crate collects those errors internally and drops them. Our checks can count their own failures; Shopify's can't be seen from outside (issue 1367 is open for the same thing).
- Our checks can report but can't offer fixes, read another file's schema, or check JSON files. Those functions are private. A second pass over the files covers what the settings check needs.
- `Checker` ignores `.theme-check.yml`, so Shopify's checks must go through `check`. On Dawn, using `Checker` for everything gave 35,037 findings instead of 27.
- It downloads Shopify's object list on first use and caches it. A copy can be passed in through `Checker`, but not through `check`, which is the one that reads the theme's config. Behaviour with no network wasn't tested.

## Existing tools: copy, call or leave

| Tool | Decision | Why |
| --- | --- | --- |
| Shopify CLI's `theme check` | Call the library | About 14 times faster, a seventh of the memory, same findings |
| Type tracking in Shopify's language server | **Copy** | 1,174 lines of TypeScript with 34 tests, MIT. No Rust version exists, and it is what the property check lacks. |
| Renaming a setting everywhere | **Write** | Shopify's editor renames variables and HTML tags, not settings. 26 leftovers in Horizon and Dawn show what a missed rename leaves. |
| Language server | Leave | 15,269 lines. Measured on Horizon: 2.2 s to the first findings, 0.2 s after each edit, 365 MB. Fast enough. |
| Formatter | Leave | 4,815 lines on top of Prettier. `lq` has already ported it. |
| TypeScript compiler | Leave | Version 7 is native: 0.35 s against 3.8 s on one theme's JavaScript. It also reported 155 errors that version 6 doesn't, so it isn't a drop-in change. |
| `theme dev`, `push`, `pull` | Leave | They wait on Shopify's servers and hold logins |
| Bundling, settings merges | Leave | Maintained tools exist and speed isn't their problem |

## What a change affects: tried, not useful enough
Following Shopify's theme graph backwards from a file took 0.11 s on Horizon. The answer was nearly always "everything": `quantity-selector`, rendered by three files, reached 27 sections and all 12 templates, because sections accept any block. It could help on older themes. Not a module.

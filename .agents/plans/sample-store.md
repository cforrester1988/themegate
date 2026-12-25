# States, languages and custom data (roadmap 25)

Status: in progress
Repository: themegate · Branch: `feature/sample-store` from `main`
Verified against: the plans it builds on, `docs/definitions.md` and the counts on the reference themes, 2026-12-23
Specs: rendering.md (RN6 to RN10), checks.md (DF1 to DF6)
Integrate: automatically, once the checks and review pass

## Goal
Themes break on the products nobody tried: the sold-out one, the one without a picture, the French page. And a theme built on metafields shows little with a store that has none. This renders those as well. It fails if the extra states make a run too slow to use, or if made-up custom data is taken for a store's real content.

## Requirements
- R1 Product states: sold out, one variant, on sale, no picture, a video, no description, and a long name with an accent, quotes and an ampersand. The usual collection holds one product of each, so that product cards meet them all in one render.
- R2 Page states: a product template is also rendered with the sold-out product, the one with one variant and the one without a picture; a collection and the cart also empty; search also without results and before a search.
- R3 Languages: `--language <code>` renders one language of the theme. By default a run uses the languages listed in the theme's own data, otherwise only the default one.
- R4 Custom data from definitions: when the project has a definitions file, metafields and metaobjects get values made from their type, choices and limits, and a reference points to a sample object of the right type. What the file didn't read is unknown.
- R5 A theme's own data (RN8), which `gate render --watch` watches too: files in `tests/store/` add objects or replace sample ones by handle, only in the properties they name. A misspelled property, or a reference to something that doesn't exist, is an error with file and line, and the run ends with code 2.
- R6 A finding names the state and language it was found in. The same finding in the usual state isn't repeated for the others.
- R7 The documentation shows how to add a product with metafields, and says that made-up values prove nothing about a store.

## Acceptance criteria
- [ ] A1 States (R1, R2, R6): a mistake that only a sold-out product shows, one in the empty cart and one that every state shows are reported once each, with the state. Shown by: tests.
- [ ] A2 Languages (R3): a key missing in French is found with `--language fr`, and in a default run once the theme's data lists French. Shown by: tests.
- [ ] A3 Definitions (R4): a value of each type in `docs/definitions.md`, a choice, a list and a reference to a metaobject. An owner that wasn't read stays unknown, and one that was read and is empty prints nothing. Shown by: tests.
- [ ] A4 Own data (R5): a product added, one property replaced, a misspelled property and a missing reference. Shown by: tests.
- [ ] A5 Use (R4): on the private theme, the share of output tags with a known value goes up, and the largest causes of the rest are listed. Shown by: both figures in the local log.
- [ ] A6 Speed: the limits of [page-rendering](page-rendering.done.md) hold with all states. If they don't, R2's extra states run only with `--states`. Shown by: timed runs.
- [ ] A7 Documentation (R7): its examples run. Shown by: a test.

## Out of scope
- Values saved from a real store (P3).
- Customers who are logged in, orders, markets, B2B prices and subscriptions.

## Decisions
D29, D30, D35 from the decisions log.
- P1 States belong to the kind of page they change. Every section in every state and language would be more than ten times the work for nearly the same findings.
- P2 The sample store stays small, as a rough target under 100 KB, and has no pictures. A picture is only an address and a size.
- P3 No real products from a store for now. Made-up ones can hold every state on purpose, need no login and don't go stale, and R5 lets anyone write down the odd real one. The price is that surprises in real descriptions wait for Shopify's preview. If use shows a mistake that only real content reveals, a branch of its own could read what `shopify theme console --script-file --url --json` saves. Nobody here has tried that command, and it needs a login. Decided by the orchestrator, unattended.

## Open decisions
None.

## Boundaries
No store is contacted. Results from the private theme stay in the local log.

## Checks
- The project's check command and the reference-theme test pass.

## Steps
1. Product and page states (R1, R2, R6, A1, A6).
2. Languages and a theme's own data (R3, R5, A2, A4).
3. Values from definitions (R4, A3, A5), then the documentation (R7, A7).

## Progress
Steps 1 and 2 are done (A1, A2, A4, A6). Step 3, the definitions, is next.

Step 1:
- A1: `tests/render_states.rs`. R1: `the_usual_collection_has_a_product_in_each_state` in `src/core/engine/sample_tests.rs`.
- The sample store has 8 products, an empty collection, an empty cart and two more searches, 75 KB in all.
- Properties beside `$handle` change a copy of that object (`src/core/engine/store/copies.rs`). R5 and theme-tests can use the same.
- States are in `src/core/page/page_states.rs`. Only sections whose code can read the changed object are rendered again (`object_use.rs`), and the layout only for the empty cart.
- Findings name the state, and `--output` has a folder `states`. The documentation describes both.

Step 2:
- A2 and A4: `tests/render_states.rs`.
- One function lists the files in `tests/store/`, for watching: `list_data_files` in `src/core/engine/store/own_data.rs`. A mistake in one is the problem `bad-data` with code 2.
- An own object with a handle that the sample store has keeps the properties that the file doesn't name. A property is replaced as a whole.
- The theme's data lists languages as `globals.shop.published_locales`. The first one is rendered in all states, the others only in the usual one, each as the only language of a shop, so its addresses need no guess.

A6 on the private theme, medians of 7 runs in turns with main's build, at nice 10 and a load of 1.5 to 3: 9.4 seconds for the whole theme (7.6 before; the slowest run took 10.7), 0.8 for one section (0.8 before), and 0.7 for `gate check` (0.7 before). So `--states` isn't needed, but there's little room left. A second language in the theme's data adds a whole run in the usual state.

One and four engines give the same bytes on Horizon, Dawn and the private theme. None has a finding, in the default language or in French.

## Review
Reviewed at 86db331: findings N1 to N18.
- Done, with tests: N1 to N3. Every state now renders each section and layout that it can change or bring to the page, also for products, collections and searches (`changed_names.rs`, `object_use.rs`). `skipped_tests.rs` renders all of Dawn without leaving anything out and compares. It also passed on Horizon and the private theme.
- Whole private theme since then: 9.1 to 10.4 seconds in 4 runs, against 7.0 to 8.0 for main. The final median decides whether N2 stays or is named in `leftOut` instead.
- `scripts/check.py` hasn't run on this yet. The last full test run had one failure, an expectation in `whole_page_tests.rs`, which passes since.
- Not started: N4 to N17. N18 stays as it is.

Next: N4, worked out after the theme's data is merged in, where leaving a property out makes it unknown. Then N6, N5, the small ones, RN6, RN8 and RN11, and docs/render.md, which still describes the states as before N1 to N3.

## References
- [research/corpus/pages.md](../../research/corpus/pages.md) for `theme console`, and for how much of the private theme depends on custom data.
- The definitions reader exists since [definition-sources](definition-sources.done.md). A definitions file has to be made for the private theme first, which needs the user.

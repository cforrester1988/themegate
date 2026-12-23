# Type tracking (roadmap 7)

Status: ready
Repository: themegate · Branch: `feature/type-tracking` from `main`
Verified against: `Shopify/theme-tools` at `2c67a54`, `packages/theme-language-server-common/src/TypeSystem.ts` (1,174 lines) and `TypeSystem.spec.ts` (44 tests), read 2026-12-23
Specs: checks.md (CK12 to CK15), architecture.md (AR4)
Integrate: automatically, once the checks and review pass

## Goal
The core can say what type a name has at a given place in a Liquid file: that `item` in `for item in cart.items` is a line item. Every check in this stage and the test module depend on it. Shopify already solved this in TypeScript, so it's copied with its tests rather than invented.

## Requirements
- R1 Port: the behaviour of Shopify's type system, through assignments, captures, loops, filters, `{% doc %}` parameters, settings and page objects. One wanted difference: after an `if`, every type a branch may have given is kept, where Shopify's takes the last assignment in the file.
- R2 Its tests: every one of Shopify's tests is ported and passes, or is listed with the reason it doesn't apply.
- R3 Three answers: "has no such property" and "not known" are separate (CK13), with a reason for each unknown.
- R4 Settings are typed by their schema's `type`, through the model from undefined-settings.
- R5 Corrections file as CK14, with the gaps found in the research as its first entries.
- R6 Coverage: the core counts how many property reads could be decided, how many couldn't and why. No option or output is added yet.
- R8 Readable: the code rules hold without exceptions for ported code.
- R7 Notice: ported files name their source and commit, and Shopify's licence is in `THIRD-PARTY-NOTICES`.

## Acceptance criteria
- [ ] A1 Ported tests (R1, R2): 44 accounted for, by name. Shown by: the test run and the list.
- [ ] A2 No default hides an unknown (R3): an undeclared variable, a dynamic key, an untyped entry in Shopify's list and a missing property each give a different answer. Shown by: tests.
- [ ] A3 Order matters (R1): a name assigned twice has the right type before, between and after, and a loop variable is unknown after its loop. Shown by: tests.
- [ ] A4 Several possible types (R1): a name assigned a product in one branch of an `if` and a collection in the other keeps both. Shown by: a test.
- [ ] A5 Corrections shrink (R5): an entry that Shopify's list already has fails a test. Shown by: adding one and seeing it fail.
- [ ] A6 Coverage (R6): at least 60% of property reads on Horizon and Dawn. Shown by: a test that prints the figures, recorded in Progress.
- [ ] A7 No change for users (R1): the findings on the reference themes are the same as before. Shown by: the reference-theme test.
- [ ] A8 Speed: the overview's limits hold with every file typed. Shown by: timed runs.
- [ ] A10 Reading (R8): the review's two-sentence description exists for every ported file, and nothing in it had to be read twice. Shown by: the review.
- [ ] A9 Settings and notice (R4, R7): an image setting is an image, a product setting a product and a checkbox a boolean, and each ported file names its source. Shown by: tests, and a search.

## Out of scope
- Reporting anything about a property: the next item.
- Metafields, which come with their own item.
- Following a value from the file that renders a snippet into the snippet: [following-values](following-values.md). Shopify's code doesn't either.
- Completion or an editor server.

## Decisions
D6, D7, D26 from the decisions log.
- P1 The behaviour is copied, not the layout. It's ordinary Rust in several files, one per job (Shopify's lists, assignments, loops, filters, settings), under the project's code rules. Each function names the TypeScript one it comes from, and Shopify's tests are the contract. The price is that a later change of theirs can't be copied line by line.
- P2 The 60% in A6 is a floor against a broken port: the throwaway probe reached 68% and 73% with much simpler tracking.

## Open decisions
None.

## Boundaries
None beyond the repository's own.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Types, Shopify's object and filter lists and the corrections file (R3, R5, A2, A5).
2. The tests first, all marked as expected failures, then the port until each passes and is unmarked (R1, R2, R7, A1, A3, A4).
3. Settings and coverage, then the reference themes (R4, R6, R8, A6 to A10).

If step 2 isn't done in one session, merge what passes: nothing uses it yet, and the marked tests show what's left.

## Progress
Not started.

## Review
Not reviewed.

## References
- The TypeScript code changes the shared object list while it runs, and warns about that itself. Don't copy that part.
- To confirm in step 1: filters that keep a list's items, such as `sort_natural`, lose their type in Shopify's code; `metaobjects.<type>[handle]` isn't seen as an entry; and `{% doc %}` types come from a list without `cart`, so that parameter stays untyped.
- Gaps found so far: `line_item.index`, `variant.instructions`, `store_availability.available_without_transfer`, `search.products_count`. 43 of the 902 properties in Shopify's list have no single type.

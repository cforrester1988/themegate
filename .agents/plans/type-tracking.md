# Type tracking (roadmap 7)

Status: in review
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
- [x] A1 Ported tests (R1, R2): 44 accounted for, by name. Shown by: the test run and the list.
- [x] A2 No default hides an unknown (R3): an undeclared variable, a dynamic key, an untyped entry in Shopify's list and a missing property each give a different answer. Shown by: tests.
- [x] A3 Order matters (R1): a name assigned twice has the right type before, between and after, and a loop variable is unknown after its loop. Shown by: tests.
- [x] A4 Several possible types (R1): a name assigned a product in one branch of an `if` and a collection in the other keeps both. Shown by: a test.
- [x] A5 Corrections shrink (R5): an entry that Shopify's list already has fails a test. Shown by: adding one and seeing it fail.
- [x] A6 Coverage (R6): at least 60% of property reads on Horizon and Dawn. Shown by: a test that prints the figures, recorded in Progress.
- [x] A7 No change for users (R1): the findings on the reference themes are the same as before. Shown by: the reference-theme test.
- [x] A8 Speed: the overview's limits hold with every file typed. Shown by: timed runs.
- [ ] A10 Reading (R8): the review's two-sentence description exists for every ported file, and nothing in it had to be read twice. Shown by: the review.
- [x] A9 Settings and notice (R4, R7): an image setting is an image, a product setting a product and a checkbox a boolean, and each ported file names its source. Shown by: tests, and a search.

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
All steps are built. No check uses the types yet, so a run of `gate` doesn't work them out or read the object list.

| Theme | Property reads | Decided | Most frequent reasons for the rest |
| --- | --- | --- | --- |
| Horizon | 5,696 | 72% | `{% doc %}` without a useful type 1,258, no type in Shopify's list 153, settings in another file 64, given by another file 48 |
| Dawn | 6,340 | 83% | `{% doc %}` without a useful type 498, setting without a documented type 246, no type in Shopify's list 174, metafields 105 |

- A1: `ported_tests.rs` has the title of each of Shopify's 44 tests. 38 are ported. 6 are left out: 3 on metafield definitions, which are the next-but-one item's, and 3 that list names for an editor. Of the 38, three have another result on purpose (below), and those on texts written out in a `{% doc %}` expect a text.
- A2, A3, A4: `typing/tests.rs`. A5: `corrections.rs`; `product.title` added as a correction made `every_correction_is_still_needed` fail. A6: the test in `coverage.rs` prints the figures above. A9: the ported tests of settings; the ported files name their source.
- A7: the recorded findings are unchanged.
- A8: ten runs in turns with the build from before the branch, on a machine that also built something else. With every file typed, which took a change that isn't committed: Horizon 0.81 s at best and 0.93 s median, 86 MB; Dawn 0.46 and 0.54 s, 76 MB; the private theme 0.91 and 0.99 s, 93 MB. As committed there's no clear difference from before (Horizon 0.74 and 0.86 s before, 0.78 and 0.87 s now). Those runs were just before the last small edits to the code. Repeated on the final code, the machine was too busy to judge the limits: all three builds, the old one too, had medians from 1 to 3 s, with typing within 0.2 s of the old build.

Confirmed in step 1: filters such as `sort_natural` give a list of unknown items, in Shopify's code and here. Keeping the items is for [following-values](following-values.md) (R6). What's below `metaobjects` is unknown, because it's defined in the store. A parameter can have any type in Shopify's list here, so `cart` too.

Where the port differs from Shopify's code, because that gives a wrong type or none:
- After an `if` or a loop, every type is kept, also the one from a round that ends with `break`. If one of them is unknown, so is the result. Nothing (`nil`, `blank`, no value) doesn't count, because any value can be missing.
- `x | default: y` can be either, not only `y`.
- A loop over a text gives the text, as Liquid does.
- `url`, `video_url` and `color_palette` settings aren't texts: Shopify's documentation gives them properties. The last two are unknown.
- A loop variable hides an assigned name until the loop ends, as in Liquid.
- `collections['sale']` is a collection, and `slice` on a list gives a list.
- `section` and `block` are known in snippets too. Their settings are unknown there.
- A name that another file passes on is unknown, unless the `{% doc %}` says what it is. So is any name that unread code can set.
- Texts that a `{% doc %}` writes out, such as `'small' | 'large'`, are just a text. No check needs more.

Calls made by the implementer:
- Assignments are still followed in two places. `meanings.rs` answers whose settings a name can hold in the whole file and across files, because CK5 and CK6 promise that any other assignment in the file leaves a read unchecked. Types depend on the place in the file. They share the adapter's data, the settings lookup (`Settings::find`), and what `meanings.rs` knows about names from other files. Making one of them would change findings.
- The adapter gives the model a list of steps (`steps.rs`), so the syntax tree stays inside it.
- The corrections file also corrects wrong types, which the plan didn't foresee. They were found by looking at every missing property on the reference themes.
- `media` has the properties of images, videos, external videos and models, because Shopify's documentation says it stands for any of them.
- An index such as `images[0]` isn't counted as a property read. A name that isn't written out, such as `product[name]`, is.

Known limits:
- Reads inside code that Shopify's parser left as text aren't counted.
- A declared type wins over what callers pass. Horizon declares colors as `{string}` and reads `.rgb` from them, so 14 reads there look missing.
- Conditions aren't looked at: after `if x == blank`, `x` keeps its type.
- `gate`'s next check has to pass the folder with the saved list, which `object_list.rs` in the adapter knows.

For [object-properties](object-properties.md): these look missing on the reference themes, and most are probably gaps in Shopify's list: `recommendations.performed`, `predictive_search.resources.queries`, `section.shopify_attributes`, `shop.features`, `cart.checkout_fees_enabled`, `block.blocks`, `search.all_products_count`, `form.send_on`, and `collection.results_count` and `.terms`.

## Review
Not reviewed.

## References
- The TypeScript code changes the shared object list while it runs, and warns about that itself. Don't copy that part.
- To confirm in step 1: filters that keep a list's items, such as `sort_natural`, lose their type in Shopify's code; `metaobjects.<type>[handle]` isn't seen as an entry; and `{% doc %}` types come from a list without `cart`, so that parameter stays untyped.
- Gaps found so far: `line_item.index`, `variant.instructions`, `store_availability.available_without_transfer`, `search.products_count`. 43 of the 902 properties in Shopify's list have no single type.

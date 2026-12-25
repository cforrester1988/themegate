# Type tracking (roadmap 7)

Status: done, merged in bf5f20a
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
- [x] A10 Reading (R8): the review's two-sentence description exists for every ported file, and nothing in it had to be read twice. Shown by: the review.
- [x] A9 Settings and notice (R4, R7): an image setting is an image, a product setting a product and a checkbox a boolean, and each ported file names its source. Shown by: tests, and a search.

## Out of scope
- Reporting anything about a property: the next item.
- Metafields, which come with their own item.
- Following a value from the file that renders a snippet into the snippet: [following-values](following-values.done.md). Shopify's code doesn't either.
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
| Horizon | 5,707 | 71% | `{% doc %}` without a useful type 1,263, no type in Shopify's list 158, given by another file 132, settings in another file 32 |
| Dawn | 6,347 | 82% | `{% doc %}` without a useful type 498, setting without a documented type 247, no type in Shopify's list 180, metafields 105 |

- A1: `ported_tests.rs` has the title of each of Shopify's 44 tests. 38 are ported. 6 are left out: 3 on metafield definitions, which are the next-but-one item's, and 3 that list names for an editor. Of the 38, four have another result on purpose (below; the fourth is `locale`: Shopify's test makes up an object of that name, and the real list has a text), and those on texts written out in a `{% doc %}` expect a text.
- A2, A3, A4: `typing/tests.rs`. A5: `corrections.rs`; `product.title` added as a correction made `every_correction_is_still_needed` fail. A6: the test in `coverage.rs` prints the figures above. A9: the ported tests of settings; the ported files name their source.
- A7: the recorded findings are unchanged.
- A8: ten runs in turns with the build from before the branch, best and median, on the final code. With every file typed, which took a change that isn't committed: Horizon 0.78 and 0.83 s, 86 MB; Dawn 0.47 and 0.52 s, 75 MB; the private theme 0.99 and 1.14 s, 92 MB. Before the branch: 0.68 and 0.76 s, 0.40 and 0.45 s, 0.80 and 0.86 s. As committed it's 0.01 to 0.04 s slower than before. Other work ran on the machine during the last theme.

Confirmed in step 1: filters such as `sort_natural` give a list of unknown items, in Shopify's code and here. Keeping the items is for [following-values](following-values.done.md) (R6). What's below `metaobjects` is unknown, because it's defined in the store. A parameter can have any type in Shopify's list here, so `cart` too.

Where the port differs from Shopify's code, because that gives a wrong type or none:
- After an `if` or a loop, every type is kept, also the one from a round that ends with `break`. If one of them is unknown, so is the result. Nothing (`nil`, `blank`, no value) doesn't count, because any value can be missing.
- `x | default: y` can be either, not only `y`.
- A filter without a type in Shopify's list gives an unknown, not a text.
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
- An index such as `images[0]` isn't counted as a property read. A name that isn't written out, such as `product[name]`, is, unless it's read from a list. Reads from nothing (`nil`) aren't counted, because there's nothing to decide.
- A name that Shopify gives only to other files or inside a tag, such as `predictive_search` in a snippet, has a reason of its own. Unlike a name that nothing sets, it makes the result of an `if` unknown.
- A parameter declared as `{block}` or `{section}` is unknown as a whole, because the settings aren't those of the file. That also gives up its few fixed properties, such as `id`.
- After 1,000 rounds of loops in one file, all its names are unknown. A file in Horizon or Dawn needs 25 at most.
- The adapter reads the steps on the main thread. The deepest code that Shopify's parser accepts (1,000 levels, with 1,000 more in the innermost tag) took at most 1.6 MB of stack in a release build, with the types worked out too, and a main thread has 8 MB. A future caller on another thread has to give it a stack of 8 MB.

Known limits:
- The result of `color_mix`, `color_modify`, `color_saturate` and `color_desaturate` is unknown. Shopify's list and documentation say text, as they do for `color_lighten` and `color_darken`, where Dawn shows that it's really a color. Without proof for these four, a text would make `.red` on them look like a mistake.
- Reads inside code that Shopify's parser left as text aren't counted.
- A declared type wins over what callers pass. Horizon declares colors as `{string}` and reads `.rgb` from them, so 14 reads there look missing.
- In a `case`, Liquid runs every `when` that fits, not only the first. Here each starts with the names from before the `case`, so one that follows another with the same value can get a wrong type.
- Conditions aren't looked at: after `if x == blank`, `x` keeps its type.
- `gate`'s next check has to pass the folder with the saved list, which `object_list.rs` in the adapter knows.

For [object-properties](object-properties.done.md): these look missing on the reference themes, and most are probably gaps in Shopify's list: `recommendations.performed`, `predictive_search.resources.queries`, `section.shopify_attributes`, `shop.features`, `cart.checkout_fees_enabled`, `block.blocks`, `search.all_products_count`, `form.send_on`, and `collection.results_count` and `.terms`.

## Review
The first review, of 2e249b5, wasn't ready: it found four wrong or risky answers, four smaller points, and places that had to be read twice. They're fixed, except that the stack had room enough. The same reviewer read 82bde89 and found it ready: 44 tests in Shopify's file, none of the 38 ported ones weakened. Three small places were made easier to read after that, and four colour filters set back to unknown.

## References
- The TypeScript code changes the shared object list while it runs, and warns about that itself. Don't copy that part.
- To confirm in step 1: filters that keep a list's items, such as `sort_natural`, lose their type in Shopify's code; `metaobjects.<type>[handle]` isn't seen as an entry; and `{% doc %}` types come from a list without `cart`, so that parameter stays untyped.
- Gaps found so far: `line_item.index`, `variant.instructions`, `store_availability.available_without_transfer`, `search.products_count`. 43 of the 902 properties in Shopify's list have no single type.

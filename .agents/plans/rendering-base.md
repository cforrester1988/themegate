# Shopify's filters, objects and a sample store (roadmap 24)

Status: ready
Repository: themegate · Branch: `feature/rendering-base` from `main`
Verified against: `main` at `e467471`, counts on the three reference themes, and Shopify's documentation, 2026-12-23. No filter was tried
Specs: rendering.md (RN2 to RN8, RN10), checks.md (CK14), architecture.md (AR8)
Integrate: automatically, once the checks and review pass

## Goal
The engine knows plain Liquid. A theme also needs Shopify's filters, objects and data, and both `gate render` and `gate test` need the same ones, so they're built once, in the core. It fails if a filter gives something Shopify wouldn't and nobody is told.

## Requirements
- R1 Typed data as RN6, in one JSON format: an object is named by kind and handle, uses Shopify's own property names, and can refer to another object. `{"$type": "product", ...}` gives the type where the place doesn't.
- R2 Unknown values as RN2, RN3 and RN5. Each one is handed to the caller with its cause, file and line, so that `gate render` can count it and `gate test` can fail on it.
- R3 The sample store in its usual state (RN7): shop, languages, two menus, products with variants, collections, a cart with two lines, a blog with an article, a page, search results, a customer who isn't logged in, a gift card. It covers the properties that the reference themes read, about 217 names.
- R4 The first filters and tags: `t`, `money`, `asset_url`, `image_url`, `image_tag`, `inline_asset_content`, `placeholder_svg_tag`, `stylesheet_tag`, `handleize`, `handle`, `json`, `{% style %}`, and `{% render %}` at any depth.
- R5 The next filters, in this order: `color_brightness`, `color_contrast`, `color_to_hex`, `color_modify`, `color_lighten`, `color_darken`, `font_face`, `font_modify`, `font_url`, `money_with_currency`, `money_without_currency`, `metafield_tag`, `standard_event_data`, `item_count_for_variant`, `time_tag`, `external_video_url`, `external_video_tag`, `video_tag`, `shopify_asset_url`. The colours come first because nearly every section needs one.
- R6 A filter checks what it's given. A value of the wrong kind is an error where Shopify's documentation names the kinds it accepts, and unknown where it doesn't say.
- R7 `t` follows Shopify's rules for plurals, values, escaping and `_html` keys, reads Shopify's own strings from its published list, and reports a missing key.
- R8 The same everywhere as RN10.

## Acceptance criteria
- [ ] A1 Filters match Shopify (R4 to R6): each has the cases from its documentation page, with the address in the test. A case that can't match, such as an address with a version number, says why. Shown by: tests.
- [ ] A2 Share (R4, R5): the filters built make up at least 95% of the uses of Shopify filters in the files each reference theme uses. Shown by: a count, against the research's 86 to 92% for R4 alone.
- [ ] A3 Misspellings (R1, R2): one in the data, one in a snippet and one in a nested snippet each give the right file and line. A property that exists but isn't in the data is unknown, and not a misspelling. Shown by: tests.
- [ ] A4 Unknown values (R2): an unsupported filter in an output, in an `assign`, in a condition, in a loop, in a sum and as an argument to `{% render %}`. In each case the rest renders, nothing is reported as a mistake, and the cause is counted once per place. Shown by: tests.
- [ ] A5 Wrong kinds (R6): a text given to `external_video_tag`, and a number given to `image_url`. Shown by: tests.
- [ ] A6 Languages (R7): the same text in English and French, with plurals, a value that needs escaping, an `_html` key and a missing key. Shown by: tests.
- [ ] A7 Snippets (R3, R4, R8): at least 70% of Horizon's snippets render with sample data and no unknown value from a filter or tag, and a second run gives the same bytes. Shown by: a count and a comparison.
- [ ] A8 Readable (AR8): one file per family of filters, and a reviewer new to Ruby can say in two sentences what each does. Shown by: the review.

## Out of scope
- Sections, blocks, settings, forms and pages: [page-rendering](page-rendering.md).
- States such as sold out, metafields, and a theme's own data: [sample-store](sample-store.md).
- Filters whose output isn't documented: `payment_terms`, `applicable_disclosures`, `login_button`, `payment_button`. They stay unknown.

## Decisions
D31, D33, D35 from the decisions log.
- P1 An unknown value stands in for a missing filter instead of an error. With R4's filters alone, not one of Horizon's 23 sections would be complete, so failing on the first gap would leave nothing to look at.
- P2 The sample store is written by hand. Shopify's own demo store appears in its documentation, but copying it would mix its text and licence into the program for no gain.
- P3 The 95% in A2 is a rough target. R5's list gives 97% or more in the count.

## Open decisions
None.

## Boundaries
Starts once the engine runs. Nothing is copied from Horizon or Dawn, and no store is asked what a filter prints.

## Checks
- The project's check command, the engine's scoring job and the reference-theme test pass.

## Steps
1. Typed data and unknown values with plain Liquid only (R1, R2, A3, A4).
2. The sample store and R4's filters and tags (R3, R4, R6 to R8, A1, A5 to A7).
3. R5's filters in their order (R5, A1, A2, A8).

If it doesn't fit one session, merge after step 2 and finish step 3 on a second branch, `feature/more-filters`. What's missing is counted, so nothing depends on it.

## Progress
Not started.

## Review
Not reviewed.

## References
- [research/corpus/pages.md](../../research/corpus/pages.md) for the counts, `research/corpus/engine.md` and `kit.rb` for typed data in the prototype.
- Without its strict mode the engine hands an unknown filter's input on unchanged, which RN2 forbids. The place to change that is the filter call in its `strainer_template.rb`.
- [Type tracking](type-tracking.done.md) reads the same object list from Shopify. Whichever comes first writes the reader and the corrections file.

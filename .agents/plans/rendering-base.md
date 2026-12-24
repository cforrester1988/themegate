# Shopify's filters, objects and a sample store (roadmap 24)

Status: steps 1 and 2 done, merged in f1a80b6; step 3 in progress
Repository: themegate · Branch: `feature/rendering-base` from `main`, step 3 on `feature/more-filters`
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
- [x] A3 Misspellings (R1, R2): one in the data, one in a snippet and one in a nested snippet each give the right file and line. A property that exists but isn't in the data is unknown, and not a misspelling. Shown by: tests.
- [x] A4 Unknown values (R2): an unsupported filter in an output, in an `assign`, in a condition, in a loop, in a sum and as an argument to `{% render %}`. In each case the rest renders, nothing is reported as a mistake, and the cause is counted once per place. Shown by: tests.
- [ ] A5 Wrong kinds (R6): a text given to `external_video_tag`, and a number given to `image_url`. Shown by: tests.
- [x] A6 Languages (R7): the same text in English and French, with plurals, a value that needs escaping, an `_html` key and a missing key. Shown by: tests.
- [x] A7 Snippets (R3, R4, R8): at least 70% of Horizon's snippets render with sample data and no unknown value from a filter or tag, and a second run gives the same bytes. Shown by: a count and a comparison.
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

Decided by the orchestrator during the review, without the user:
- P4 `image_url` without a size stays unknown. Its page calls it an error, but Horizon and Dawn rely on it.
- P5 `t` leaves an apostrophe as it is and escapes `<`, `>`, `&` and `"`. The page contradicts itself: its sentence says that any HTML character is escaped, its example prints `You've`. The example is printed output, and both look the same in a browser.
- P6 In a `case` on an unknown value the first `when` that can match runs, once, and the rest is skipped.
- P7 A name assigned behind a condition or in a loop that an unknown value decided stays known (RN3). The render lists those conditions and loops with their places.
- P8 What the documentation settles is built, with its address in the test. Where it leaves a part open, that part stays unknown.
- P9 Data is checked against the object list when it's read, and a mistake names the data file and line, never the theme.
- P10 `loading` is unknown in a snippet that's rendered alone.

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
Steps 1 and 2 are built. Step 3 goes on `feature/more-filters`.

- A1: `filter_tests.rs`, for R4's filters. Open for R5's.
- A2 is open. Counted over every Liquid file of a theme, not only the ones it uses, as the research did:

| Theme | Uses of Shopify's filters | Built | With R5's |
| --- | --- | --- | --- |
| Horizon | 563 | 76.9% | 96.1% |
| Dawn | 965 | 86.7% | 97.6% |
| The private theme | 673 | 79.9% | 96.6% |

- A3, A4: `unknown_tests.rs`.
- A5: a number given to `image_url` is tested. `external_video_tag` is one of R5's, so this stays open.
- A6: `texts_in_two_languages`.
- A7: `sample_tests.rs`. 114 of Horizon's 146 snippets (78%) have no unknown value from a filter or tag, and 109 have none at all and no error. Dawn: 20 of 40 (50%), and 17. An unknown value decides a condition or loop in 18 and 6. Rendered in reverse order they give the same. The test fills each `{% doc %}` parameter by its name or type, and takes the settings from the theme's own file without types. A gap behind a condition that the sample store doesn't meet isn't seen.
- Most frequent causes on Horizon: `color_brightness` 13, `line_item.index` 9, `font_modify` 8, `money_without_currency` 5, `section` 5, `color_contrast` 4, `standard_event_data` 4. On Dawn: `item_count_for_variant` 11, `money_with_currency` 9, `image_url` without a size 6, `line_item.index` 6, `line_items_for` 6, `section` 5.
- A8: open for R5's, and for the review.
- `gate check` prints the same as before on Horizon and Dawn, in the same time.

Where Shopify's documentation is silent, the value is unknown:
- `money`: formats other than `{{amount}}`, prices below 0, and anything but a whole number.
- `image_tag`: the default `srcset` for exactly 832 or 1200 and above 1500, `loading` in the first three sections (it's `eager`, but no example prints it), a size that would round up, the `alt` of an image that has none and may belong to a product, an address that isn't from `image_url`.
- `image_url`: no size (P4), a size above the picture's own, the `src` text alone, other options than a width for a country's flag.
- `handleize`: special characters at the end, accents, apostrophes, underscores.
- `json`: `<`, `>`, letters outside ASCII, and every object but a product with a single variant.
- `t`: whether a value with HTML characters is escaped in an `_html` text, a count of 0 when the theme has a `zero` form that the language doesn't use, Shopify's own texts in other languages than English.
- `date`: Shopify's own formats by name, and the names of months and days in other languages than English.
- `inline_asset_content`: a file between 15,000 and 15,360 bytes. `placeholder_svg_tag`: the drawing, which is Shopify's work.
- What an object prints, except image, country, color scheme, focal point, url, option value and an opaque color. A money object prints its cents, but Shopify's list has no property for them, so data can't hold them.

Calls made by the implementer:
- An unbuilt tag that Shopify has, such as `form`, is an unknown value and its content renders. Only a name that isn't in Shopify's list of tags is a mistake.
- Text and data keep their places: `store/` reads the data, `theme_files.rs` and `translations.rs` the theme's folder, and Ruby gets finished values (AR8).
- `link.active` and `link.current` come from the page's path, because fixed data would be wrong on every other page.
- Attributes of `image_tag` stand in the order of the page's examples. Where the examples don't show an order, it's the theme's.
- The version and the theme's number in addresses are always 1.
- Shopify's texts are read from `shopify_system_translations.json` beside the object list when a render starts. The list has the MIT licence; nothing of it is in the program.
- The rules for plurals are written from Unicode's CLDR, which the documentation names. They cover the languages that Shopify translates its own messages into; in any other a text with `count` is unknown.

- Three types in Shopify's list are corrected, since the pages' own examples show others: `shop.money_format` and `money_with_currency_format` are texts, `variant.options` is a list.
- An option value in the data is an object, as the corrected list says, also in `selected_value`.
- A part of a tag that can't be known shows the marker in its place, as in `srcset="[unknown: ...]"`, and the rest of the tag still prints.

Known limits, for [page-rendering](page-rendering.md) and [snippet-tests](snippet-tests.md):
- Conditions and loops decided by an unknown value are listed once per line, so two on one line count as one. A tag that fails because of one is listed too, as what it would have run is missing.
- A collection or page that the data doesn't have counts as there, so `{% if collections.x == empty %}` takes the branch for one that exists. The condition is listed.
- `{% paginate %}` isn't built, so a list inside it has all its items.
- `LiquidError` doesn't say which kind of finding it is, and nothing counts the known output tags yet (RN4).
- Several sets of data can't be put on top of each other yet, and nothing can stand beside `$handle`.
- The sample store has 179 of the 228 property names that Horizon and Dawn read. The rest belong to pages, blocks, colors, fonts, or states that sample-store adds.

## Review
First round on a69e640: a reviewer who read it and a verifier who tried about 390 inputs. All findings but the ones below were reproduced and fixed. They came down to three causes:
- An unknown value could pass for a known one: in `compact`, `case`, `cycle`, `forloop`, a loop with an `offset`, and where the gem's filters make a text or a number of an object. The same was found in `tablerow`, `{% render ... for %}`, `slice` and sums.
- The data wasn't checked for the kind of its values, so the theme got the blame.
- Some rules are on other pages than the filter's own: prices from 1000.00, `loading`, the default `srcset`, flags, the theme's date formats, `&` in JSON.

Not changed:
- A money object doesn't print its cents. Shopify's list has no property that could hold them.
- `collections['']` counts as there. The documentation says that an object without a value is truthy and `empty`, and doesn't mention an empty handle.

`render_context.rb`, `unknown_in_tags.rb` and `filter_calls.rb` say which method of the gem each part stands in for, and which test fails without it. Each part was switched off once to see that test fail.

Second round on 684f425: all of that fixed. Six smaller findings, fixed as well: filters compared an object with a text as if the answer were known, `null` in the data was printed or blamed on the theme, `cart == nil` asked whether the cart is empty, loops over an unknown list weren't listed, one unknown item in `concat`'s list hid the others, and a byte order mark inside a data file's text was replaced.

## References
- [research/corpus/pages.md](../../research/corpus/pages.md) for the counts, `research/corpus/engine.md` and `kit.rb` for typed data in the prototype.
- Without its strict mode the engine hands an unknown filter's input on unchanged, which RN2 forbids. The place to change that is the filter call in its `strainer_template.rb`.
- [Type tracking](type-tracking.done.md) reads the same object list from Shopify. Whichever comes first writes the reader and the corrections file.

# Definition values (roadmap 20)

Status: done, merged in 854685f, off by default
Repository: themegate · Branch: `feature/definition-values` from `main`
Verified against: the same prototype, 2026-12-23
Specs: checks.md (CK1, CK2, CK4, CK13)
Integrate: automatically, once the checks and review pass

## Goal
A name can be right and the code still wrong: comparing the metafield itself instead of its `.value`, or testing for a choice the definition doesn't allow. The page takes the wrong branch and nothing says why. The private theme's 92 recorded defects include no such mistake.

## Requirements
- R1 The check: `MetafieldValue` reports the cases below as warnings, off by default until it passes the precision test in A5.
- R2 Missing `.value`: a metafield or metaobject field compared with written-out text, a number or a boolean, looped over, or used for a property that only its value has.
- R3 Wrong kind: a value compared with a written-out value its type can never equal, such as a boolean with `'true'`.
- R4 Not a choice: a value compared with text that isn't among its definition's choices, in `==`, `!=` and `case`. The message lists the choices. `blank`, `empty` and `nil` are always fine.
- R5 Quiet for any value that went through a filter that can change it, and for one of several types unless all are wrong.

## Acceptance criteria
- [x] A1 Each case in R2 to R4, right and wrong, including a list's items and a value held in an assigned name. Shown by: tests.
- [x] A2 Quiet cases (R4, R5): `downcase`, `default`, blank tests, and a bare metafield tested only for existence. Shown by: tests.
- [x] A3 Changed choices (R4): removing one from the definition reports every comparison with it. Shown by: a test.
- [x] A5 Precision (R1): same method and limits as object-properties A2, on the same four public themes, with definition files written by hand for the names they read. With no reports there, it stays off. Shown by: the table of reports in Progress.
- [x] A4 The private theme (R1): its reports are counted with the public themes', under the same limit, and each wrong one is fixed or explained before the merge. Shown by: totals in the local log.

## Out of scope
- Whether every choice is handled, and number limits written in the code.

## Decisions
D22, D28 from the decisions log.
- P1 Step 1 confirms in Shopify's documentation what a metafield compares as without `.value`. A form that turns out to work is dropped from R2.

## Open decisions
None.

## Boundaries
None beyond the repository's own.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Confirm the Liquid behaviour (P1), then missing `.value` (R1, R2, R5).
2. Wrong kinds and choices (R3, R4, A1 to A3).
3. Precision and the private theme (A4, A5).

## Progress
All steps are built. `MetafieldValue` stays **off by default**: the public themes gave no reports, so nothing was shown about how often it's wrong.

### What a metafield does without `.value` (P1)
Read on 2026-12-24. A metaobject's field is a metafield: Shopify's page on [metaobject](https://shopify.dev/docs/api/liquid/objects/metaobject) links its fields to it.

| Form | What the source says | In the check |
| --- | --- | --- |
| Compared with `true` or `false` | An answer from Shopify's staff to someone whose `{% if product.metafields.custom.onsale == true %}` didn't work: "You need to make sure you are access the value of the metafield. The following should work. `{% if product.metafields.custom.onsale.value == true %}`". They confirmed that it did ([forum](https://community.shopify.com/t/250398/2)). | reported |
| Looped over, a `list.` type | "The `value` property of metafields of type `list` returns an array. You can iterate through the array to access the values." ([metafield](https://shopify.dev/docs/api/liquid/objects/metafield)). Nothing from Shopify says that the loop without it is empty. A user tried it: "It doesn't output anything", solved with `.value`, and others under it agree ([forum](https://community.shopify.com/t/126556)). | reported |
| A property of its value | The same page lists `list?`, `type` and `value` as all it has. A user's `metaobject.related_product.available` gave nothing, and `.value.available` worked ([forum](https://community.shopify.com/t/411934)). | reported |
| Looped over, any other type | Shopify documents the loop over the `value` of JSON, and nothing about the metafield itself. | unchecked |
| Compared with a text | Nothing from Shopify. Users disagree: one says that `product.metafields.custom.check == "true"` "was working" ([forum](https://community.shopify.com/t/291994)). | dropped from R2, unchecked |
| Compared with a number | No source. | dropped from R2, unchecked |
| Compared with `blank`, `empty` or `nil`, or tested for truth | Shopify's themes and its [article](https://www.shopify.com/partners/blog/metafields) only do it with `.value`. No source says that it goes wrong without. | always fine |
| Printed | "To get a field's value, add the field's key: `{{ metaobjects.testimonials.homepage.title }}`" ([metaobject](https://shopify.dev/docs/api/liquid/objects/metaobject)). Horizon and Dawn print `reviews.rating_count` like that. | left alone |
| Passed to a filter | [`metafield_tag`](https://shopify.dev/docs/api/liquid/filters/metafield_tag) and `metafield_text` need the metafield itself. | left alone |

The weakest one is the loop: the page and the user agree, but nobody from Shopify said it in so many words.

What `==`, `<`, `contains`, `case` and `for` do with plain values (R3) was tried in the public `liquid` gem: a number never equals `'5'`, a boolean never `'true'`, a list never one text, capitals count, `5 > '3'` prints an error, and `contains` compares whole items of a list and parts of a text.

### Count on the four public themes
With all five checks that use types on, and a definitions file written by hand for the metafields they read.

| Theme | Reports | Checked | Unchecked |
| --- | --- | --- | --- |
| Horizon | 0 | 2 | 11: 9 after a filter or in another text, 2 compared with another variable |
| Dawn | 0 | 5 | 4 after a filter or in another text |
| Skeleton | 0 | 0 | 0 |
| KS BootShop | 0 | 0 | 0 |
| The private theme, definitions from its store | 0 | 119 | 66: 30 after a filter or in another text, 26 compared with another variable, 8 of a type like JSON, 1 parameter, 1 that can also be something else |

The 7 that were checked are all tests for `blank`. No public theme compares a metafield with something written out, so A5 shows nothing about how precise the check is. The other four checks give the same reports as before.

The review found that values vanished without being counted once they went through a filter like `first`, into `append` or into a `{% capture %}`. Before that was fixed, Horizon had 1 checked and 6 unchecked, Dawn 3 and 0, and the private theme 99 and 29. No report came with it.

A name that a layout doesn't always set is unknown now for every check that uses types, because a Liquid template can have set it. `UnknownProperty` and `UnknownObjectProperty` still check as many reads as before, on the private theme and on all four public ones.

Trials on a copy of the private theme:
- Each of 73 choices removed in turn: 9 reports for 5 choices, and none about anything else. A text search for the choices found 82 other lines. Read one by one, they compare something else, or something that a snippet gets as an `{object}` parameter, that went through `default`, or that stands behind a computed name.
- `.value` removed before `== true` and `== false`: 8 of 16 reported. From loops over a list: 6 of 14. Quotes put around `true` and `false`: 8 of 16. Nothing was reported on another line. The rest reads from such a parameter, comes after `sort_natural` or a computed name, or follows from another removed `.value` in the same file.

### Shown by
- A1 to A3: tests in `src/check/metafield_value.rs`, and through the command, alone and with the other checks, in `tests/own_checks.rs`. A5: the table. A4: `target/scratch/private-reports.md`.
- 35 places were broken on purpose, one at a time, each against the whole `cargo test`. 20 were caught at once. The other 15 needed better tests or didn't compile as first written, and were repeated after that. All 35 are caught now. After the review's fixes, the 20 that were caught at first and 19 breaks of the fixes went through the same tests. Two of those 19 needed a test more and one didn't compile as first written; all are caught now.

### Calls made by the implementer
- `MetafieldValue` now reports `product.metafields.custom.maker.name` instead of `UnknownObjectProperty`. So with only the latter on, it isn't reported any more. A property that the value doesn't surely have, such as one of JSON, stays where it was.
- A comparison with a text that isn't a choice is reported without `.value` too, and so is a text or number compared with a boolean. Whether Shopify compares the object or its text there, neither can be equal.
- `append: ''` and `prepend: ''` leave a text as it is, so its choices still count. Themes write that to turn `nil` into a text. After any other filter nothing is concluded.
- Any filter's first argument counts as part of the result, and so does everything that a `{% capture %}` prints. Such a value is unchecked, and so is a loop over it.
- `contains` is checked on lists and texts, and `<` and `>` for their kind, because the gem settles both.
- A comparison with `''` is unchecked, though Liquid's `nil` doesn't equal it: Shopify doesn't say what an empty metafield holds.
- A property mistake counts as checked, but the many right reads don't: `UnknownObjectProperty` counts those.
- Settings in JSON templates aren't looked at. The theme editor writes `.value` there itself.

### Known limits
- **A store can hold a value that isn't a choice any more,** and Shopify has [a status](https://shopify.dev/docs/api/admin-graphql/latest/enums/MetafieldDefinitionValidationStatus) for a definition with such values. Metafields [can be translated](https://shopify.dev/docs/apps/build/markets/manage-translated-content) as well, and nothing says whether a translation has to be a choice. Settle that before the check goes on by default.
- What a snippet gets as a parameter isn't followed, unless its `{% doc %}` gives a type that leads to a metafield, and not counted. In the private theme that's most of the comparisons with choices. [Following-values](following-values.md) is about that.
- A property that is read from a changed or unsure value isn't counted: after `assign o = product.metafields.custom.data.value | first`, neither is `o.kind == 'x'`. And after `{% increment x %}` in a layout, `x` is a number, also when the template had set it.
- `{% if x.value %}` on a boolean, a number or an empty list isn't a comparison, so it isn't looked at.
- When two files give different choices, or only one gives any, every comparison with that metafield is unchecked, also in a theme that lists `.shopify/metafields.json` beside a full file.

## Review
A reviewer read c7146e0, and a verifier tried about 9,200 small cases. Fixed at 04b010c:
- One wrong report: a layout can see what a Liquid template assigned, so a name that isn't surely assigned in the layout is unknown there.
- Comparisons counted as checked although the definitions files disagree, and values that vanished from the count after `capture`, `include` and some filters.
- Messages that said more than the sources do, and a report that could name the wrong metafield.

A second look at the fixes and the verifier's cases found nothing that has to change before the merge. Left for the start of [following-values](following-values.md), all rare: a layout that reads one of Shopify's own names, such as `product`, after a Liquid template gave it another value; a value that is a later argument of a filter, as in `replace`, isn't counted; and `gate definitions import` doesn't read a file with a byte order mark.

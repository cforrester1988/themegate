# Object properties (roadmap 8)

Status: in review
Repository: themegate · Branch: `feature/object-properties` from `main`
Verified against: the property probe on Horizon and Dawn, 2026-12-23
Specs: checks.md (CK3, CK4, CK12 to CK15)
Integrate: automatically, once the checks and review pass

## Goal
`product.titel` is reported instead of printing nothing. The risk is noise: most of the probe's 112 reports on objects were wrong, and a check that's usually wrong gets switched off and takes the good ones with it.

## Requirements
- R1 The check: `UnknownProperty` reports a property that a known Shopify object doesn't have, and a property read on text, a number, a boolean or a list, apart from `size`, `first` and `last` where Liquid allows them.
- R2 Several possible types: reported only if none of them has the property.
- R3 Unknown stays quiet: anything the type model calls unknown is counted, not reported.
- R4 Hint: the closest property of the same object.
- R6 Coverage is printed as CK15 says, and is in the JSON.
- R5 Off by default until it passes the precision test in A2. If it passes, this branch turns it on.

## Acceptance criteria
- [x] A1 Real mistakes (R1, R4): `product.titel`, `item.product.vendr` in a cart loop, and `.width` on a text are reported with a sensible hint. Shown by: tests.
- [ ] A2 Precision (R5): on Horizon, Dawn, Skeleton and one other public theme, every report is looked up by hand in Shopify's documentation, and fewer than 1 in 20 is wrong. With fewer than 20 reports in all, none may be wrong. With none at all it stays off, because nothing was shown. Shown by: a table with every report and its verdict in Progress, without theme code.
- [x] A3 The private theme: the same count, kept in the local log. Shown by: the totals.
- [x] A4 Properties that exist but aren't in Shopify's list (R1): each one found goes in the corrections file with proof, never in an exception inside the check. Shown by: the file.
- [x] A5 Several types (R2) and unknowns (R3). Shown by: tests.
- [x] A7 Coverage (R6): the share is printed with the check on and absent with it off. Shown by: a test.
- [x] A6 Speed: the overview's limits hold with the check on. Shown by: timed runs.

## Out of scope
- Metafields and metaobjects: anything under them is unknown here.
- A property that's allowed but empty on this page.

## Decisions
- P1 The 1 in 20 comes from the user's first plan. Above it, people stop reading a linter's output.
- P2 The fourth theme is a public one not made by Shopify, with a licence that allows reading and running tools on it. It's downloaded like the others and named in the overview with its commit.
- P3 Proof for a correction is Shopify's documentation, a Shopify staff reply, or Shopify's own published theme that depends on the property.

## Open decisions
None.

## Boundaries
No store is used to settle a doubtful property. If the documentation doesn't settle it, it goes in the corrections file as unknown.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. The check on the small themes (R1 to R4, R6, A1, A5, A7).
2. Choose and download the third and fourth theme, and look up every report (A2, A3).
3. Fix the type model or the corrections file and count again, two rounds at most (A2, A4).
4. Turn it on, or leave it off and record why in the decisions log and the checks spec (R5, A6).

## Progress
Built, and **off by default**. The first count had 45 reports on the four public themes, none of them surely right. With the gaps corrected there are none left, so nothing shows that its reports can be trusted, and R5 keeps it off (D36).

| Theme | Reports, first count | Wrong | Doubtful | Reports, second count | Reads checked |
| --- | --- | --- | --- | --- | --- |
| Horizon | 30 | 27 | 3 | 0 | 2,662 of 4,258 (62%) |
| Dawn | 15 | 10 | 5 | 0 | 3,622 of 4,748 (76%) |
| Skeleton | 0 | 0 | 0 | 0 | 140 of 147 (95%) |
| KS BootShop | 0 | 0 | 0 | 0 | 1,239 of 1,585 (78%) |
| The private theme | 34 | 28 | 6 | 0 | 3,241 of 5,946 (54%) |

Every report on the public themes. None of the properties is in Shopify's list or reference under that name.

| Property | Where | Reports | Verdict |
| --- | --- | --- | --- |
| `rgb` and `alpha` on a text | Horizon `snippets/contrast-override.liquid` 52, 74, 93, 110, 149, 152, 159, 161 to 163, 174 to 177 | 14 | wrong: declared `{string}`, but callers pass a color |
| `recommendations.performed` | Horizon `blocks/product-recommendations.liquid` 46, 74, 84, `sections/product-recommendations.liquid` 43, 75, 84; Dawn `sections/main-product.liquid` 544, `sections/related-products.liquid` 30 | 8 | wrong: both themes show nothing without it. The reference only has `performed?`. |
| `predictive_search.resources.queries` | Horizon `sections/predictive-search.liquid` 33, 41, 45, 103; Dawn `sections/predictive-search.liquid` 4, 12, 18, 29, 253, 254 | 10 | wrong: both list the suggestions with it, and the reference of the Ajax API has it |
| `shop.features` | Horizon `blocks/follow-on-shop.liquid` 1; Dawn `sections/footer.liquid` 239 | 2 | wrong: the button depends on it |
| `cart.checkout_fees_enabled` | Horizon `snippets/tax-info.liquid` 10 | 1 | wrong: it chooses between two sets of texts |
| `block.blocks` | Horizon `blocks/_carousel-content.liquid` 2 | 1 | wrong: the number of slides comes from it |
| `form.send_on` | Dawn `snippets/gift-card-recipient-form.liquid` 184 | 1 | wrong: it fills in the field again after an error |
| `section.shopify_attributes` | Horizon `sections/footer-utilities.liquid` 12, `sections/logo.liquid` 69, `sections/product-recommendations.liquid` 45 | 3 | doubtful: it may print nothing, and nobody would notice |
| `collection.results_count` and `.terms` | Dawn `sections/main-collection-product-grid.liquid` 83 and twice in 86 | 3 | doubtful: looks copied from the search page, where both exist |
| `search.all_products_count` | Dawn `sections/main-search.liquid` 191, 196 | 2 | doubtful: looks copied from the collection page |

- A1, A5: tests in `src/check/unknown_property.rs`. A7: `tests/own_checks.rs`. A3: the totals above; the list is in `target/scratch/private-reports.md`.
- A2: not passed. 37 of 45 wrong in the first count, nothing to judge in the second. A test keeps the four themes at no reports.
- A4: 11 properties added to `corrections.json`. `untyped` marks those that are doubtful or whose type isn't known. The colors were a wrong type, not a missing property: a `{string}` parameter can now also be a color.
- A6: with the check on and off in turns, ten runs each, best and median: Horizon 0.75 and 0.90 s (off 0.70 and 0.80), 86 MB; Dawn 0.43 and 0.59 s (0.40 and 0.50), 76 MB; the private theme 1.00 and 1.17 s (0.82 and 0.92), 94 MB. Another build ran on the machine, and under more load Horizon's median went over the limit, to 1.26 s with the check and 1.01 s without.
- What it does find: with `title`, `price`, `handle` and `featured_image` misspelled all over copies of the four themes, it reported 263 of 563, and nothing else. That shows that it works, but not how often a report on real code is right.
- Shopify's newest object list (`40f966f`) gives no reports on the five themes either. Shopify's CLI 5.2.4 gives the same findings for Horizon with and without an `UnknownProperty` block.

For the next check that uses types: `own_check.rs` has `uses_types` and `is_on_by_default`, `OWN_CHECKS` in `runner.rs` is the list, and `theme.types` holds every property read with its owner, answer and place.

Calls made by the implementer:
- The fourth theme is KS BootShop by KondaSoft (MIT), chosen before the check ran on it because it's a whole, maintained theme.
- Reads of settings themselves aren't counted here, since `UndefinedSetting` does. That's why the shares are lower than in type-tracking.
- A swap of two letters now counts as one mistake for the hints, or `titel` wouldn't suggest `title`. `UndefinedSetting` gets the same hints.
- The share is printed after the numbers of every check of ours, and the JSON has a new field, `checked`.
- `code_line.rs` read each file to its end for every place. That made the check cost about 0.25 s, and now it's about 0.1 s. The output is the same.
- Without Shopify's list, or with one in a form that gate doesn't know, the check doesn't run and the run ends with code 2.

Known limits:
- A property that Shopify's list lacks is reported in any theme that uses it. That's the main reason for leaving the check off.
- A misspelled property that is also in the corrections file as doubtful stays unseen.

## Review
Not reviewed.

## References
- `research/corpus/types.md` lists where the probe was wrong. Its own shortcuts for `form.errors`, colours, `article.image` and `recommendations.products` caused some of it, and the port shouldn't have them.

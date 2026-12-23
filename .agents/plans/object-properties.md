# Object properties (roadmap 8)

Status: ready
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
- [ ] A1 Real mistakes (R1, R4): `product.titel`, `item.product.vendr` in a cart loop, and `.width` on a text are reported with a sensible hint. Shown by: tests.
- [ ] A2 Precision (R5): on Horizon, Dawn, Skeleton and one other public theme, every report is looked up by hand in Shopify's documentation, and fewer than 1 in 20 is wrong. With fewer than 20 reports in all, none may be wrong. With none at all it stays off, because nothing was shown. Shown by: a table with every report and its verdict in Progress, without theme code.
- [ ] A3 The private theme: the same count, kept in the local log. Shown by: the totals.
- [ ] A4 Properties that exist but aren't in Shopify's list (R1): each one found goes in the corrections file with proof, never in an exception inside the check. Shown by: the file.
- [ ] A5 Several types (R2) and unknowns (R3). Shown by: tests.
- [ ] A7 Coverage (R6): the share is printed with the check on and absent with it off. Shown by: a test.
- [ ] A6 Speed: the overview's limits hold with the check on. Shown by: timed runs.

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
Not started.

## Review
Not reviewed.

## References
- `research/corpus/types.md` lists where the probe was wrong. Its own shortcuts for `form.errors`, colours, `article.image` and `recommendations.products` caused some of it, and the port shouldn't have them.

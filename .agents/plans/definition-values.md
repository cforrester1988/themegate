# Definition values (roadmap 20)

Status: ready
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
- [ ] A1 Each case in R2 to R4, right and wrong, including a list's items and a value held in an assigned name. Shown by: tests.
- [ ] A2 Quiet cases (R4, R5): `downcase`, `default`, blank tests, and a bare metafield tested only for existence. Shown by: tests.
- [ ] A3 Changed choices (R4): removing one from the definition reports every comparison with it. Shown by: a test.
- [ ] A5 Precision (R1): same method and limits as object-properties A2, on the same four public themes, with definition files written by hand for the names they read. With no reports there, it stays off. Shown by: the table of reports in Progress.
- [ ] A4 The private theme (R1): its reports are counted with the public themes', under the same limit, and each wrong one is fixed or explained before the merge. Shown by: totals in the local log.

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
Not started.

## Review
Not reviewed.

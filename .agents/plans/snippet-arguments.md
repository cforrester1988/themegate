# Snippet arguments (roadmap 10)

Status: ready
Repository: themegate · Branch: `feature/snippet-arguments` from `main`
Verified against: Shopify's `ValidRenderSnippetArgumentTypes` in `theme-check` 0.2.0, which checks written-out values only, 2026-12-23
Specs: checks.md (CK4, CK12, CK13)
Integrate: automatically, once the checks and review pass

## Goal
Passing `product.title` to a snippet whose `{% doc %}` asks for a product is reported. Shopify's rule catches this only when the value is written out, like `'abc'` or `3`. Real themes nearly always pass a variable.

## Requirements
- R1 The check: `SnippetArgumentType` compares the type of a variable passed to `{% render %}` with the type its `{% doc %}` asks for, and reports it when they can't be the same.
- R2 No double reports: written-out values are left to Shopify's rule.
- R3 The same rules on types as Shopify's: what it accepts for a written-out value is accepted for a variable. Any value will do for a `boolean` parameter, since Liquid tests anything for truth.
- R4 `object` in a `{% doc %}` accepts any object, and is reported only for text, a number or a boolean.
- R5 Unknown types, an undeclared parameter and a snippet without `{% doc %}` are unchecked.
- R6 A value that may be nothing is accepted.
- R7 Off by default until it passes the precision test in A3. If it passes, this branch turns it on.

## Acceptance criteria
- [ ] A1 The check (R1, R3, R4): text for a product, a product for a collection, a list for one object and one object for a list are reported; the matching ones aren't. Shown by: tests.
- [ ] A2 Every form of `render` (R1, R2): named arguments, `with x as y`, `for list as item`, and written-out values, which only Shopify's rule reports. Shown by: tests.
- [ ] A3 Precision (R7): same method and limit as object-properties A2, on the same four themes and the private one. Shown by: the table of reports in Progress.
- [ ] A4 Staying quiet (R5, R6). Shown by: tests.

## Out of scope
- Missing or extra arguments, which Shopify's rules cover.
- Arguments of `{% content_for %}` and `{% block %}`. The second is still a preview.
- Working out a snippet's parameter types from how it's called.

## Decisions
None beyond the log.

## Open decisions
None.

## Boundaries
None beyond the repository's own.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Write down Shopify's rules on types for written-out values as tests, then share them (R3).
2. The check in every form of `render` (R1, R2, R4 to R6, A1, A2, A4).
3. The precision test, then on or off by default (R7, A3). With no reports at all it stays off.

## Progress
Not started.

## Review
Not reviewed.

## References
- Shopify's open issue 818 in theme-tools asks for the same.
- In the private theme about a fifth of the typed parameters say only `object`, so R4 limits what this can find there.

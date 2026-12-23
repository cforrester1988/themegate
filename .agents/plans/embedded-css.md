# CSS inside Liquid: a probe (roadmap 17)

Status: ready
Repository: themegate · Branch: `chore/embedded-css-probe` from `main`
Verified against: the search for existing tools, 2026-12-23
Specs: none unless it goes on
Integrate: automatically; only the write-up and its test files are merged

## Goal
Find out whether an existing CSS checker can read the CSS in `{% stylesheet %}`, `{% style %}` and `<style>` well enough to be worth a module. No tool found does this, but nobody was found asking for it either.

## Requirements
- R1 Method: Liquid inside the CSS is replaced by a stand-in of the same length, so positions stay right, and the result goes to an existing CSS parser or linter.
- R2 Measure on Horizon and Dawn: how many blocks can be read, how many findings there are, and how many are right.
- R3 Compare at least two checkers, one of them usable from Rust.
- R4 A recommendation: build it, or drop it, with the figures.

## Acceptance criteria
- [ ] A1 Positions (R1): a mistake after a Liquid expression on the same line is reported in the right place. Shown by: a test case.
- [ ] A2 Figures (R2, R3): a table for both themes and both checkers, with 30 findings, or all if fewer, looked up by hand. Shown by: the write-up in `research/corpus/`.
- [ ] A3 Recommendation (R4): build only if at least 9 in 10 blocks can be read, fewer than 1 finding in 20 is wrong, and at least one real mistake was found. Shown by: the write-up and a line in the decisions log.

## Out of scope
- JavaScript, for which Shopify has an ESLint plugin in progress.
- A module, a command or any change to `gate`.

## Decisions
- P1 The limits in A3 are the same bar as for the other checks. The 9 in 10 is a rough judgement: below that, the unchecked part would be the story.

## Open decisions
None.

## Boundaries
A new dependency may be used in the probe but not added to the program.

## Checks
- The project's check command passes, unchanged.

## Steps
1. Stand-ins that keep the CSS readable in the places Liquid turns up: a value, part of a value, a selector, a whole rule and a condition around rules (R1, A1).
2. Run both checkers and look up the findings (R2, R3, A2).
3. Write it up and decide (R4, A3).

## Progress
Not started.

## Review
Not reviewed.

## References
- `research/corpus/rust.md`, section 2, for what Prettier, djLint and Volar do. djLint is GPL, so take the idea and not the code.

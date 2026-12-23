# Snippet tests (roadmap 16)

Status: ready
Repository: themegate · Branch: `feature/snippet-tests` from `main`
Verified against: the research and one rendered 300-line snippet, 2026-12-23
Specs: architecture.md (Adding a module), findings.md; a new `specs/tests.md` when it's merged
Integrate: automatically, once the checks and review pass

## Goal
A developer writes down what a snippet gets and approves what it prints, and `gate test` says when that changes. This catches wrong logic, which no static check can: in one theme's history, rendering would have caught about 20 of 92 defects and static checks 8. It fails if a test can pass on output Shopify wouldn't produce.

## Requirements
- R1 Cases are JSON files in `tests/snippets/<snippet>/` in the theme's root. Each names its data. The approved output is an `.html` file beside it.
- R2 Commands: `gate test` runs all cases or the ones named, and shows a readable difference for each failure. `gate test --approve` writes the output of named cases, or of all with `--all`.
- R3 Test data has types: `{"$type": "product", ...}`. The type model checks it, and a property the object doesn't have is an error in the case.
- R4 Missing data is an error with the file and line, unless the snippet's `{% doc %}` marks the parameter as optional.
- R5 No imitation: a filter, tag or object that isn't supported fails the case by name. Nothing is rendered approximately.
- R6 The first set of Shopify filters and tags: `t`, `money`, `asset_url`, `image_url`, `image_tag`, `inline_asset_content`, `placeholder_svg_tag`, `stylesheet_tag`, `handleize`, `json`, `{% style %}`, and `{% render %}` at any depth.
- R7 The same on every machine: fixed date, time zone, language and currency, which a case can change.
- R8 In CI, a missing approved file is a failure and nothing is ever written.
- R9 Results use the findings type, so JSON, GitHub output and exit codes work as they do for `check`.

## Acceptance criteria
- [ ] A1 The cycle (R1, R2): a new case fails as unapproved, passes once approved, and fails with a readable difference after the snippet changes. Shown by: a test.
- [ ] A2 Misspellings (R3, R4): one in the data, one in the snippet and one in a nested snippet each give an error with a line. Shown by: tests.
- [ ] A3 Unsupported (R5): an unknown filter and `{% form %}` fail by name, and the summary counts them apart. Shown by: tests.
- [ ] A4 Filters match Shopify (R6): each has cases taken from Shopify's documentation, and every case also runs through the reference engine where it can. Shown by: tests, with the documentation's address in each.
- [ ] A5 Reach (R6): at least 70% of Horizon's snippets render with typed data and no unsupported filter. Shown by: a count.
- [ ] A6 Languages (R7): the same case in English and French gives each language's text, plurals and money format. Shown by: a test.
- [ ] A7 CI (R8). Shown by: a test with `CI` set.
- [ ] A8 Speed: 100 cases in under a second, so that it can run after every edit. Shown by: a timed run. If the Ruby engine was chosen, its start of about a second is added.
- [ ] A9 Reports (R9): a failed case, an unsupported filter and an unreadable case file give the right findings in JSON, with codes 1, 1 and 2. Shown by: tests.

## Out of scope
- Whole pages, sections with their settings, `{% form %}`, `{% paginate %}`, `{% content_for %}`, carts, screenshots and browsers.
- Recording data from a store.
- A local storefront: `local-storefront` does that.

## Decisions
- P1 Approved output is a separate `.html` file, so editors colour it and Git shows a normal difference.
- P2 White space counts in the comparison. Shopify prints it, and one published complaint was exactly about tools that hide it.
- P3 The 70% in A5 is a rough target: the research found that seven filters cover 82% of Horizon's files.

## Open decisions
None.

## Boundaries
Starts only after the gate before stage 6 and once an engine is chosen. Horizon's cases stay in the ignored folder because of its licence; committed cases use the small themes of this project.

## Checks
- The project's check command, the reference engine job and the reference-theme test pass.

## Steps
1. Cases, data types and errors with only standard Liquid (R1, R3, R4, R7, A2).
2. Running, approving and comparing (R2, R8, R9, A1, A7, A9).
3. Filters and tags, each with its documented cases (R5, R6, A3 to A6).
4. Speed and the documentation, including a section on testing with a coding agent: it may write cases, but a person approves the output (A8).

If it doesn't fit one session, merge after step 2 with the filters it has.

## Progress
Not started.

## Review
Not reviewed.

## References
- `insta` and Vitest for the approve cycle. `research/corpus/engine.md` for the filter counts and the need for `$type`.

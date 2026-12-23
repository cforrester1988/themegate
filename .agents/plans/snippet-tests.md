# Tests for snippets, blocks and sections (roadmap 16)

Status: draft
Repository: themegate · Branch: `feature/snippet-tests` from `main`
Verified against: the research, one rendered 300-line snippet and the plans it builds on, 2026-12-23
Specs: rendering.md, findings.md; a new `specs/tests.md` when it's merged
Integrate: automatically, once the checks and review pass

## Goal
A developer writes down what a snippet gets and approves what it prints, and `gate test` says when that changes. This catches wrong logic, which neither a static check nor a page render can: in one theme's history, 12 of 92 defects needed someone to say what was expected, and about half of those were in sections, blocks or templates. It fails if a test can pass on output Shopify wouldn't produce.

## Requirements
- R1 Cases are JSON files in the theme's root, in `tests/snippets/<name>/`, `tests/blocks/<name>/` or `tests/sections/<name>/`. Each names its data. The approved output is an `.html` file beside it.
- R2 Commands: `gate test` runs all cases or the ones named, and shows a readable difference for each failure. `gate test --approve` writes the output of named cases, or of all with `--all`.
- R3 A case's data is written as RN6 says. It can take an object from the sample store or from the theme's `tests/store/` by handle, and change single properties for this case.
- R4 A case for a section or a block can give settings and nested blocks, in the form a JSON template uses. What it leaves out gets the schema's default. The page parts are those of `gate render`.
- R5 Missing data is an error with the file and line, unless the snippet's `{% doc %}` marks the parameter as optional.
- R6 No unknown values: where `gate render` counts one (RN3), a test fails and names its cause. A test is a promise about exact output, so it can't hold a gap.
- R7 The date, language and currency are fixed as RN10 says, and a case can change them.
- R8 In CI, a missing approved file is a failure and nothing is ever written.
- R9 Results use the findings type, so JSON, GitHub output and exit codes work as they do for `check`.

## Acceptance criteria
- [ ] A1 The cycle (R1, R2): a new case fails as unapproved, passes once approved, and fails with a readable difference after the snippet changes. Shown by: a test.
- [ ] A2 Misspellings (R3, R5): one in the data, one in the snippet and one in a nested snippet each give an error with a line. Shown by: tests.
- [ ] A3 Unknown values (R6): an unsupported filter, and a property the data leaves out, fail by name, and the summary counts them apart. Shown by: tests.
- [ ] A4 Shared data (R3): a case that takes the sample store's product and changes its title. Shown by: a test.
- [ ] A5 Sections and blocks (R4): a section with two nested blocks and one setting left out, and a block on its own. Shown by: tests.
- [ ] A6 Languages and dates (R7): the same case in English and French, and on two dates. Shown by: a test.
- [ ] A7 CI (R8). Shown by: a test with `CI` set.
- [ ] A8 Speed: 100 cases in under a second, so that it can run after every edit. The engine's start, about a second, comes on top. Shown by: a timed run.
- [ ] A9 Reports (R9): a failed case, an unknown value and an unreadable case file give the right findings in JSON, with codes 1, 1 and 2. Shown by: tests.

## Out of scope
- Whole pages, carts that change, screenshots and browsers.
- New filters and tags: [rendering-base](rendering-base.md).
- Recording data from a store.

## Decisions
D31, D33, D35 from the decisions log.
- P1 Approved output is a separate `.html` file, so editors colour it and Git shows a normal difference.
- P2 White space counts in the comparison. Shopify prints it, and one published complaint was exactly about tools that hide it.
- P3 Approved output is for single cases only. For whole pages it would change with every edit and be approved unread.

## Open decisions
1. Whether this comes after [page-rendering](page-rendering.md), as recommended there in its second open decision. If it comes first, R4, A5 and the folders for blocks and sections are left out, and everything else stays.

## Boundaries
Starts once [rendering-base](rendering-base.md) is merged. Horizon's cases stay in the ignored folder because of its licence; committed cases use the small themes of this project.

## Checks
- The project's check command, the engine's scoring job and the reference-theme test pass.

## Steps
1. Cases, their data and their errors (R1, R3 to R7, A2 to A6).
2. Running, approving and comparing (R2, R8, R9, A1, A7, A9).
3. Speed and the documentation, including a section on testing with a coding agent: it may write cases, but a person approves the output (A8).

## Progress
Not started.

## Review
Not reviewed.

## References
- `insta` and Vitest for the approve cycle. [research/corpus/pages.md](../../research/corpus/pages.md) for the 92 defects by kind.

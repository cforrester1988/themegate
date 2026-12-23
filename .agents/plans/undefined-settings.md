# Undefined settings (roadmap 3)

Status: ready
Repository: themegate · Branch: `feature/undefined-settings` from `main`
Verified against: `theme-check` 0.2.0; the probe in `research/prototype/native-check/`; a text search of the private theme, 2026-12-23
Specs: checks.md (CK1 to CK11), findings.md (FN5, FN8, FN24 to FN26)
Integrate: automatically, once the checks and review pass

## Goal
Someone who renames a setting, or mistypes one, is told where the theme still reads a name that doesn't exist. Theme Check reports none of these. One wrong report on a reference theme would be a failure: the check is on by default, so it has to be right every time.

## Requirements
- R1 The check: `UndefinedSetting` behaves as CK1 to CK11 say, in the layout, templates, sections, blocks and snippets.
- R2 Settings model: the core knows every setting of the theme, with its scope, ID, type and the place it's defined, so later modules can use it. The core also returns every read of a setting with its scope, or with the reason it can't be decided. The check only turns those into findings, so that rename can use the same answers.
- R3 Hint: the closest defined name in the same scope is offered when it's a likely typo or when one name begins with the other.
- R4 Configuration and silencing: `enabled`, `severity`, `ignore`, the file's own `ignore` and `root`, and the disable comments work as FN24 to FN26 say.
- R5 Unchecked count: the summary shows how many settings reads were checked and how many weren't. The reasons are available to the JSON output later.
- R6 Broken input: a missing or unreadable `settings_schema.json`, or an unreadable section schema, gives unchecked reads and one entry in the run's problems, with code 2, never a flood of findings.

## Acceptance criteria
- [ ] A1 The 26 known cases (R1): exactly 22 on Horizon and 4 on Dawn, with file, line and name recorded as test data. Any extra finding is looked up by hand in the theme: if it's right, it's added with a note; if it's wrong, the check is fixed. Shown by: the reference-theme test, and a list of extras in Progress.
- [ ] A2 The private theme (R1): at least the 12 reads in `.agents/local.md`, and every other finding confirmed by hand. Shown by: the count found, confirmed and wrong, in Progress.
- [ ] A3 Every cell of the spec's table (R1): one small theme per cell, checked or unchecked as stated. Shown by: tests.
- [ ] A4 Its own `settings` (CK5): an argument from a caller, a `{% doc %}` parameter, an `assign`, a `capture` and a loop variable each silence the read. A snippet with none of them is checked. Shown by: tests.
- [ ] A5 Other names (CK6): `assign s = block.settings` then `s.missing` is reported; the same with `s` assigned again later isn't. Shown by: tests.
- [ ] A6 Brackets and deeper names (CK7, CK8): `settings['missing']` reported, `settings[name]` counted as unchecked, `settings.palette.anything` not reported when `palette` exists. Shown by: tests.
- [ ] A7 Section blocks (CK9): a setting defined by one of two block types passes, by neither is reported, and nothing is reported with `@theme` present. Shown by: tests.
- [ ] A8 Schemas as they really are (CK10, R6): comments, trailing commas, no schema at all, invalid JSON, and a missing `settings_schema.json`. Shown by: tests.
- [ ] A9 Text that isn't code (CK11): the same read inside a comment, `{% raw %}` and `{% doc %}` isn't reported. Shown by: tests.
- [ ] A10 Hints (R3): `button_text_case` suggests one of `button_text_case_primary` and `button_text_case_secondary`; a name like nothing else gets no hint. Shown by: tests.
- [ ] A11 Silencing (R4): each of the five ways in R4 works, and a config block named `UndefinedSetting` doesn't bother Shopify's own CLI. Shown by: tests, and one run of the CLI.
- [ ] A12 Speed: the overview's limits still hold. Shown by: timed runs.
- [ ] A14 Same silence as Shopify's (R4): for each form of the comments and of `ignore`, our check and one of Shopify's rules are silenced in exactly the same places. Shown by: a test that compares them.
- [ ] A13 Counts (R2, R5): on a small theme with a known number of reads, the checked and unchecked numbers add up to it, and each setting in the model points at its line in the schema. Shown by: tests.

## Out of scope
- Unused settings (D19), `visible_if`, preset keys, translation keys.
- Fixing a finding: that's [rename-setting](rename-setting.md).
- Working out which section renders a snippet.
- Liquid in asset files (`.css.liquid`, `.js.liquid`). The documentation says they aren't covered.

## Decisions
D9, D11, D12, D19, D26, D27 from the decisions log.
- P1 A section or block without a schema has no settings, so any read of its own settings is reported.
- P2 Severity is error, because the page always loses the value. Someone adopting the tool on an old theme uses the baseline.

## Open decisions
None.

## Boundaries
The private theme is read-only and its results stay out of tracked files (`.agents/local.md`).

## Checks
- The project's check command and the reference-theme test pass.
- The parity script still shows no differences for Shopify's own rules.

## Steps
1. The settings model, read from real schemas, with its problems and unknowns (R2, R6, A8, A13).
2. The check itself, one row of the spec's table at a time (R1, A3 to A7, A9).
3. Hints, configuration, silencing and the unchecked count (R3 to R5, A10, A11, A14).
4. The reference themes and the private theme, with every finding looked up (A1, A2, A12).

## Progress
Not started.

## Review
Not reviewed.

## References
- `research/corpus/types.md` describes the 26 cases, and names most of the files and lines.
- `research/prototype/property-check.rs` and `native-check/main.rs` found them. They cut the schema out of the file as text; the check should use the parser's tree.

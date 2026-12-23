# Undefined settings (roadmap 3)

Status: in review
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
- [x] A1 The 26 known cases (R1): exactly 22 on Horizon and 4 on Dawn, with file, line and name recorded as test data. Any extra finding is looked up by hand in the theme: if it's right, it's added with a note; if it's wrong, the check is fixed. Shown by: the reference-theme test, and a list of extras in Progress.
- [x] A2 The private theme (R1): at least the 12 reads in `.agents/local.md`, and every other finding confirmed by hand. Shown by: the count found, confirmed and wrong, in Progress.
- [x] A3 Every cell of the spec's table (R1): one small theme per cell, checked or unchecked as stated. Shown by: tests.
- [x] A4 Its own `settings` (CK5): an argument from a caller, a `{% doc %}` parameter, an `assign`, a `capture` and a loop variable each silence the read. A snippet with none of them is checked. Shown by: tests.
- [x] A5 Other names (CK6): `assign s = block.settings` then `s.missing` is reported; the same with `s` assigned again later isn't. Shown by: tests.
- [x] A6 Brackets and deeper names (CK7, CK8): `settings['missing']` reported, `settings[name]` counted as unchecked, `settings.palette.anything` not reported when `palette` exists. Shown by: tests.
- [x] A7 Section blocks (CK9): a setting defined by one of two block types passes, by neither is reported, and nothing is reported with `@theme` present. Shown by: tests.
- [x] A8 Schemas as they really are (CK10, R6): comments, trailing commas, no schema at all, invalid JSON, and a missing `settings_schema.json`. Shown by: tests.
- [x] A9 Text that isn't code (CK11): the same read inside a comment, `{% raw %}` and `{% doc %}` isn't reported. Shown by: tests.
- [x] A10 Hints (R3): `button_text_case` suggests one of `button_text_case_primary` and `button_text_case_secondary`; a name like nothing else gets no hint. Shown by: tests.
- [x] A11 Silencing (R4): each of the five ways in R4 works, and a config block named `UndefinedSetting` doesn't bother Shopify's own CLI. Shown by: tests, and one run of the CLI.
- [x] A12 Speed: the overview's limits still hold. Shown by: timed runs.
- [x] A14 Same silence as Shopify's (R4): for each form of the comments and of `ignore`, our check and one of Shopify's rules are silenced in exactly the same places. Shown by: a test that compares them.
- [x] A13 Counts (R2, R5): on a small theme with a known number of reads, the checked and unchecked numbers add up to it, and each setting in the model points at its line in the schema. Shown by: tests.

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
All steps are built.

| Theme | Reads checked | Unchecked | Findings | Beyond the known ones |
| --- | --- | --- | --- | --- |
| Horizon | 1,402 | 389 | 22 | 0 |
| Dawn | 1,602 | 189 | 4 | 0 |
| The private theme | 1,686 | 410 | 23, all confirmed, none wrong | 11 |

- A1, A2: each finding was looked up in the theme: the name at that place, the IDs in the schema it's compared with, and whether anything else sets the name before it. The 26 are in `tests/reference-findings`. The 11 on the private theme are block settings read through another name, which its rough list skipped.
- A3 to A10, A13: tests in `src/check/undefined_setting.rs` and `similar_name.rs`. A11, A14: `tests/own_checks.rs`, and a run of Shopify's CLI 5.2.4 with an `UndefinedSetting` block, which gave its usual findings and code.
- A13: the totals for Horizon and Dawn agree with a separate count of the text by a throwaway script.
- A12: Horizon 0.61 to 0.64 s and 89 MB, Dawn 0.38 to 0.41 s and 77 MB, the private theme 0.62 to 0.64 s and 95 MB.
- Why reads are unchecked: nearly always (342, 189 and 345) the settings come from the file that renders the snippet, or belong to something else, such as a color scheme. The rest is `section.settings` outside a section, and names in a variable.

Calls made by the implementer:
- A theme setting that starts with `checkout_` and isn't defined is unchecked (CK8a, new). Themes are known to read these without defining them. The cost is a missed typing mistake in such a name.
- The adapter turns each file into plain data, so the model doesn't see the syntax tree. Type tracking may need more from the tree later.
- A file that Shopify's parser refuses because of its HTML is read again for its Liquid alone. Its own reads stay unchecked (FN6), but what it passes to snippets counts. That needs `liquid-parser` as a direct dependency, at the same version and licence as before.
- Our checks read every Liquid file, also those the config ignores, because an ignored file can still pass `settings` to a snippet. Findings and counts leave ignored files out.
- With `{% include %}`, names go both ways between the files. `content_for`, `block` and `section` tags pass names on like `render`.
- `{% javascript %}` and `{% stylesheet %}` aren't looked at, because Shopify doesn't run Liquid in them.
- In a section, `block` counts as one of its blocks when it comes from `section.blocks`, also through `where`, `reject`, `first` or a number. From anywhere else it's unchecked.
- A Liquid file or folder that can't be read stops our checks with code 2, since any file can change what others mean. Two schemas in one file count as a broken schema.
- `enabled` that isn't true or false, and an `ignore` that isn't a list, end with code 2, as for Shopify's rules.
- A check that crashes is a problem with code 2, and the other findings are still printed.
- `strsim` (MIT) compares names for the hints. It was already built in through `clap`. A typing mistake is one letter in names of 4 to 7 letters and two in longer ones.
- `extends: theme-check:nothing` doesn't turn our check off (FN24): only its own block does.

Known limits:
- A theme setting that's gone from the schema but still has a value in `config/settings_data.json` is reported. Forum posts say Liquid may still print that value; Shopify's documentation doesn't settle it.
- When a tag couldn't be parsed, its reads count as one.
- The file has to be in the folder Shopify expects. `snippets/a/b.liquid` isn't looked at.

## Review
Not reviewed.

## References
- `research/corpus/types.md` describes the 26 cases, and names most of the files and lines.
- `research/prototype/property-check.rs` and `native-check/main.rs` found them. They cut the schema out of the file as text; the check should use the parser's tree.

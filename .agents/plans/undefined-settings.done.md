# Undefined settings (roadmap 3)

Status: done, merged in 0e84b30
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
| Horizon | 1,402 | 532 | 22 | 0 |
| Dawn | 1,602 | 189 | 4 | 0 |
| The private theme | 1,686 | 588 | 23, all confirmed, none wrong | 11 |

- A1, A2: each finding was looked up in the theme: the name at that place, the IDs in the schema it's compared with, and whether anything else sets the name before it. The 26 are in `tests/reference-findings`. The 11 on the private theme are block settings read through another name, which its rough list skipped.
- A3 to A10, A13: tests in `src/check/undefined_setting.rs` and `similar_name.rs`. A11, A14: `tests/own_checks.rs`, and a run of Shopify's CLI 5.2.4 with an `UndefinedSetting` block, which gave its usual findings and code.
- A4: also with the argument in a tag that Shopify's parser leaves as text, in a tag it doesn't know, and in an inline `{% snippet %}`.
- A13: a separate scan of the text finds no read that gate misses, on all three themes. What gate has beyond it are settings under another name, such as `block_settings`. Tests cover those as well.
- A12: Horizon 0.79 to 0.81 s and 88 MB, Dawn 0.49 to 0.58 s and 78 MB, the private theme 0.76 to 0.91 s and 95 MB, on a busy machine. Run in turns with the build from before the review's fixes, there was no difference.
- Why reads are unchecked: nearly always (485, 189 and 523) the settings come from the file that renders the snippet, or belong to something else, such as a color scheme. Static blocks cost no read on any of the three. The rest is `section.settings` outside a section, and names in a variable.

Calls made by the implementer:
- A theme setting that starts with `checkout_` and isn't defined is unchecked (CK8a, new). Themes are known to read these without defining them. The cost is a missed typing mistake in such a name.
- The adapter turns each file into plain data, so the model doesn't see the syntax tree. Type tracking may need more from the tree later.
- A file that Shopify's parser refuses because of its HTML is read again for its Liquid alone. Its own reads stay unchecked (FN6), but what it passes to snippets counts. That needs `liquid-parser` as a direct dependency, at the same version and licence as before.
- Our checks read every Liquid file, also those the config ignores, because an ignored file can still pass `settings` to a snippet. Findings and counts leave ignored files out.
- A tag that Shopify's parser left as text, or doesn't know, still counts for what it can set or pass, to any file unless its name is clear. In a tag the parser knows, those are the words written as a name: `x =`, `x in`, `x:`, `as x`, `capture x`. In one it doesn't know, every word is, because its syntax isn't known either.
- Shopify's rules say nothing about an unknown tag, a `tablerow` that ends in a comma, or Liquid in front matter or a doctype. A run could end with 0 while such code kept reads from being checked, so the line after the count names the first one.
- `['settings'].x` is checked like `settings.x`, since Liquid reads both the same way.
- With `{% include %}`, names go both ways between the files. `content_for`, `block` and `section` tags pass names on like `render`.
- `{% javascript %}` and `{% stylesheet %}` aren't looked at, because Shopify doesn't run Liquid in them.
- In a section, `block` counts as one of its blocks when it comes from `section.blocks`, also through `where`, `reject`, `first` or a number. From anywhere else it's unchecked.
- A Liquid file or folder that can't be read stops our checks with code 2, since any file can change what others mean. Two schemas in one file count as a broken schema.
- `enabled` that isn't true or false, and an `ignore` that isn't a list, end with code 2, as for Shopify's rules.
- A check that crashes is a problem with code 2, and the other findings are still printed.
- `strsim` (MIT) compares names for the hints. It was already built in through `clap`. A typing mistake is one letter in names of 4 to 7 letters and two in longer ones.
- `extends: theme-check:nothing` doesn't turn our check off (FN24): only its own block does.

Known limits:
- A theme setting that's gone from the schema but still has a value in `config/settings_data.json` is reported. Shopify's documentation doesn't say whether Liquid still prints that value.
- When a tag couldn't be parsed, its reads count as one.
- One tag that can't be read can leave `settings.x` unchecked in every snippet, block and section, when it passes `settings` or, in an unknown tag, only mentions it. A finding of Shopify's or the line after the count names the tag, unless the theme turned Shopify's syntax rules off. A syntax error that stops the whole file is named then as well.
- `[name].x` isn't counted, although `name` could hold `settings`.
- The file has to be in the folder Shopify expects. `snippets/a/b.liquid` isn't looked at.

## Review
Reviewed twice, the second time up to d85505e. The first round was on 4227842, 2026-12-23: a reviewer who read it, the reading part (CR7) included, and a verifier who ran it. All 49 findings on the three themes were right, and none of 96 renamed settings in Horizon and Dawn was missed. The second round found no new wrong report and two places that left too much unchecked, fixed afterwards:
- In a broken tag, words that are only values counted as names, so `color: settings.accent | default: 'red'` left every `settings.x` unchecked in all snippets, blocks and sections.
- `{% render block %}` counted as rendering every snippet, so the section seemed to have static blocks. Now only named snippets are followed, and any snippet for `{% include name %}`.

From the first round:

Wrong reports, fixed:
- An `{% include %}` that Shopify's parser left as text shared no names, and a broken `{% liquid %}` lost everything in it. Such code now counts for what it can set and pass (`effects.rs`), and so do tags that the parser doesn't know.
- Blocks from `section.blocks` in a section with a static block, and settings passed to an inline `{% snippet %}`: now unchecked.

Counts, fixed:
- Settings under a name that a caller passes on, or after a filter, were in neither number. They're unchecked now, 143 more on Horizon and 178 on the private theme.
- The verifier's totals were 4 lower on Horizon and 2 on Dawn. Its scan seems to have skipped reads in a range, such as `(1..section.settings.x)`: there are exactly that many. Four of the 10 on the private theme are the same; the other 6 weren't traced to a line.

Also fixed:
- An undecided read keeps its setting's name, and its place leaves out the quotes, for rename.
- A broken schema in a snippet, layout or template no longer ends the run with code 2.
- Messages for a byte order mark, a merge conflict, an empty schema and a missing file.
- A test that passed with a flood of findings now expects exact numbers.
- Read twice: the code for tags left as text has its own file, one loop now works out all names, and two small files were merged into others.

## References
- `research/corpus/types.md` describes the 26 cases, and names most of the files and lines.
- `research/prototype/property-check.rs` and `native-check/main.rs` found them. They cut the schema out of the file as text; the check should use the parser's tree.

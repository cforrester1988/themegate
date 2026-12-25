# Rename a setting (roadmap 11)

Status: on hold until following-values (21) is done, decided by the user on 2026-12-24
Repository: themegate · Branch: `feature/rename-setting` from `main`
Verified against: Shopify's documentation on settings and theme updates, and Horizon `4a79bff`, 2026-12-23
Specs: architecture.md (AR1, AR4); a new `specs/rename.md` when it's merged
Integrate: automatically, once the checks and review pass

## Goal
`gate rename setting` changes a setting's name everywhere in the theme at once, so none of the leftovers that `UndefinedSetting` finds are made in the first place. It would be a failure to break a file, or to let someone believe a live store follows along: Shopify treats a renamed setting as one deleted and another added with its default.

## Requirements
- R1 Command: `gate rename setting <scope> <old> <new>`, where the scope is `theme`, or a section or block file. A block defined inside a section is named as `sections/<file>.liquid#<block type>`.
- R2 Preview first: it prints every edit by file and line and writes nothing. `--write` makes the edits.
- R3 What it changes, for a setting in scope:
  - the `id` in the schema, and the schema's `default` and `presets`, nested blocks included;
  - reads in Liquid that `UndefinedSetting` can decide, `visible_if` expressions, and `{{ settings.x }}` references inside stored values;
  - values in `config/settings_data.json` (current and presets), JSON templates, section groups and `listings/` presets.
- R4 What it can't decide is listed, not changed, in two groups. The first is reads that may mean this setting: `settings[variable]`, `section.settings.x` in theme blocks, `block.settings.x` where shared blocks are allowed, names that were assigned twice, reads in snippets that receive the settings, bare `{{ x }}` names in theme blocks, `{% block %}` arguments and Liquid in asset files. If there are any, `--write` also needs `--accept-unresolved`. The second is every other place where the old name occurs as a word, such as in JavaScript or CSS, which is only shown. A name that's known to belong to another setting is in neither.
- R5 Refusals, with code 2 and no edits: the new name exists in that scope, the old one doesn't, the new name isn't valid, a file that would change can't be read, a saved value already exists under the new name, or a file that would change isn't recorded in Git as it stands. A theme outside Git is refused for writing.
- R6 Files stay as they were apart from the name: spacing, order, comments, line endings and the header Shopify puts on its JSON files.
- R7 All or nothing: the new files are prepared beside the old ones and swapped in at the end. If one fails, the others are put back.
- R9 Nothing is skipped in silence: the `ignore` list and silencing comments hide findings, not places to rename.
- R8 Warnings, every time: a live store keeps its own copy of the JSON files, so pull them first and publish the code and the JSON together; translations made in Shopify are attached to the old setting and may be lost. Renaming `heading`, `title` or `text` can also change a block's name in the editor.

## Acceptance criteria
- [ ] A1 Probe (R3, R4): on a copy of Horizon, renaming one global, one section and one theme block setting leaves no new finding from `gate check` or Shopify's rules, and every place where the old name remains is listed or belongs to another setting. Shown by: both checks and a text search, before and after.
- [ ] A2 There and back (R6): renaming, committing and then renaming back gives byte-for-byte the same files. Shown by: Git shows no difference, on Horizon and Dawn, for 20 settings of each scope chosen by a fixed rule.
- [ ] A3 Same name elsewhere (R1, R3): a section's `heading` is renamed and the same name in another section, a block and the theme settings isn't. Shown by: a test.
- [ ] A4 Preview (R2): writes nothing. Shown by: a test comparing the folder.
- [ ] A5 Each refusal (R5) and each kind of unresolved read (R4). Shown by: tests.
- [ ] A6 A failure halfway (R7): with the last swap made to fail, every file ends as it began. Shown by: a test.
- [ ] A7 JSON as Shopify writes it (R6): a header comment, French text and escaped characters survive. Shown by: a test.
- [ ] A9 Silenced places (R9): a read in an ignored file and one behind a disable comment are both renamed. Shown by: a test.
- [ ] A8 Warnings (R8) are in the preview and after writing. Shown by: a test.

## Out of scope
- Changing anything in a store, or fetching its files.
- Renaming snippets, sections, blocks, translation keys or metafields.
- Changing a setting's type or its value.
- Colour scheme definitions and roles inside a colour setting.

## Decisions
- P1 Preview by default, because the command touches many files and the JSON templates hold a merchant's own content.
- P2 If the probe finds that Horizon needs `--accept-unresolved` for most settings, stop after step 1 and report: the command would then promise more than it does, and `UndefinedSetting` already finds the leftovers.
- P3 Deferred: what a store does with a value whose setting is gone isn't documented, and two forum reports disagree. The default is the warning in R8, worded as a possible loss. A test on a throwaway development store would settle it and needs the user's yes; it can come later.

## Open decisions
None.

## Boundaries
Try it only on copies of the reference themes in ignored folders, each its own Git repository, since writing needs one. Never on the private theme, and never with `--write` there.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Probe: the preview for the three kinds of setting on a copy of Horizon, reviewed before going on. Stop as P2 says if it doesn't hold (R1 to R4, A1, A3, A4).
2. Writing, exact files and putting them back (R6, R7, A2, A6, A7).
3. Refusals and warnings (R5, R8, R9, A5, A8, A9), then the documentation page and the spec.

## Progress
Step 1, the preview, is built on `feature/rename-setting` (`534bf75`), not reviewed and not merged. That branch's copy of this plan has the details.

The probe tried 24 settings of each kind on Horizon and on Dawn. No setting was missed, but on Horizon all 72 had places in R4's first group, and on Dawn 13 of 72. The cause is `settings[key]` in shared snippets, so P2 applies. [Following-values](following-values.done.md) works out which names such a key can hold. By a rough estimate that settles every theme setting on Horizon, but only about a quarter of the section and block settings.

Next, once 21 is merged: bring the branch up to date and count again. If the numbers hold, `--write` is for theme settings only. If not, ask the user whether to keep the preview or drop the command.

## Review
Not reviewed.

## References
- https://shopify.dev/docs/storefronts/themes/store/success/updates says a changed ID "should be avoided".
- The settings model and the rules for which reads can be decided come from [undefined-settings](undefined-settings.done.md).

# Following values (roadmap 21)

Status: done, merged into `main` on 2026-12-25 (0e1c0be)
Repository: themegate · Branch: `feature/following-values` from `main`
Verified against: the same prototype, which followed 215 of 285 `.value` reads on one real theme, 2026-12-23
Specs: checks.md (CK2, CK13, CK15)
Integrate: automatically, once the checks and review pass

## Goal
Most reads the prototype couldn't decide had two causes: a snippet that doesn't declare its parameters, and a key put together while the page renders, such as `size | append: '_label'`. This decides the ones that can be proven from the files, so the definition checks reach more code without guessing.

## Requirements
- R1 Parameters from callers: a parameter without a `{% doc %}` type has the types its callers pass, through every form of `render` and through several snippets. Every caller counts: if the type passed by even one can't be told, the parameter is unknown, with that caller as the reason. No caller is ever ignored.
- R2 A caller that can't be listed, such as an app or a dynamic `include`, counts as unknown.
- R3 Declared types win. A parameter declared only as a metaobject or `object` may be narrowed by its callers.
- R4 Known text: a name that can only hold a few written-out texts keeps them, through assignments, `split` lists, loops, `append`, `prepend` and `case`. A key made from them is checked for each text, and the message names the one that fails.
- R5 Limit: about 50 texts for one name, a rough target. Past it the key is unknown, with that as the reason. A longer list is more likely store content than code.
- R6 Items keep their type through filters that only reorder or select, such as `sort_natural`, `where` and `reverse`.
- R7 Loops of snippets that call each other end, with the same answer whatever the file order.

## Acceptance criteria
- [x] A1 Callers (R1 to R3): agreeing, disagreeing, one unknown, nested, and no caller at all. Shown by: tests.
- [x] A2 Keys (R4, R5): several known sizes with one missing field gives one report that names it; a key from a setting, and one with more texts than the limit, stay unchecked. Shown by: tests.
- [x] A3 Filters and cycles (R6, R7). Shown by: tests.
- [x] A4 Coverage (R1, R4): the share of decided reads before and after, on the reference themes and the private one, with no wrong report added. Shown by: figures in Progress, private ones in the local log.
- [x] A5 Speed (R7): the overview's limits hold. Shown by: timed runs.

## Out of scope
- Text that comes from settings, products or translations.

## Decisions
- P1 The prototype ignored unknown callers when the known ones agreed. That found more, but it's a guess, which the overview rules out. The strict rule stays even if A4 shows a smaller gain.

## Open decisions
None.

## Boundaries
None beyond the repository's own.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Filters and known text (R4 to R6, A2).
2. Callers (R1 to R3, R7, A1, A3).
3. Coverage and speed (A4, A5).

## Progress
All three steps are built and checked, and the findings of the first review are fixed.

### Counts
All five checks that use types on, with a definitions file written by hand for the metafields that the public themes read. No theme has a new report, and none is gone. Before is `ea8aa09`, step 1 is filters and known text, now is with callers. Each cell has checked / unchecked.

| Theme | Check | Before | After step 1 | Now |
| --- | --- | --- | --- | --- |
| Horizon | `UnknownProperty` | 1367 / 1594 | 1367 / 1560 | 1510 / 670 |
| | `UnknownObjectProperty` | 1281 / 0 | 1315 / 0 | 1696 / 3 |
| Dawn | `UnknownProperty` | 1479 / 1039 | 1485 / 1001 | 1535 / 711 |
| | `UnknownObjectProperty` | 2161 / 5 | 2190 / 5 | 2367 / 30 |
| KS BootShop | `UnknownProperty` | 745 / 345 | the same | 868 / 76 |
| | `UnknownObjectProperty` | 494 / 0 | the same | 529 / 0 |
| Skeleton | all | | the same | the same |
| The private theme | `UndefinedMetafield` | 26 / 8 | 26 / 8 | 33 / 1 |
| | `UndefinedMetaobject` | 184 / 4 | 201 / 4 | 330 / 10 |
| | `MetafieldValue` | 119 / 66 | 124 / 70 | 272 / 169 |
| | `UnknownProperty` | 1647 / 2336 | 1649 / 2253 | 1801 / 951 |
| | `UnknownObjectProperty` | 1736 / 3 | 1800 / 3 | 2399 / 6 |

- On Horizon, Dawn and KS BootShop the metafield checks count the same as before.
- No check decides fewer reads. The two property checks count fewer reads in all, on Horizon about 360. Nearly all of those are reads of settings that a snippet gets, which belong to `UndefinedSetting`, so they were counted twice until now.
- Where a check leaves more unchecked, that's code it didn't recognise before, such as a comparison with a metafield that a snippet gets.
- What's left in `UnknownProperty` on Horizon: 323 because a file passes something unknown, 139 that Shopify's list doesn't describe, 137 whose `{% doc %}` says too little. On Dawn 247 for the type of a setting, 247 for a `{% doc %}`, 184 for Shopify's list. On the private theme 344, 168 for the list, 139 for a `{% doc %}`. The unclear values that leave something unchecked come from 20 arguments on Horizon, 1 on Dawn and 29 on the private theme.
- The 9 more places in `MetafieldValue` after step 1 are all in entries of metaobjects that a loop takes from a sorted list. 5 are decided: comparisons with `blank`, and loops over a list with `.value`. 4 are unchecked, because they compare with a variable or a changed value.
- On 76 other public themes, with only the two property checks: `UnknownProperty` 116,536 / 114,345 to 122,444 / 73,039, `UnknownObjectProperty` 111,183 / 527 to 141,098 / 1,724. One report is new and right, none is gone. The 37% that object-properties counted was on 100 themes that aren't on record, so it can't be counted again.

### Trial with choices
Each of 73 choices in the private theme's definitions removed in turn: 15 reports for 11 choices, where it was 9 for 5, and none about anything else. Another 36 comparisons with 17 of the choices, on 30 lines, are recognised as wrong but left unchecked, because they stand in a condition or a loop of a snippet (D42). That's what the simple rule costs. Going by the code, a rule for only the conditions that read a parameter would report at most 8 of them. Counting code that only asks if there's a value as unchecked costs nothing more, here or in the reads of the five themes.

### Settings behind a key in brackets
| Read from | Reads on Horizon | Every text known | Settings of this kind behind another key |
| --- | --- | --- | --- |
| Theme settings | 8 | 8 | 0 of 133 |
| Section settings, in sections and blocks | 7 | 5 | 42 of 437, all of the header |
| Block settings | 1 | 1 | 0 of 1,069 |
| Settings that a snippet gets under a name of its own | 4 | 4 | none, but for one of them it isn't known whose settings they are |

The two that stay open are `background_color_` with a value from a setting after it. Dawn has no such key. So [rename-setting](rename-setting.md) can settle more than the quarter of the section and block settings that it expects.

`UndefinedSetting` doesn't use known texts. A trial that did would decide 9 of the 15 computed keys on Horizon, 11 of 32 on the private theme and none of 2 on KS BootShop, without a report. It costs 0.1 s of user time more on Horizon, 0.15 s on Dawn and 0.4 s on the private theme, because the types are then worked out in every run.

### Speed
`1808c1f` against `ea8aa09`, which also lacks what `main` got since then. Medians of 7 runs each, 15 for Horizon with types and 3 for the last three themes, old and new in turn, at a lowered priority on a busy computer, with a load of 2 to 10. Each cell is before / now.

| Theme | Checks | User time in s | Wall time in s | Memory in MB |
| --- | --- | --- | --- | --- |
| Horizon | default | 1.02 / 1.06 | 0.70 / 0.72 | 87 / 89 |
| | with types | 1.10 / 1.21 | 0.76 / 0.88 | 87 / 89 |
| Dawn | default | 0.61 / 0.61 | 0.58 / 0.51 | 76 / 77 |
| | with types | 0.49 / 0.52 | 0.46 / 0.50 | 76 / 77 |
| The private theme | default | 1.09 / 1.09 | 0.71 / 0.71 | 95 / 97 |
| | with types | 1.31 / 1.41 | 0.89 / 0.98 | 97 / 100 |
| Balx | property checks | 3.11 / 2.76 | 3.09 / 2.73 | 88 / 90 |
| biblesocks | property checks | 24.54 / 26.04 | 24.51 / 26.13 | 119 / 134 |
| Ickle-Bubba | with types | 11.88 / 6.50 | 11.45 / 6.09 | 696 / 700 |

All three themes with a limit in the overview stay below it. Horizon with all checks on types is the closest to its 1 s. An earlier 7 runs at the same commit gave a median of 1.00 s there, against 0.80 s before, but the least processor time was the same for both builds, so that's the load. The last three are public themes with much code from page builders.

### Deliberate breaks
The code for callers, for `replace` and for questions was broken on purpose in 149 ways, each against all tests. The ones that no test noticed got a test, or the code went because it had no effect. Two are left that no small theme shows:
- The most rounds over the callers (`MAX_ROUNDS` in `callers.rs`). A small theme did reach it: two snippets that render each other swapped the order of their types in every round. Types and texts from callers have a fixed order now, and the limit on texts ends every other case we know.
- That the snippet's own answer wins for a comparison or a loop (`is_open` in `with_callers.rs`). It only matters when following the file with its callers takes too many rounds, and without them doesn't.

Two mistakes in how `{% include 'media' %}` passes on the file's own variable `media` came up on the way, and both are fixed. For a list the snippet gets the items, so `media.alt` isn't missing. And that variable is set last, so it wins over an argument, as in `{% include 'media', media: product %}`.

### Comparison with Shopify's CLI
`scripts/parity.py` shows no differences on Horizon (50 findings), Dawn (27) and the private theme (52).

### Shown by
- A1: `src/core/model/typing/caller_tests.rs` and `src/check/from_callers.rs`, with code in settings and shared names, and through the command in `tests/own_checks.rs`.
- A2: tests in `src/check/undefined_metafield.rs`, `undefined_metaobject.rs`, `property_reads.rs` and `src/core/model/typing/text_tests.rs`, and through the command in `tests/own_checks.rs`.
- A3: `src/core/model/typing/tests.rs` for filters, `caller_tests.rs` for snippets that render each other, with the files in different orders.
- A4: the counts above, and the trial with choices.
- A5: the table under Speed.

### Calls made by the implementer
- The code in a setting is a caller of its own, with its own names, instead of a list of arguments: a "Custom Liquid" section can assign a name and then `include` the snippet. The files' own names don't take part in it, so `UndefinedSetting` counts as before.
- In an app's extension, a block's setting that an `include` shares is unknown, as it is in the block itself.
- `gate definitions import` reads past a byte order mark (`c29af17`). That was left over from definition-values and isn't part of this plan's goal.
- A text that doesn't exist is reported only when every text surely gets to the read, and the rest is unchecked (CK16 has the cases). Any condition around the read counts as one that can rule a text out, also `{% if product.available %}`: telling them apart takes more code than it gives.
- A read with several texts stays one read in the count and gives one report, which names all the wrong texts.
- `first`, `last` and `find` give one of the items, though R6 only names filters that give a list.
- A text that grows in a loop, as in `assign all = all | append: size`, is unknown after the second round. Otherwise each round would add a text up to the limit.
- `replace` and `replace_first` are followed too, though R4 doesn't name them. Horizon builds all its keys of theme settings that way.
- A `{string}` parameter takes what the callers pass. It was unknown because the word doesn't prove a text, and the callers do say what it is.
- `{% assign x = item.author %}` counts as asking if there's a value when the file asks for `x`. A `{% capture %}` doesn't, and neither does `item.count > 0`.

## Review
First review, of 3a414d4. Three ways in which a caller was still ignored, all fixed: code in settings counted only for its written arguments, a name that an `include` shares or a `render` leaves out was taken for nothing where Shopify has it in a tag, and `include kind with product` passed nothing. Also fixed: two snippets that render each other never settled, the output listed arguments that left nothing unchecked, a `settings_data.json` that can't be opened counted as missing, and the default of a `liquid` setting wasn't looked at. Then 78 small themes with one more caller, each a way to make a report wrong: before the fixes 36 of them had a wrong report, now none has.

# Following values (roadmap 21)

Status: ready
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
- [ ] A1 Callers (R1 to R3): agreeing, disagreeing, one unknown, nested, and no caller at all. Shown by: tests.
- [x] A2 Keys (R4, R5): several known sizes with one missing field gives one report that names it; a key from a setting, and one with more texts than the limit, stay unchecked. Shown by: tests.
- [ ] A3 Filters and cycles (R6, R7). Shown by: tests.
- [ ] A4 Coverage (R1, R4): the share of decided reads before and after, on the reference themes and the private one, with no wrong report added. Shown by: figures in Progress, private ones in the local log.
- [ ] A5 Speed (R7): the overview's limits hold. Shown by: timed runs.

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
Step 1, filters and known text, is built. Callers (step 2) and the final figures (step 3) are left.

### Counts after step 1
All five checks that use types on, with a definitions file written by hand for the metafields that the public themes read. No theme has a new report, and none is gone. Before is `ea8aa09`.

| Theme | Check | Checked before | Checked now | Unchecked before | Unchecked now |
| --- | --- | --- | --- | --- | --- |
| Horizon | `UnknownProperty` | 1367 | 1367 | 1594 | 1560 |
| | `UnknownObjectProperty` | 1281 | 1315 | 0 | 0 |
| Dawn | `UnknownProperty` | 1479 | 1485 | 1039 | 1001 |
| | `UnknownObjectProperty` | 2161 | 2190 | 5 | 5 |
| KS BootShop | all | | the same | | the same |
| Skeleton | all | | the same | | the same |
| The private theme | `UndefinedMetaobject` | 184 | 201 | 4 | 4 |
| | `MetafieldValue` | 119 | 124 | 66 | 70 |
| | `UnknownProperty` | 1647 | 1649 | 2336 | 2253 |
| | `UnknownObjectProperty` | 1736 | 1800 | 3 | 3 |

Nearly all of it comes from filters such as `sort` and `where`. The four more unchecked in `MetafieldValue` weren't counted before.

### Settings behind a key in brackets, on Horizon
| Read from | Reads | Every text known | With `replace` followed too |
| --- | --- | --- | --- |
| Theme settings | 8 | 0 | 8 |
| Section settings, in sections and blocks | 7 | 5 | 5 |
| Block settings | 1 | 1 | 1 |
| Settings that a snippet gets under a name of its own | 4 | 2 | 2 |

Dawn has none. The two section reads that stay open build their key from a setting. All theme settings are read as `'type_size_[font_size]' | replace: '[font_size]', font_size`, and R4 doesn't name `replace`.

### Shown by
- A2: tests in `src/check/undefined_metafield.rs`, `undefined_metaobject.rs`, `property_reads.rs` and `src/core/model/typing/text_tests.rs`, and through the command in `tests/own_checks.rs`.

### Calls made by the implementer
- A text that doesn't exist is reported only when every text surely gets to the read, and the rest is unchecked (CK16 has the cases). Any condition around the read counts as one that can rule a text out, also `{% if product.available %}`: telling them apart takes more code than it gives.
- A read with several texts stays one read in the count and gives one report, which names all the wrong texts.
- `first`, `last` and `find` give one of the items, though R6 only names filters that give a list.
- A text that grows in a loop, as in `assign all = all | append: size`, is unknown after the second round. Otherwise each round would add a text up to the limit.
- `UndefinedSetting` doesn't use known texts yet.

## Review
Not reviewed.

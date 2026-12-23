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
- [ ] A2 Keys (R4, R5): several known sizes with one missing field gives one report that names it; a key from a setting, and one with more texts than the limit, stay unchecked. Shown by: tests.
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
Not started.

## Review
Not reviewed.

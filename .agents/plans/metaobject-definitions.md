# Metaobject definitions (roadmap 19)

Status: ready
Repository: themegate · Branch: `feature/metaobject-definitions` from `main`
Verified against: Shopify's `TypeSystem.ts` at `2c67a54`, and a throwaway prototype on one real theme, 2026-12-23
Specs: checks.md (CK1, CK2, CK4, CK12, CK13)
Integrate: automatically, once the checks and review pass

## Goal
Themes keep whole records in metaobjects: authors, locations, size charts. A renamed field there prints nothing, and Shopify's tools don't look. `author.biograpy` is reported here, however the theme got hold of `author`. It catches misspelled fields and code left behind by a rename. The private theme's 92 recorded defects include neither.

## Requirements
- R1 The check: `UndefinedMetaobject` reports a type with no definition and a field its type doesn't have, as a warning, off by default until it passes the precision test in A6.
- R2 Every way in: `metaobjects.<type>.<handle>`, `metaobjects.<type>[handle]`, `metaobjects[type]` with a known name, loops over `.values`, a metafield or field that references a metaobject, lists of references, and settings of type `metaobject` or `metaobject_list`.
- R3 Metaobject templates: `metaobject` has the template's type in the template itself. It also has it in a section that has no presets and is used only by templates of that one type. A section with presets can be added to other templates in the theme editor, which the files don't show, so `metaobject` is unknown there, with that as the reason. It's unknown in a section no template uses, too.
- R4 Schemas: a setting whose `metaobject_type` has no definition is reported.
- R5 `system` and its documented properties are always allowed.
- R6 Mixed references: a reference that allows several types is one of them, and a field is reported only if none has it. A reference without a known target is unknown, never a type of its own.

## Acceptance criteria
- [ ] A1 Every way in (R1, R2): one right and one wrong field for each. Shown by: tests.
- [ ] A2 Templates (R3): one type, two types sharing a section, a section with presets, and a section no template uses. Shown by: tests.
- [ ] A3 Schemas, `system` and mixed references (R4 to R6). Shown by: tests.
- [ ] A4 The private theme (R1): its reports are counted with the public themes', under the same limit, and each wrong one is fixed or explained before the merge. Shown by: totals in the local log.
- [ ] A6 Precision (R1): same method and limits as object-properties A2, on the same four public themes, with definition files written by hand for the names they read. With no reports there, it stays off. Shown by: the table of reports in Progress.
- [ ] A5 Changed definitions (R1): on a small theme, removing a field and changing a type each report every place that reads it. Shown by: tests.

## Out of scope
- Whether an entry with a given handle exists: that's store content, not a definition.

## Decisions
D22, D28 from the decisions log.

## Open decisions
None.

## Boundaries
The private theme is read-only and its results stay out of tracked files.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. The types and every way in (R2, R5, R6).
2. The check, templates and schemas (R1, R3, R4, A1 to A3, A5).
3. Precision and the private theme (A4, A6).

## Progress
Not started.

## Review
Not reviewed.

## References
- `Type::Metafield` drops a definition's targets and choices. This item and [definition-values](definition-values.md) extend it.
- In a real result, a metafield's allowed targets name `shopify--…` metaobject types that aren't among the metaobject definitions, so a missing `shopify--` type has to be unknown, like `app--`.
- `Definitions::conflicts` leaves out metaobjects, because no check read them. This item has to add them (DF2).

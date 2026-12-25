# Metaobject definitions (roadmap 19)

Status: done, merged in b980f9f. The check is off by default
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
- [x] A1 Every way in (R1, R2): one right and one wrong field for each. Shown by: tests.
- [x] A2 Templates (R3): one type, two types sharing a section, a section with presets, and a section no template uses. Shown by: tests.
- [x] A3 Schemas, `system` and mixed references (R4 to R6). Shown by: tests.
- [x] A4 The private theme (R1): its reports are counted with the public themes', under the same limit, and each wrong one is fixed or explained before the merge. Shown by: totals in the local log.
- [x] A6 Precision (R1): same method and limits as object-properties A2, on the same four public themes, with definition files written by hand for the names they read. With no reports there, it stays off. Shown by: the table of reports in Progress.
- [x] A5 Changed definitions (R1): on a small theme, removing a field and changing a type each report every place that reads it. Shown by: tests.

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
All steps are built. `UndefinedMetaobject` stays **off by default**: the four public themes don't read a single metaobject, so A6 shows nothing about how precise it is.

### Count on the four public themes
With all four checks that use types on, and a definitions file written by hand for the metafields they read. Its list of metaobjects is empty, because a search for `metaobject` in the themes finds only one line of documentation, in Horizon.

| Theme | Reports | Types and fields checked | Unchecked |
| --- | --- | --- | --- |
| Horizon | 0 | 0 | 0 |
| Dawn | 0 | 0 | 0 |
| Skeleton | 0 | 0 | 0 |
| KS BootShop | 0 | 0 | 0 |
| The private theme, definitions from its store | 0 | 184 | 4, all with a computed name |

The other three checks give the same reports on these as before.

Two trials on a copy of the private theme with changed definitions:
- Each of 178 fields removed in turn: 105 reports for 51 fields, and none for another field or type. A text search found no read that should have been reported and wasn't, apart from the known limits below.
- Four types renamed in turn: 23 reports, at every place in the code, the schemas and the template's name.

### Shown by
- A1, A2, A3: tests in `src/check/undefined_metaobject.rs`, and for `count` and `system` in `src/check/property_reads.rs`. A5: `a_changed_definition_reports_every_place_that_reads_it` there, and the trials. A4: `target/scratch/private-reports.md`.
- Through the command, with the check alone and with the others: `tests/own_checks.rs`.

### From Shopify's documentation
Read on 2026-12-24.
- `metaobjects.<type>` has `values` and `values_count`, and any other name is a handle. A field of an entry is a metafield: it's printed directly or read with `.value`.
- A list of references has a `count` and can be looped over. A `metaobject_list` setting is an array that has a `count` too.
- Templates are `templates/metaobject/{type}.json`, and alternate ones add a suffix after a dot. A template for one market leaves out what it shares with its parent.
- The theme editor connects a block's setting with `closest.metaobject[<type>]`, which gives one entry.
- `product_review` is a standard type without `shopify--`, and a setting can use a standard type that the store didn't turn on.

### Calls made by the implementer
- A template in `templates/metaobject` whose type isn't defined is reported once, at its first line. Otherwise all reads in it would silently become unchecked after a type is renamed.
- After a type that isn't defined, its fields are unchecked. So one wrong type is one report for each place that names it.
- A metafield whose definition points to a type that isn't in the file isn't reported: the mistake isn't in the theme.
- `metaobject` in a section that templates of two types use is unknown, as R3 says, and not one of the two.
- `metaobjects[type]` is unknown when `type` is a variable, also after `assign type = 'author'`. Known texts come with [following-values](following-values.done.md).
- `product_review` counts as Shopify's own, like `shopify--`.
- Items of a list of references that are read with `first`, `last` or a number count as entries, though Shopify only documents the loop. If they give anything, it's an entry.
- A name that only exists under `system`, such as `handle`, gets a hint that says so.
- Files that disagree on a field now end the run with code 2 when any of the four checks is on.

### Known limits
- What a snippet reads from an entry that it gets as a parameter is only counted when its `{% doc %}` or, since [following-values](following-values.done.md), every file that renders it says that it's a metaobject. Entries behind a computed field aren't followed, unless its name is put together from written texts.
- `{{ section.settings.author.name.value }}` in a JSON template, presets, and `default` values aren't looked at.
- Whether a loop over `metaobjects.author`, without `.values`, gives anything isn't documented, so what is read in it is unchecked.
- `{{ author.handle }}` is reported when the type has no such field, because Shopify's object list has only `system` on `metaobject`. Nobody has seen what it prints. Print it once in a development store before the check goes on by default.

## Review
Reviewed at `8c5406c` by someone who hadn't built it. Fixed in `43986b3`: a section was given the type of one template although code that can't be read may use it on another, which could make a wrong report, and what is read in a loop over `metaobjects.author` without `.values` wasn't counted.

Timed on 2026-12-24 beside other work, best of 10, with this check and the three others for types on, against all four off: Horizon 0.75 and 0.78 s, Dawn 0.51 and 0.49 s, with the same memory. A theme with 1,102 Liquid files takes 15.2 s instead of 6.5, and 13.8 with the three other checks alone.

## References
- `Type::Metafield` drops a definition's targets and choices. This item and [definition-values](definition-values.done.md) extend it.
- In a real result, a metafield's allowed targets name `shopify--…` metaobject types that aren't among the metaobject definitions, so a missing `shopify--` type has to be unknown, like `app--`.
- `Definitions::conflicts` leaves out metaobjects, because no check read them. This item has to add them (DF2).

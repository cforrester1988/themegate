# Metafield definitions (roadmap 9)

Status: done, merged in 8d183ed. The check is off by default
Repository: themegate · Branch: `feature/metafield-definitions` from `main`
Verified against: `Shopify/theme-tools` at `2c67a54` (`context-utils.ts` and `TypeSystem.ts`), Shopify CLI's `metafields-pull.ts`, and the shape of one real definitions file, 2026-12-23
Specs: checks.md (CK1, CK2, CK4)
Integrate: automatically, once the checks and review pass

## Goal
A developer who reads `product.metafields.custom.lead_tme` is told that the store has no such definition. Shopify has had an open issue for this since 2024. The definitions come from the files described in [definition-sources](definition-sources.done.md), so a check run needs no login. It catches a misspelled name, and code left behind when a definition is renamed. The private theme's 92 recorded defects include neither, so the check has to earn its place.

## Requirements
- R1 This branch adds the `Definitions` block (definition-sources R5); the reader and the model already exist. Definitions come from the files listed in the `Definitions` block, as definition-sources says, or from `.shopify/metafields.json` when none is named.
- R2 The check: `UndefinedMetafield` reports a namespace and key that has no definition for that kind of object, as a warning. It's off by default until it passes the precision test in A9.
- R3 Types: a metafield's `value` has the type of its definition, so `UnknownProperty` and `UnknownObjectProperty` work beyond it. The mapping is Shopify's. A read of `metafields.custom.x` doesn't know yet whether it came from a product or a variant, so the type model has to keep that. A missing definition stays unknown there, or both this check and `UnknownObjectProperty` would report it.
- R4 When to stay quiet: no file, a kind of object that wasn't read, and a key or namespace held in a variable are all unchecked. In Shopify's own file an empty list also counts as not read, because its CLI writes one when a fetch failed.
- R5 Metaobjects are unknown until [metaobject-definitions](metaobject-definitions.done.md).
- R6 The message gives the file's name and the store or app it came from, and says to save and import the definitions again. A file holds what one store had on one day, so a missing definition may also mean an old file.
- R7 Namespaces to skip: `ignoreNamespaces` lists the ones another app defines, such as `reviews`. Reads there are counted as unchecked.
- R8 JSON templates: a metafield connected to a setting in a template or section group is checked the same way.

## Acceptance criteria
- [x] A1 The check (R2): a misspelled key, a misspelled namespace, a key defined on variants but read on a product, and the bracket form `metafields['my-app']['key']`. Shown by: tests.
- [x] A2 Staying quiet (R4): no file, an empty list, a customer's metafield, a variable key, and broken JSON, which gives one problem and code 2 only when the check is on. Shown by: tests.
- [x] A3 Types (R3): one definition of each type in Shopify's mapping, a list, and an unlisted type, which is unknown. Shown by: tests.
- [x] A4 Plain text lists (R3): `list.single_line_text_field` is a list of text. Shown by: a test. Shopify's code makes it unknown by accident: `url_reference` maps to text, so text lands in its list of reference types. This is a listed difference from the port.
- [x] A8 Skipped namespaces and JSON templates (R7, R8): a skipped, a defined and an undefined one each. Shown by: tests.
- [x] A9 Precision (R2): same method and limits as object-properties A2, on the same four public themes, with definition files written by hand for the names they read. With no reports there, it stays off. Shown by: the table of reports in Progress.
- [x] A5 The private theme (R2): its reports are counted with the public themes', under the same limit, and each wrong one is fixed or explained before the merge. Shown by: totals in the local log.
- [x] A6 A committed copy (R1): with a tracked file in the `Definitions` block, a fresh clone gives the same findings as the developer's folder. Shown by: doing it once with a small theme.
- [x] A7 Metaobjects and the message (R5, R6): a field read from a metaobject is unchecked with its own reason, and a report names the file and what to do. Shown by: tests.
- [x] A10 Shopify's CLI (R1): `shopify theme check` still runs on a theme with the block, with the same findings as without it. Shown by: one run of the CLI.

## Out of scope
- Fetching definitions: definition-sources.
- Metaobject fields: metaobject-definitions.
- Definitions in an app's TOML file: [app-definitions](app-definitions.md).

## Decisions
D12, D22, D28 from the decisions log.
- P1 The `Definitions` block exists because Shopify's CLI tells Git to ignore the whole `.shopify` folder. Without a committed copy, CI would check less than the developer's machine does.

## Open decisions
None.

## Boundaries
No store is contacted. The private theme's definitions aren't copied into this repository.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Read the `Definitions` block, and Shopify's own file into the model from definition-sources, with its unknowns (R1, R4, R5, A2, A10).
2. Types (R3, A3, A4).
3. The check, its message and the private theme (R2, R6 to R8, A1, A5 to A9). Confirm first how a JSON template writes a connected metafield.

## Progress
All steps are built. `UndefinedMetafield` stays **off by default**: the public themes gave no reports, so nothing was shown.

### Count on the four public themes
With definition files written by hand for the names they read, for `reviews`, `shopify.disclosure` and three namespaces of apps. All three checks that use types were on.

| Theme | Reports | Wrong | Doubtful | Metafield reads checked | Unchecked |
| --- | --- | --- | --- | --- | --- |
| Horizon | 0 | 0 | 0 | 8 | 0 |
| Dawn | 0 | 0 | 0 | 32 | 0 |
| Skeleton | 0 | 0 | 0 | 0 | 0 |
| KS BootShop | 0 | 0 | 0 | 1 | 4: 3 in a snippet whose product comes from another file, 1 with a computed name |
| The private theme, definitions from its store | 6 | 0 | 6 | 26 | 8 |
| The private theme, its own `.shopify/metafields.json` | 20 | 14 | 6 | 26 | 8 |

- The 6 doubtful ones are Horizon's review block, which reads `reviews`. The store has no such definition, so the report is true, but there's nothing to fix. `ignoreNamespaces` is for that.
- The 14 wrong ones are two metafields that the store does have. The theme's file differs from the store, and the hint says to pull it again.
- `UnknownProperty` and `UnknownObjectProperty` gave no reports on any of these.

### Shown by
- A1, A2, A7, A8: tests in `src/check/undefined_metafield.rs`, and in `tests/own_checks.rs` for the files, the exit codes and one report per mistake. A3, A4: `src/core/model/typing/metafields.rs`. A5: `target/scratch/private-reports.md`.
- A6: a small theme and a clone of it gave the same output, also when the developer's folder had a `.shopify/metafields.json` with something else.
- A10: Shopify's CLI 5.2.9 gave the same result with and without the block. The library refuses a `Definitions` that isn't a block before gate looks at it.
- How a JSON template writes a connected metafield: as Liquid in the setting's value, such as `{{ closest.product.metafields.custom.x.value }}`. Shopify's documentation on dynamic sources describes the connection and shows the form for a `default`, and Horizon's templates have it for other properties.

### Calls made by the implementer
- `UnknownProperty` and `UnknownObjectProperty` load the definitions too, or R3 would only work with `UndefinedMetafield` on. So a broken file is also a problem when only one of those is on.
- Paths start from the folder with `.theme-check.yml`, also when `root` points somewhere else. Listing `.shopify/metafields.json` by name works, and an empty list of files counts as none.
- `ignoreNamespaces` is in the block of `UndefinedMetafield`.
- Which metafield is read isn't counted by the other two checks any more, as with settings.
- A misspelled `.vlaue` on a defined metafield is reported by `UnknownObjectProperty`: Shopify documents `value`, `type` and `list?` and nothing else.
- Lists of references are unknown, as in Shopify's code, so `{% for p in product.metafields.custom.related.value %}` isn't followed.
- In JSON a finding marks the whole value when that has escaped characters, such as `<\/p>`.
- Problems with definitions have a code of their own in the JSON output, `bad-definitions`.
- A lookup that ends at a namespace is counted as unchecked, also in `assign fields = product.metafields.custom`. What is then read from `fields` is checked and counted by itself.
- Files that disagree on a metaobject's field are no problem yet, because no check reads those.

Settled in the review:
- Shopify's answer did include `shopify--discovery--…` definitions for a login of another app, so those aren't hidden like `app--`. Seen on one store. No change.
- Shopify's CLI 5.2.9 reads all pages of 250 in `theme metafields pull`, so there's no special case for exactly 250. Read in its code.

### Known limits
- A metafield can have a value without a definition, so a true report can be useless. Shopify keeps the title for search engines in one, `global.title_tag`.
- `{{ section.settings.product.metafields.custom.x }}` in a JSON template is unchecked: the section isn't looked up.
- `default` values and presets in a schema aren't looked at, nor are the sections in `settings_data.json`.
- A namespace that a file passes to a snippet is followed since [following-values](following-values.done.md).
- Metafields in a tag that Shopify's parser leaves as text, and in filter arguments such as `where: 'metafields.custom.lead_tme'`, are neither checked nor counted.

## Review
Reviewed at `942af9b` by someone who hadn't built it. All of it was reproduced and is fixed in `cf9d3a7`: one unreadable JSON template stopped every check of gate's own, a misspelled namespace in a loop wasn't counted, `$app` namespaces were called undefined, two files that disagree on a metaobject ended the run with code 2, and a message blamed the wrong file. Three tests passed with the behaviour broken, and don't any more.

Timed on 2026-12-24 beside other work, best of 12, with this check and both checks for unknown properties on, against all three off: Horizon 0.87 and 0.83 s, Dawn 0.63 and 0.57 s. Off, it takes as long as before.

## References
- The file is an object with one list per kind (article, blog, collection, company, company_location, location, market, order, page, product, variant, shop). Each entry has `key`, `namespace`, `name`, `description` and `type: {name, category}`.
- Shopify's mapping: text, URL references and dates are text; integers and decimals numbers; product, collection, variant and page references those objects; `boolean`, `color`, `rating` and `money` themselves; weight, volume and dimension a measurement; everything else unknown.

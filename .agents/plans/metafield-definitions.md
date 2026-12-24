# Metafield definitions (roadmap 9)

Status: ready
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
- R5 Metaobjects are unknown until [metaobject-definitions](metaobject-definitions.md).
- R6 The message gives the file's name and the store or app it came from, and says to save and import the definitions again. A file holds what one store had on one day, so a missing definition may also mean an old file.
- R7 Namespaces to skip: `ignoreNamespaces` lists the ones another app defines, such as `reviews`. Reads there are counted as unchecked.
- R8 JSON templates: a metafield connected to a setting in a template or section group is checked the same way.

## Acceptance criteria
- [ ] A1 The check (R2): a misspelled key, a misspelled namespace, a key defined on variants but read on a product, and the bracket form `metafields['my-app']['key']`. Shown by: tests.
- [ ] A2 Staying quiet (R4): no file, an empty list, a customer's metafield, a variable key, and broken JSON, which gives one problem and code 2 only when the check is on. Shown by: tests.
- [ ] A3 Types (R3): one definition of each type in Shopify's mapping, a list, and an unlisted type, which is unknown. Shown by: tests.
- [ ] A4 Plain text lists (R3): `list.single_line_text_field` is a list of text. Shown by: a test. Shopify's code makes it unknown by accident: `url_reference` maps to text, so text lands in its list of reference types. This is a listed difference from the port.
- [ ] A8 Skipped namespaces and JSON templates (R7, R8): a skipped, a defined and an undefined one each. Shown by: tests.
- [ ] A9 Precision (R2): same method and limits as object-properties A2, on the same four public themes, with definition files written by hand for the names they read. With no reports there, it stays off. Shown by: the table of reports in Progress.
- [ ] A5 The private theme (R2): its reports are counted with the public themes', under the same limit, and each wrong one is fixed or explained before the merge. Shown by: totals in the local log.
- [ ] A6 A committed copy (R1): with a tracked file in the `Definitions` block, a fresh clone gives the same findings as the developer's folder. Shown by: doing it once with a small theme.
- [ ] A7 Metaobjects and the message (R5, R6): a field read from a metaobject is unchecked with its own reason, and a report names the file and what to do. Shown by: tests.
- [ ] A10 Shopify's CLI (R1): `shopify theme check` still runs on a theme with the block, with the same findings as without it. Shown by: one run of the CLI.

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
Not started.

## Review
Not reviewed.

## References
- The file is an object with one list per kind (article, blog, collection, company, company_location, location, market, order, page, product, variant, shop). Each entry has `key`, `namespace`, `name`, `description` and `type: {name, category}`.
- Shopify's mapping: text, URL references and dates are text; integers and decimals numbers; product, collection, variant and page references those objects; `boolean`, `color`, `rating` and `money` themselves; weight, volume and dimension a measurement; everything else unknown.

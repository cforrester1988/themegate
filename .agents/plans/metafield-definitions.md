# Metafield definitions (roadmap 9)

Status: ready
Repository: themegate · Branch: `feature/metafield-definitions` from `main`
Verified against: `Shopify/theme-tools` at `2c67a54` (`context-utils.ts` and `TypeSystem.ts`), Shopify CLI's `metafields-pull.ts`, and the shape of one real definitions file, 2026-12-23
Specs: checks.md (CK1, CK2, CK4)
Integrate: automatically, once the checks and review pass

## Goal
A developer who reads `product.metafields.custom.lead_tme` is told that the store has no such definition. Shopify has had an open issue for this since 2024. The definitions come from a file Shopify's CLI already writes, so no login is needed.

## Requirements
- R1 Definitions are read from `.shopify/metafields.json`, or from the path given as `definitions` in the check's config block.
- R2 The check: `UndefinedMetafield` reports a namespace and key that has no definition for that kind of object, as a warning. It's off by default.
- R3 Types: a metafield's `value` has the type of its definition, so `UnknownProperty` works beyond it. The mapping is Shopify's.
- R4 When to stay quiet: no file, an empty list for that kind of object or none at all (customers have none), and a key or namespace held in a variable are all unchecked. Shopify's CLI writes an empty list when it couldn't fetch one, so empty proves nothing.
- R5 Metaobjects are unknown, with that as the reason: their definitions aren't in the file.
- R6 The message gives the file's name, and `shopify theme metafields pull` as the way to refresh it.

## Acceptance criteria
- [ ] A1 The check (R2): a misspelled key, a misspelled namespace, a key defined on variants but read on a product, and the bracket form `metafields['my-app']['key']`. Shown by: tests.
- [ ] A2 Staying quiet (R4): no file, an empty list, a customer's metafield, a variable key, and broken JSON, which gives one problem and code 2 only when the check is on. Shown by: tests.
- [ ] A3 Types (R3): one definition of each type in Shopify's mapping, a list, and an unlisted type, which is unknown. Shown by: tests.
- [ ] A4 Plain text lists (R3): `list.single_line_text_field` is a list of text. Shown by: a test. Shopify's code seems to treat it as unknown by accident; if so, this is a listed difference from the port.
- [ ] A5 The private theme: every report looked up by hand. Shown by: totals in the local log.
- [ ] A6 A committed copy (R1): with `definitions` set to a tracked file, a fresh clone gives the same findings as the developer's folder. Shown by: doing it once with a small theme.
- [ ] A7 Metaobjects and the message (R5, R6): a field read from a metaobject is unchecked with its own reason, and a report names the file and the command. Shown by: tests.

## Out of scope
- Fetching definitions from a store.
- Metaobject fields. Look again if Shopify's CLI starts writing them; it has an open request.
- Definitions in an app's TOML file: [app-definitions](app-definitions.md).

## Decisions
D12, D22 from the decisions log.
- P1 The `definitions` option exists because Shopify's CLI tells Git to ignore the whole `.shopify` folder. Without a committed copy, CI would check less than the developer's machine does.

## Open decisions
None.

## Boundaries
No store is contacted. The private theme's definitions aren't copied into this repository.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Read the file into the model, with its unknowns (R1, R4, R5, A2).
2. Types (R3, A3, A4).
3. The check, its message and the private theme (R2, R6, A1, A5 to A7).

## Progress
Not started.

## Review
Not reviewed.

## References
- The file is an object with one list per kind (article, blog, collection, company, company_location, location, market, order, page, product, variant, shop). Each entry has `key`, `namespace`, `name`, `description` and `type: {name, category}`.
- Shopify's mapping: text, URL references and dates are text; integers and decimals numbers; product, collection, variant and page references those objects; `boolean`, `color`, `rating` and `money` themselves; weight, volume and dimension a measurement; everything else unknown.

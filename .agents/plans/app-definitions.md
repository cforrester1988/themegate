# App definitions (roadmap 13)

Status: ready
Repository: themegate · Branch: `feature/app-definitions` from `main`
Verified against: Shopify's documentation on declarative definitions and extension configuration, 2026-12-23
Specs: checks.md (`UndefinedMetafield`, CK5 to CK15)
Integrate: automatically, once the checks and review pass

## Goal
An app declares its metafields and metaobjects in `shopify.app.toml` and reads them in its extension's Liquid. Nothing found compares the two, so a renamed field shows up as an empty block on a merchant's store. Here both sides are in the same repository, which makes this check more certain than the one for themes.

## Requirements
- R1 Definitions of metafields and metaobjects are read from the app's TOML file, with their types.
- R2 `UndefinedMetafield` reports a read in a theme extension of an app-owned metafield, or a field of an app-owned metaobject, that the file doesn't declare.
- R3 Only the app's own namespaces are checked. Merchant and other apps' metafields are unchecked, and so is `app.metafields`, which the TOML file can't declare.
- R4 Types carry on past the value, as they do for themes.
- R5 Several TOML files: with more than one, the one named by `--config`, otherwise `shopify.app.toml`. The report says which was used.
- R7 Merchant-owned definitions the app creates are checked when such a file is listed in the `Definitions` block.
- R6 Off by default, like the theme side (D22), until real use shows it can be on.

## Acceptance criteria
- [ ] A1 Reads (R2, R3): a declared and an undeclared key in the documented `$app` forms, for a product metafield and for a metaobject's field; a merchant's `custom` namespace and `app.metafields` stay unchecked. Shown by: tests.
- [ ] A2 Declarations (R1): each form of definition in Shopify's documentation, a list type, and an unknown type, which stays unknown. Shown by: tests.
- [ ] A3 Several files, one missing and one unreadable (R5). Shown by: tests.
- [ ] A4 A real app (R6): no wrong report on at least one app that isn't ours, public or offered by the user, that declares definitions and has a theme extension. Shown by: every report looked up. If no such app is found, the documentation says the check hasn't been tried on a real one.
- [ ] A6 The app's own file (R7): a field in it passes, one missing from it is reported, and without the file both are unchecked. Shown by: tests.
- [ ] A5 Beyond the value (R4): a declared product reference is typed as a product, so `.value.titel` is reported by `UnknownObjectProperty` when that check is on. Shown by: a test.

## Out of scope
- Finding definitions the app creates through the Admin API while it runs. An app that does this writes them to a file, as [definition-sources](definition-sources.done.md) says (its R4), and that file is read here too.
- GraphQL queries and the app's own code.
- App-owned metafields read from an ordinary theme: how they're written there isn't documented.

## Decisions
D22, D23 from the decisions log.
- P1 Stop condition: if step 1 shows the documentation's examples and real extensions write these reads in ways that can't be tied to the TOML file, drop the item, record why, and keep [app-extensions](app-extensions.done.md) as the whole app side.

## Open decisions
None.

## Boundaries
No store, no app deploys, and no reading of other private projects on this machine unless the user names one.

## Checks
- The project's check command and the reference-theme test pass.

## Steps
1. Collect the documented forms and look for them in public app repositories (P1, A4).
2. Read the definitions in the TOML file into the model from [metafield-definitions](metafield-definitions.done.md) (R1, R4, R5, R7, A2, A3, A5, A6).
3. The check, its message and the real app (R2, R3, R6, A1, A4).

## Progress
Not started.

## Review
Not reviewed.

## References
- Declared as `[product.metafields.app.<key>]` and `[metaobjects.app.<type>.fields.<field>]`.
- Read in extension Liquid as `product.metafields["$app:<namespace>"].<key>.value` and `shop.metaobjects["$app:<type>"]["<handle>"]`, from https://shopify.dev/docs/apps/build/online-store/theme-app-extensions/configuration. How a key declared without a namespace is read has to be confirmed in step 1.
- A TOML reader is a new dependency; name it and its licence here.

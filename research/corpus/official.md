# Official direction (Shopify)

Accessed 2026-12-23 unless noted. The clones have been deleted.

## Liquid language

### Lax, strict and warn parse modes are deprecated; a future major has one parser (strict2)
- source: https://github.com/Shopify/liquid/blob/main/History.md and https://github.com/Shopify/liquid/pull/2171
- date: 2026-12-16
- who: maintainer
- kind: statement
- evidence: "Deprecate parsing in the `:lax`, `:strict` and `:warn` error modes... use `:strict2`" (Unreleased); PR 2171: "A future major version of Liquid has one parser."
- note: branch cp-one-parser (2025-12) removes :error_mode and names 6.0.0 changes. No date for 6.0 found.

### 5.13/5.14 added strict2 across all tags, the `self` keyword, and rejected bare brackets
- source: https://github.com/Shopify/liquid/blob/main/History.md
- date: v5.13.0 2026-06-29, v5.14.1 2026-12-09
- who: maintainer
- kind: statement
- evidence: "Reject bare-bracket syntax in strict2 and introduce `self` keyword"; 5.11 reverted Inline Snippets and renamed :rigid to :strict2.

### Unmerged syntax work: array literals, shared expressions in for, boolean precedence, `let` closures
- source: branches liquid-factory-array-literals, liquid-factory-shared-expressions-in-for, cp-boolean-expressions, cp-wip-4 of Shopify/liquid
- date: 2025-12 to 2026-10
- who: maintainer
- kind: source-code
- evidence: commits "Add native array literals", "Support shared expressions in for loops", "Add strict2 let closures for Liquid composition"
- note: inferred direction: an expression grammar that grows. A third-party parser must track it. Branches are not promises.

### Tobi Lutke explored a Liquid-to-Ruby compiler, a sandbox, and render record/replay
- source: https://github.com/Shopify/liquid/pull/2031, /2032, /1975, /2114
- date: 2025-07 to 2026-09
- who: maintainer
- kind: source-code
- evidence: "Could Liquid simply compile to Ruby and be a lot faster?"; 1975: "hermetic recording and deterministic replay for successful Liquid renders"
- note: all still open. Record/replay is a possible future route to local fixtures (inferred).

### liquid-spec: executable acceptance suite, built to let a human or agent reimplement Liquid in any language
- source: https://github.com/Shopify/liquid-spec (README, git log)
- date: started 2022-05-05; v2.1.0 2026-12-20
- who: official
- kind: tool
- evidence: "designed to guide a human or coding agent from an empty project to a production-ready Liquid implementation"; JSON-RPC adapter for TypeScript, Rust, Go, Python
- weight: 21 stars
- note: most commits Tobi Lutke (about 330 under three name spellings); also CP Clermont, Ian Ker-Seymer, Derek Stride. MIT. Includes Dawn fixtures and "production recordings". It tests engines, not themes.

### liquid main repo now runs liquid-spec in CI and has an agent guide
- source: https://github.com/Shopify/liquid/blob/main/AGENTS.md ; PR 2168, 2159
- date: 2026-12
- who: maintainer
- kind: statement

## Theme tooling

### theme-tools moved into Shopify's monorepo; the public repo is a read-only mirror and outside PRs are closed
- source: https://github.com/Shopify/theme-tools/blob/main/CONTRIBUTING.md ; PRs 1453-1457
- date: 2026-12-01
- who: maintainer
- kind: statement
- evidence: "We don't accept pull requests here." "Issues are open." PR 1456: "About half of the recent merged pull requests came from forks"
- note: a gap can no longer be closed upstream by patch; only by issue or fork (MIT).

### Shopify ported the whole of Theme Check and the Liquid HTML parser to Rust and publishes crates
- source: https://github.com/Shopify/theme-tools/tree/main/crates ; https://crates.io/crates/theme-check
- date: added 2026-10-20; crates first published 2026-11-11; 0.3.0 in tree
- who: official
- kind: tool
- evidence: "Theme Check... in Rust... It reports the same offenses, with the same messages, positions and fixes." liquid-ast, liquid-parser, theme-check; MIT. CLI binary unpublished: "it's for the tests"
- weight: theme-check crate 23 downloads
- note: LARGEST CHANGE FOR THIS PROJECT. Do not write a Liquid HTML parser or linter in Rust; depend on these. crates.io showed 0.2.0 when queried. This is a parser and linter, not a renderer.

### Shared executable specs (parser, checks, graph) being converted to TOML
- source: theme-tools specs/ and branch specs-toml
- date: 2026-10-28
- who: maintainer
- kind: source-code

### Next checks: an ESLint plugin for theme JavaScript
- source: theme-tools branch eslint-plugin-theme (35 files, +6959)
- date: 2026-11-24
- who: maintainer
- kind: source-code
- evidence: "Add @shopify/eslint-plugin-theme with no-stored-outside-element rule"; "custom-element resilience rules with autofixes"
- note: unmerged. Shopify is covering theme JS through ESLint, not inside Theme Check.

### LiquidDoc string enum types in progress
- source: theme-tools branch liquiddoc-string-literal-unions
- date: 2026-09-29
- who: maintainer
- kind: source-code
- evidence: "Accept string enums in LiquidDoc parameter types"; "Validate arguments against LiquidDoc string enums"
- note: type checking is growing by small steps on {% doc %}; 2026-11 releases also infer setting types and warn on unpassed optional params. No full type checker seen.

### Checks do not lint CSS beyond what postcss parsing supports; editor uses vscode-css-languageservice
- source: packages/theme-check-common/package.json, theme-language-server-common/package.json
- date: 2026-12-22 tree
- who: official
- kind: source-code
- evidence: postcss, postcss-safe-parser, postcss-selector-parser; vscode-css-languageservice 6.3.2; no stylelint or eslint
- note: check list has valid-scoped-css-class and asset-size only; no CSS validity or JS lint check.

### Theme Check policy: precision over coverage, never change rendered output
- source: theme-tools docs/review-guidelines.md
- date: 2026-12
- who: maintainer
- kind: statement
- evidence: "A false positive costs more than a missed report." "When a check can't be sure, it reports nothing."
- note: leaves room for a stricter opt-in tool (inferred).

### Cadence
- source: theme-tools git log
- date: 2025-01..2026-12
- who: maintainer
- kind: source-code
- evidence: commits per month: 2025-02 128, 2025-12 10, 2026-07 14, 2026-10 51, 2026-11 100, 2026-12 44 (22 days). Since 2026-07 top authors: Claudéric Demers, CP Clermont, Nathan Ferguson, Efe (outside), Philippe Collin.
- note: active and accelerating, with AI co-authored commits. 77 open items.

## Platform direction

### The storefront renderer was rewritten in Rust with a local-first request/response spec suite, none of it open-sourced in the post
- source: https://shopify.engineering/rust (Logan Martel)
- date: 2026-12-08
- who: official
- kind: statement
- evidence: "Liquid... runs on a virtual machine, and that VM was already Rust"; "a format for local-first specs"; "more than 34,000 passing specs"; "more than 300 domain-specific Shopify objects, filters and tags"
- note: Shopify now HAS local rendering internally (rows patched over a baseline database, no live shop). The post announces no release of it, LiquidVM or the specs. Correctness bar was byte parity with Ruby; a third-party renderer of themes faces the same 300+ objects with no spec for them (inferred). Also states scope "will continue to expand".

### Liquid July '26 developer preview: {% block %} and {% partial %}, plus Theme Check rules
- source: https://shopify.dev/changelog/developer-preview-liquid-block-and-partial-tags
- date: 2026-07-21
- who: official
- kind: tool
- evidence: "compose pages in Liquid and add dynamic storefront interactions"; "where developers and coding agents can read and edit everything in one place"
- note: the composition model is changing; tools built around JSON templates + sections only will age. Not GA (tags may change).

### Stricter parsing enforced on all shops in stages; Shopify auto-rewrites non-compliant files
- source: https://shopify.dev/changelog/liquid-is-getting-faster-and-ready-to-evolve ; https://community.shopify.dev/t/28294 ; https://community.shopify.dev/t/38417
- date: 2026-01-13; staff replies 2026-01-15 to 2026-10-21
- who: official
- kind: statement
- evidence: Liam-Shopify: "There is no specific route we recommend other than analysing your themes using the the migration guide"; CP Clermont: "We're now refusing the old syntax to make room for improvements to the language."
- weight: developer asked how to test before enforcement; Theme Check did not catch most examples then (LiquidSyntaxError parity has shipped since).
- note: server rejects things by shop migration state; a local checker must match the server, not only the gem.

### Theme app add-ons: theme developers can bundle apps with themes
- source: https://shopify.dev/changelog/introducing-theme-app-add-ons-build-and-bundle-apps-with-your-themes
- date: 2026-10-28
- who: official
- kind: statement

### Official test helpers exist for Functions and UI extensions, not for themes
- source: https://shopify.dev/changelog/automated-testing-for-shopify-ui-extensions-with-shopify-ui-extensions-tester ; /binary-testing-for-shopify-functions
- date: 2026-04-13 ; 2025-12-10
- who: official
- kind: tool
- evidence: "lets you write unit tests for extensions on any surface... without a running Shopify host"
- note: Shopify does ship local testing when the surface is code. No theme equivalent in changelog 2025-01..2026-12 (838 items, filtered by title/keyword). Gap for themes remains; also no official announcement against it.

## Rendering references

### theme dev renders on Shopify: local files are POSTed as replace_templates to the live storefront
- source: Shopify/cli packages/theme/src/cli/utilities/theme-environment/storefront-renderer.ts, storefront-utils.ts:19
- date: 2026-12-22 tree
- who: official
- kind: source-code
- evidence: "method: 'POST', body: bodyParams" with replace_templates[path]; Authorization Bearer storefront token; section_id or app_block_id param
- note: needs a store, a login or Theme Access password, and network. replace_templates is undocumented and private to the CLI. theme dev cannot preview checkout (docs); dev stores are password protected.

### Other official checks against real rendering: theme console, theme profile, theme preview, Section Rendering API
- source: https://shopify.dev/docs/api/shopify-cli/theme/theme-console.md , /theme-profile.md , /theme-preview.md ; https://shopify.dev/docs/api/ajax/section-rendering.md
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: console takes --script/--script-file and --url; profile has --json; SRA: "up to five sections", "You can't specify section setting values", failed sections return null with HTTP 200
- note: console --script is a scriptable oracle for filters/objects against real data; SRA on a dev/own store is a section-level HTML oracle. Both need a store. No documented numeric rate limit for storefront page requests found; Storefront API buyer traffic is not rate limited but bot protection applies.

### API terms restrict benchmarking, reverse engineering, replication and bulk collection
- source: https://www.shopify.com/legal/api-terms
- date: last updated 2026-10-07
- who: official
- kind: statement
- evidence: no access "for any similar benchmarking purposes"; no use of the API "to substantially replicate products or services offered by Shopify"; no "systematic or automated data collection"
- note: inferred: ship no recorded corpus and no crawler.

## Beyond themes

### Custom data as code exists only for app-owned definitions
- source: https://shopify.dev/docs/apps/build/custom-data/declarative-custom-data-definitions.md
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "TOML configurations in shopify.app.toml create app-owned definitions"; merchant-owned definitions go through the GraphQL Admin API
- note: a theme or store without an app has no declarative file for merchant-owned definitions, no diff and no drift check. Third-party sync apps fill it (Metora, MetaMaintain: web search snippet only). CLI has only `theme metafields pull` (read).

### Dev stores can now be scripted; demo data is generic
- source: https://shopify.dev/changelog/create-and-delete-dev-stores-in-shopify-cli ; https://shopify.dev/docs/apps/build/dev-dashboard/development-stores.md
- date: 2026-09-09 (CLI 4.8)
- who: official
- kind: tool
- evidence: "script workflows that create, populate, and reset development and testing environments"; `--demo-data`
- note: with `store execute` and bulk operations, seeding is possible by script; no declarative fixture format seen. mock.shop serves fictional catalogs over Storefront API (no store).

## Legal

### API licence lets apps use Shopify marks only to say they are compatible; no confusingly similar marks
- source: https://www.shopify.com/legal/api-terms section 5; https://help.shopify.com/en/partners/partner-program/shopify-branding.md ; https://www.shopify.com/legal/trademarks
- date: 2026-10-07 ; accessed 2026-12-23
- who: official
- kind: statement
- evidence: "sole purpose of notifying Merchants that the Application is compatible"; "use must not mislead consumers into thinking that Shopify has sponsored... or endorsed"
- note: inferred: name the tool without "Shopify"; describe it as "for Shopify themes" with a not-affiliated line. Polaris naming guide says third-party apps should not use "Shopify" in names (search snippet only). No policy found on "Liquid" as a name; Liquid engine is MIT, many third-party tools use the word.

### Horizon, Dawn and Skeleton licences are not open source
- source: LICENSE.md of Shopify/horizon, /dawn, /skeleton-theme
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: rights "only be exercised to develop themes that integrate or interoperate with Shopify software or services"; "All other uses of the Software are strictly prohibited." Horizon also bans distributing derived themes.
- note: do not vendor them as fixtures in a public tool repo (inferred). Fetch at test time, or write own fixtures. liquid, liquid-spec (has Dawn fixtures), theme-tools, cli, theme-liquid-docs are MIT; theme-liquid-docs licence has no field-of-use limit.

## Editors, content and Git

### Canvas: AI theme editor; themes edited in it cannot be downloaded
- source: https://help.shopify.com/en/manual/online-store/themes/canvas/requirements.md ; https://changelog.shopify.com/posts/design-a-fully-bespoke-store-with-canvas ; https://community.shopify.dev/t/38211
- date: announced 2026-10 (search snippet says 1 Oct)
- who: official
- kind: statement
- evidence: "You can't download the theme files for a theme that you edited in Canvas."; staff: working toward 3P compatibility "before Canvas begins to become the default editor"
- note: Canvas-edited stores fall outside any local tool. Themes written in code and not edited in Canvas are unaffected.

### Fall '26: "Compose pages in Liquid with blocks, typed contracts, and partial updates"; AGENTS.md and DESIGN.md in themes
- source: https://www.shopify.com/editions/fall2026 ; https://shopify.dev/docs/storefronts/themes/agentic-workflows ; Shopify/skeleton-theme branch rc-v2.0.0
- date: 2026-10-28; RC 2026-07-21/22
- who: official
- kind: statement
- evidence: skeleton RC has templates/*.liquid (no JSON templates) with containers moved "from layout into templates"
- note: inferred: Shopify's theme future is Liquid-first and agent-first. JSON-template tooling serves the installed base, not the new model.

### GitHub integration has no merge of theme JSON; multi-store branch request open since 2024
- source: https://github.com/Shopify/cli/issues/3509 ; https://shopify.dev/docs/storefronts/themes/tools/github.md
- date: 2024-03-01, still open
- who: developer / official
- kind: complaint
- evidence: "json files... pushed from Shopify to GitHub... there will mostly be conflicts"; docs: "There are currently no conflict alerts in the code editor."
- weight: 10 reactions, 51 comments (top open Shopify/cli issue by reactions)
- note: CLI 4.6 added theme dev --reconciliation-strategy; no structural JSON merge seen.

## Gaps beyond themes (tracker sample)

### Loud complaints outside themes are SDK and platform bugs, not missing tools
- source: GitHub open issues sorted by reactions, Shopify/{shopify-app-js,hydrogen,function-examples,cli,dawn,ui-extensions}
- date: accessed 2026-12-23
- who: developer
- kind: complaint
- evidence: shopify-app-js #2949 Prisma 7 (33), #161 (21), #3319 React Router v8 (16); hydrogen top issues have 0 reactions; function-examples <=4
- note: evidence AGAINST a beyond-themes tool from trackers; community forum search for dev-store seeding, merchant metafields, codegen found little. Narrow sample.

### No staff statement found on local theme rendering, unit tests or type checking
- source: community.shopify.dev search (after 2025-06), gh issue search in theme-tools
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: no matching threads; search then returned HTTP 429, so coverage is partial

### Shopify staff on the multi-store theme JSON request: not forgotten, tied to a possible restructure
- source: https://github.com/Shopify/cli/issues/3509
- date: 2024-09-25, 2025-02-04, 2026-06-09
- who: maintainer
- kind: statement
- evidence: graygilmore 2026-06-09: "not something that has been forgotten about completely... if we ever do a large restructure to how themes are developed"; 2024: try third-party Shopkeeper
- note: not declined, not scheduled. Liquid-first templates may move page composition out of JSON.

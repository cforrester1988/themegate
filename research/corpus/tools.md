# Third-party Liquid and Shopify theme developer tools

Stars and npm weekly downloads (2026-12-16 to 22) as of 2026-12-23. Downloaded code was read, not run.

## Test runners and render harnesses

### minitest_shopify_themes (Nebulab): closest thing to strict snippet tests, unfinished prototype
- source: https://github.com/nebulab/minitest-shopify
- date: last commit 2025-11-03; gem 0.3.0
- who: developer
- kind: source-code
- evidence: lib/minitest_shopify_themes/liquid_test.rb: parse(error_mode: :strict), render!(..., strict_variables: true, strict_filters: true); README: "This is an experiment for the time being"
- weight: 5 stars; 1157 gem downloads total; MIT (gemspec, no LICENSE file); no issues
- note: Renders any theme file with a variables hash, wraps optional layout, Capybara assertions, headless-browser ViewTest serving assets. Fidelity is low: Ruby liquid gem plus stubs. image_url returns input; style, stylesheet and schema tags render nothing (schema defaults never applied); {% section %} ignores variables; money via `money` gem; t via I18n, no plurals; locale JSON parsed by shelling out to node; no doc/LiquidDoc, form, paginate, content_for. Filters register globally. Why unused: experiment, Ruby, stubs (inferred). 

### shopify_liquid_test_helper + shopify_liquid_simulator (giwa)
- source: https://github.com/giwa/shopify_liquid_test_helper
- date: 2024-08-25; gems 0.2.0 / 0.1.2
- who: developer
- kind: source-code
- evidence: lib/shopify_liquid_simulator/render.rb replaces the gem's own `render` tag with a regex SYNTAX reimplementation; filters.rb has about 10 filters
- weight: 1 star; ~2000 gem downloads each; no license declared
- note: RSpec matcher comparing exact output strings. Reimplements render (already native in liquid 5) less faithfully; lax mode, no strict variables; no money, image, t, asset filters. Dead: nothing after August 2024.

### liquid-test-runner (benk50)
- source: https://www.npmjs.com/package/liquid-test-runner
- date: 2025-03-07, v1.0.3
- who: developer
- kind: source-code
- evidence: src/index.ts, 57 lines: new Liquid(); registerFilter for user filters; parseAndRender
- weight: 24 npm downloads/week; MIT
- note: Jest-oriented wrapper over plain LiquidJS. No Shopify filters, tags, strictness or snippet root. Written for email templates. Dead.

### storybook-liquid-render (thiguet)
- source: https://github.com/thiguet/storybook-liquid-render
- date: created 2022-03; pushed 2025-11-17
- who: developer
- kind: source-code
- evidence: src/LiquidParser/index.ts is 9 lines; README: "can't deal with Shopify specific filters"
- weight: 3 stars; 84 npm downloads/week; no license on GitHub
- note: The only Storybook bridge found. Calls LiquidJS parseAndRenderSync; snippets need a custom middleware. Effectively dead.

### Field Notes theme testbed: hand-rolled fixture renderer (example of the workaround)
- source: https://github.com/dhruv-anand-aintech/shopify-theme-testbed
- date: 2026-09-09
- who: developer
- kind: workaround
- evidence: tests/fixture-renderer.mjs: LiquidJS with strictVariables: false and hand-written asset_url, money, t, image_tag stubs
- weight: 0 stars; MIT
- note: What developers do without a harness: re-stub Shopify per theme (inferred from one example).

## Offline renderers and mock storefronts

### local-storefront (0xtlt): whole-theme local Shopify, very new and very active
- source: https://github.com/0xtlt/local-storefront
- date: repo created 2026-10-01; v0.5.0 2026-12-22
- who: developer
- kind: tool
- evidence: README: "Run Shopify themes and apps locally. Without Shopify"; docs/compatibility.md: 4,608 of 4,630 applicable liquid-spec specs pass
- weight: 10 stars; 602 npm downloads/week (local-storefront); MIT; 1 issue
- note: Rust port of Ruby liquid (lsf-liquid crate), JSON store data with a schema, validate/check/fix/fmt/profile/render --strict/routes, Playwright guide, agent doc. Limits: unit is a URL or --section-id, not a snippet with its own fixtures; no assertion API for HTML (only app checkout `expect`); docs example match 196 of 313; theme cart has no discounts, taxes, shipping; not all Theme Check rules. Biggest overlap risk for any renderer idea. Single author; fidelity claims are the author's, not tried here.

### shopify-offline-preview (verticalbarHQ): LiquidJS renderer with inspector and static type coverage
- source: https://github.com/verticalbarHQ/shopify-offline-preview
- date: created 2026-10-13; pushed 2026-11-11; v1.1.2
- who: vendor
- kind: tool
- evidence: README: "Wherever the preview cannot render what Shopify would, it flags the spot"; SPEC.md lists "AI coding agent" as first-class user
- weight: 1 star; 97 npm downloads/week (@verticalbar/shopify-offline-preview); MIT
- note: render <theme> <path> --json returns html, section/snippet tree, diagnostics, dataUsed; browser playground; check --strict infers object types (packages/check/src/type-facts.ts) to report unimplemented filters/objects per page type. Types generated from Shopify/theme-liquid-docs. Page-level only, no assertions; engine layered on liquidjs; app blocks placeholders; fonts and many endpoints stubbed.

### Liquidbook: Storybook-like preview of sections and snippets (Ruby)
- source: https://github.com/sena-m09/liquidbook
- date: created 2026-04-04; last commit 2026-05-03; v0.2.0
- who: developer
- kind: source-code
- evidence: README: "A Storybook-like local preview server"; lib/liquidbook/theme_renderer.rb renders one snippet with @param defaults and YAML mocks; no strict option found
- weight: 0 stars; 1111 gem downloads total; MIT; 25 issues (mostly Japanese)
- note: Nearest workbench: sidebar of sections/snippets, schema defaults, {% doc %}-style params, static analysis of variables, CLI `render` to stdout. Lenient render, few filters, no assertions. Stalled since May (issues touched 2026-10-27).

### shopify-theme-devtools (yakohere): in-browser inspector on a real dev theme
- source: https://dev.to/yakohere/stop-consolelog-debugging-your-shopify-themes-theres-a-better-way-of5
- date: 2026-01-11; npm 2.3.2 2026-01-22
- who: developer
- kind: tool
- evidence: article: Liquid bridge snippet dumps objects as JSON; expressions evaluated in browser with LiquidJS
- weight: 363 npm downloads/week; 16 stars; MIT; 5 reactions
- note: Debugger, not a test tool; needs a store.

### LiquidStudio: hosted/desktop template editor with mock data
- source: https://www.producthunt.com/products/liquidstudio
- date: launched early 2026
- who: vendor
- kind: tool
- evidence: "Visualise your liquid designs"; free with optional AI credits
- weight: 3 upvotes
- note: Generic Liquid playground; page does not say it renders Shopify themes.

### kirchner-trevor Shopify Liquid Preview (VS Code): dead
- source: https://marketplace.visualstudio.com/items?itemName=kirchner-trevor.shopify-liquid-preview
- date: last update 2019-08
- who: developer
- kind: tool
- evidence: marketplace API result
- weight: 34,701 installs
- note: Install count shows demand for in-editor preview with mock data; abandoned.

## LiquidJS add-ons and other engines

### LiquidJS itself
- source: https://github.com/harttle/liquidjs
- date: 10.31.1, 2026-12-20
- who: maintainer
- kind: tool
- evidence: repo: "Shopify compatible template engine in pure JavaScript"
- weight: 1900 stars; 4.68M npm downloads/week; MIT
- note: Core tags and standard filters only; no Shopify objects, commerce filters or theme tags. Every JS tool above adds its own layer.

### @debutify/liquidjs: fork with Shopify semantics and a storefront entry
- source: https://www.npmjs.com/package/@debutify/liquidjs
- date: created 2026-10-13; 1.6.0 2026-10-18
- who: vendor
- kind: tool
- evidence: README: "for rendering Shopify themes outside Shopify"; option numberSemantics: 'ruby'
- weight: 1158 downloads/week; MIT
- note: Third active attempt at theme-faithful JS rendering in Q4 2026 (inferred trend).

### @kotao/liquid: Shopify-theme runtime for a migration product
- source: https://www.npmjs.com/package/@kotao/liquid
- date: created 2026-07; 0.2.6 2026-12-15
- who: vendor
- kind: tool
- evidence: README: "LiquidJS configured for Shopify-theme semantics"
- weight: 78 downloads/week; MIT
- note: Migration target runtime, not a test tool.

### liquidjs-shopify-compat and liquidjs-shopify-plugins: abandoned filter packs
- source: https://www.npmjs.com/package/liquidjs-shopify-compat
- date: 2024-02-13; plugins repo 2022-12
- who: developer
- kind: tool
- evidence: README: "work in progress and not all filters and tags will be available"
- weight: 17 downloads/week; 1-2 stars
- note: Filter-by-filter compatibility by hand dies early (inferred).

### liquidkit (npm name) is a UI component library
- source: https://www.npmjs.com/package/liquidkit
- date: 0.0.3, 2026-06-20
- who: developer
- kind: tool
- evidence: "Shopify Liquid UI component library"
- weight: 13 downloads/week
- note: Name collision only.

### Other language engines (general Liquid, no Shopify theme layer)
- source: https://github.com/sebastienros/fluid
- date: accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: repo descriptions: Fluid (.NET), liquid-rust, python-liquid 3.0.0 (2026-11-13), osteele/liquid (Go), php-liquid
- weight: stars: Fluid 1806, liquid-rust 595, osteele 366, php-liquid 183, jg-rp 102; all MIT
- note: None claims Shopify theme fidelity; crates liquidus targets Jekyll. lsf-liquid (under local-storefront) is the exception.

### Shopify liquid-spec and jg-rp golden-liquid: conformance suites
- source: https://github.com/Shopify/liquid-spec
- date: pushed 2026-12-21
- who: official
- kind: tool
- evidence: "liquid-spec is a test suite for the Liquid language."
- weight: 21 stars; golden-liquid 14
- note: Tests engines, not themes. Usable to score any renderer.

## Linters, formatters, editor support, check packages

### Shopify theme-tools now also ships Rust crates (theme-check, liquid-parser, liquid-ast)
- source: https://github.com/Shopify/theme-tools/tree/main/crates
- date: crates published 2026-12-01
- who: official
- kind: source-code
- evidence: crates.io theme-check 0.2.0: "ported from @shopify/theme-check-node"; README: repo is "a read-only mirror"
- weight: theme-check-node 131k npm downloads/week
- note: Official, context only: a third-party linter rewrite would be redundant; external PRs not accepted.

### @grafikr/theme-check-extension: third-party check pack
- source: https://www.npmjs.com/package/@grafikr/theme-check-extension
- date: 1.3.0, 2026-12-10
- who: vendor
- kind: tool
- evidence: "Opinionated Shopify theme linting checks built on top of @shopify/theme-check-common"
- weight: 97 downloads/week; MIT
- note: The extension mechanism is used, barely. theme-check-theory (8/week, UNLICENSED) is the only other one found.

### @the-working-party/liquid-docs: LiquidDoc parser and coverage check
- source: https://www.npmjs.com/package/@the-working-party/liquid-docs
- date: 3.5.0, 2026-12-07
- who: vendor
- kind: tool
- evidence: "check liquid files to make sure they all have a doc block"
- weight: 57-115 downloads/week; MIT
- note: Reads {% doc %}; does not test behaviour. A reusable source of param contracts.

### panoply Liquid extension (sissel.shopify-liquid) and Liquify: stalled and compromised
- source: https://github.com/panoply/vscode-liquid/issues/202
- date: opened 2025-10-17, comments to 2026-08-03
- who: developer
- kind: complaint
- evidence: "a compromised version of your VS Code extension Liquid published on Open VSX"; commenter: "they pretty much left the Shopify eco system"
- weight: 403,929 marketplace installs; liquify 69 stars
- note: Dead: one person's full rewrite (Liquify, since 2020) never shipped while official tooling caught up (second half inferred); stolen token then poisoned Open VSX 4.0.1.

### djlint, axe linter, pretty-formatter cover Liquid generically
- source: https://marketplace.visualstudio.com/items?itemName=monosans.djlint
- date: updated 2026-12-23
- who: developer
- kind: tool
- evidence: marketplace listings
- weight: djlint 157k, axe 658k (not Liquid-specific), pretty-formatter 450k installs
- note: HTML-level lint/format; no Shopify semantics.

### No stylelint or ESLint bridge for CSS/JS inside Liquid found
- source: https://www.npmjs.com/package/@shopify/stylelint-plugin
- date: accessed 2026-12-23
- who: developer
- kind: statement
- evidence: npm searches 'stylelint liquid' and 'eslint liquid' returned no bridge
- weight: -
- note: Gap: CSS/JS in {% stylesheet %}, {% javascript %}, {% style %} is not linted by any third-party tool found (searches only).

### liquid-linter (UnicornGlobal): dead
- source: https://www.npmjs.com/package/liquid-linter
- date: 1.0.2, 2020
- who: developer
- kind: tool
- evidence: npm registry
- weight: 91 downloads/week
- note: Predates Theme Check.

## Bundlers, starters, schema and type generators

### shopify-vite (Barrel): the live standard bundler
- source: https://github.com/barrel/shopify-vite
- date: vite-plugin-shopify 5.0.1, 2026-12-16
- who: developer
- kind: tool
- evidence: npm and GitHub
- weight: 472 stars; 22k downloads/week; MIT
- note: Asset pipeline only; knows nothing about Liquid semantics.

### Theme Lab, Slate, webpack kits: dead or dormant
- source: https://github.com/uicrooks/shopify-theme-lab
- date: Theme Lab pushed 2024-02; Slate archived 2021
- who: developer
- kind: tool
- evidence: Slate README: "archived in favor of the Shopify developer tools announced in Unite 2021"
- weight: Theme Lab 827 stars; Slate 1281
- note: Starter frameworks die when the platform CLI or architecture moves (Slate sat on Theme Kit).

### nebulab shopify_theme_builder, shopify-theme-dev, Syncify: small build frameworks
- source: https://github.com/panoply/syncify
- date: syncify 2025-09; shopify-theme-dev 2024-11
- who: developer
- kind: tool
- evidence: @syncify/cli 1.0.0-unstable.3 (2025-05); shopify-theme-dev README: 'active development'
- weight: syncify 149 stars, 67 downloads/week
- note: All stuck pre-1.0 or idle (inferred).

### Schema authoring in JS/TS
- source: https://www.npmjs.com/package/@alleyford/schematic
- date: schematic 2024-01; section-schema-generator 2.1.0 2026-06; shopify-schema-utils 2025-06
- who: developer
- kind: tool
- evidence: npm descriptions
- weight: 199-402 downloads/week
- note: Many small attempts, little adoption; section-schema-generator targets Hydrogen.

### shopify-codegen: TypeScript types from section schema
- source: https://www.npmjs.com/package/shopify-codegen
- date: 1.3.5, 2026-01-06
- who: developer
- kind: tool
- evidence: registry: "Various Shopify codegen tools"; search summary says it scans sections/*.liquid (snippet only for that)
- weight: 95 downloads/week; MIT
- note: Types for JS/TS consumers, not checks of Liquid usage. No settings/metafield/metaobject type generator for Liquid found.

## Store data, definitions, sync, settings merge

### @notambourine/metafields and metaobjects-manager: definition sync CLIs
- source: https://www.npmjs.com/package/@notambourine/metafields
- date: 0.7.0, 2026-12-10; @mraichelson/metaobjects-manager 1.1.1 2026-12-08
- who: developer
- kind: tool
- evidence: "Create-only Shopify custom-data schema CLI"
- weight: 134 and 90 downloads/week
- note: Need a store and Admin token; do not feed local fixtures or theme checks.

### No theme dev-store seeding/fixture tool with adoption found
- source: https://www.npmjs.com/package/local-storefront
- date: accessed 2026-12-23
- who: developer
- kind: statement
- evidence: gh and npm searches for seed/fixtures returned none; only local-storefront and offline-preview carry their own JSON store data
- weight: -
- note: Fixture format is per tool; no shared one.

### JSON template / settings merge tools
- source: https://www.npmjs.com/package/@smartimpact-it/json-merge-shopify
- date: 1.1.2 2026-12-15; json-template-merge 2022-03
- who: developer
- kind: tool
- evidence: "A git merge driver ... to handle Shopify's JSON templates"
- weight: 230 and 18 downloads/week
- note: Solve merchant-vs-developer JSON conflicts; shopify-settings-control archived (2021).

### Shopkeeper (The Beyond Group): settings and deploy CLI
- source: https://github.com/TheBeyondGroup/shopkeeper
- date: pushed 2026-12-22; npm 1.1.2 2025-06
- who: vendor
- kind: tool
- evidence: README: manage settings, deploy theme changes
- weight: 66 stars; ~1-2k downloads/week; MIT
- note: Alive; deploy/settings only.

### Paid: theme update / merge apps
- source: https://apps.shopify.com/cherrypatch
- date: accessed 2026-12-23
- who: vendor
- kind: tool
- evidence: search summary (snippet only): Cherrypatch $9.99/month; Theme Updater (Out of the Sandbox), Theme Companion, ThemeUp, Snapty have free tiers
- weight: prices unverified
- note: Merchant-facing, not developer test tooling.

## Visual regression, CI, deploy, profiling, paid

### No developer-oriented visual regression tool for themes
- source: https://community.shopify.com/t/which-visual-testing-tools-integrate-best-with-shopify/306192
- date: accessed 2026-12-23
- who: developer
- kind: request
- evidence: search summary: thread unanswered (snippet only); gh search 'shopify visual regression' returned nothing
- weight: -
- note: BackstopJS/Percy used generically. Paid apps Testral (launched 2026-05) and StoreGuard do merchant monitoring (snippet only).

### Theme CI actions
- source: https://github.com/Shopify/theme-check-action
- date: official 2026-01; matthew-petrie/shopify-theme-actions 2023-03
- who: developer
- kind: tool
- evidence: gh search
- weight: theme-check-action 51 stars, lighthouse-ci-action 132; third-party deploy actions 0-33 stars
- note: CI covers lint, Lighthouse, deploy. No render or behaviour test step, except local-storefront's documented workflow.

### climaybe (Electric Maybe): CI/CD scaffolding plus agent rules
- source: https://www.npmjs.com/package/climaybe
- date: 3.20.4, 2026-12-13
- who: vendor
- kind: tool
- evidence: README: theme CI/CD (GitHub Actions, branches, multi-store)
- weight: 777-1516 downloads/week; MIT
- note: Alive; no rendering or testing.

### Profiling
- source: https://github.com/Shopify/shopify-theme-inspector
- date: pushed 2025-05
- who: official
- kind: tool
- evidence: "Chrome DevTools plugin that visualizes Shopify Liquid render profiling data"
- weight: 184 stars
- note: Needs a store; local-storefront adds a local `profile` with deterministic points.

### Paid AI theme editors
- source: https://apps.shopify.com/ai-code-fixer
- date: accessed 2026-12-23
- who: vendor
- kind: tool
- evidence: search summary (snippet only): SK Claude Theme Editor $19/month Starter
- weight: unverified
- note: Also LiquidDaddy, Wiz AI, UIdesign AI (generators, snippet only). No paid developer testing tool found.

## Dead official predecessors (context)

### Theme Kit, shopify_theme, theme-check (Ruby), theme-check-vscode: replaced by Shopify CLI and theme-tools
- source: https://github.com/Shopify/themekit
- date: theme-check archived 2024-07
- who: official
- kind: statement
- evidence: themekit README: "Theme Kit has been deprecated. Theme developers should use Shopify CLI"
- weight: themekit 1335 stars
- note: Lesson: anything that duplicates the CLI's job gets absorbed.

## npm names (registry checked 2026-12-23)

- taken: liquidkit, theme-test, themekit, theme-tools (security holding), shopify-theme-tools, liquid-harness (Liquid AI), liquid-linter, liquid-test-runner, local-storefront, lsf (per local-storefront docs), shopify-theme-devtools, shopify-codegen, climaybe
- free (404): liquid-test, liquidtest, liquid-spec, liquid-assert, liquid-check, liquid-lint, liquid-types, liquid-render, liquid-preview, liquid-kit, liquidbook, liquid-lab, liquid-unit, liquidunit, liquid-workbench, theme-lab, themebench, theme-bench, snippet-test, sectionbook, shopify-test, shopify-theme-test, storefront-test
- note: liquidbook is taken on rubygems; liquid-spec is Shopify's repo name.

## Coverage limits

- npm, rubygems, crates, PyPI, GitHub repo search, VS Code marketplace searched by keyword; GitHub Marketplace and Product Hunt only through repo search and web search.
- Not searched: Open VSX, Packagist, Go and NuGet registries, JetBrains marketplace, Chrome Web Store, Reddit directly, private/agency tooling, GitHub code search.
- Prices are from search summaries of App Store listings (snippet only).
- Fidelity of any renderer is its author's claim; nothing was run.

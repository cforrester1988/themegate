# Discussions: what theme developers say off GitHub

Accessed 2026-12-23. community.shopify.dev = "SDC" (Discourse JSON read in full unless marked).

## Theme editor, Git and multi-store sync

### Theme editor customisations per store collide with one shared codebase
- source: https://community.shopify.dev/t/best-practice-for-github-managed-theme-across-3-stores-with-independent-customization-json/19678
- date: 2025-07-22
- who: developer
- kind: complaint
- evidence: "we've run into a serious problem. When one store (say, EU) makes a customization via the theme editor"
- weight: 355 views, 3 likes, 4 posts
- note: reply (Luke) keeps per-store main/staging branches driven by Buddy or GitHub Actions with pull-then-push; staff points to community tool TheBeyondGroup/shopkeeper (inferred: no first-party answer)

### Canvas themes have no GitHub integration, so client work has no safe merge path
- source: https://community.shopify.dev/t/question-canvas-github-integration/40286
- date: 2026-12-02
- who: developer
- kind: complaint
- evidence: "Without GitHub integration for Canvas themes, there's no safe way to combine both."
- weight: 109 views, 9 likes; staff: "definitely on our radar"
- note: proposed workaround (another user): pull into a branch before each deploy, merge, push back with --only --nodelete

### Editor shows false "override changes" prompt
- source: https://community.shopify.dev/t/theme-editor-showing-false-override-changes-prompt/28374
- date: 2026-01-16
- who: developer
- kind: complaint
- evidence: "Override prompt appears randomly, even with no conflicts present"
- weight: 178 views, 5 posts

## Theme Check, JSON and editor tooling

### Theme Check ignores Liquid inside HTML comments that the server executes
- source: https://community.shopify.dev/t/shopify-theme-check-ignores-liquid-within-html-comments/28183
- date: 2026-01-10
- who: developer
- kind: complaint
- evidence: "shopify theme check should handle liquid within HTML comments, since Shopify's server-side implementation seem to parse that normally"
- weight: 149 views; staff confirmed bug, no ETA

### Pattern used by Horizon trips a severe Theme Check error
- source: https://community.shopify.dev/t/capturing-content-for-block-theme-check-error/18359
- date: 2025-07-02
- who: developer
- kind: complaint
- evidence: "A common approach used by the devs on the Horizon theme throws a 'severe' error."
- weight: 406 views, 7 posts; staff: disable/downgrade it

### Server-side JSON parsing change blocked theme updates for older locale files
- source: https://community.shopify.dev/t/locales-json-checks-preventing-theme-updates/33283
- date: 2026-04-14
- who: developer
- kind: complaint
- evidence: "lot of merchants over the past few weeks unable to update themes due to some invalid JSON in older theme versions"
- weight: 219 views; staff confirmed a regression
- note: theme vendor/support side; local validation would not have matched the server change (inferred)

### Synced JSON templates carry comments, so editors without JSONC flag them
- source: https://community.shopify.dev/t/error-reported-by-theme-check-when-opening-synced-json-template-files-due-to-injected-comments-from-the-theme-editor/28711
- date: 2026-01-24
- who: developer
- kind: complaint
- evidence: "Synced json template files include an injected comment that VSCode/Theme Check complains is not valid JSON."
- weight: 184 views; resolved as wrong VS Code extension

## Updating customised themes, multi-store

### Updating a customised theme is so painful that shops stay years behind
- source: https://community.shopify.com/t/how-to-update-your-shopify-theme-without-losing-your-custom-code/686447
- date: 2026-09-22
- who: developer
- kind: complaint
- evidence: "I still open stores running versions from three years back for exactly this"
- weight: 646 views, 10 likes, 10 posts
- note: workaround: duplicate, compare old and new code by hand, reapply documented edits; dozens of same-titled threads 2022-2025 in community.shopify.com search

### Dawn major-version upgrade "really painful"; AI/custom sections need hand migration
- source: https://community.shopify.dev/t/ai-generated-sections-and-upgrades/19457
- date: 2025-07-18
- who: developer
- kind: request
- evidence: "Recently I upgraded a theme from Dawn v6 to the latest version and it was really painful."
- weight: 434 views
- note: asks for a keep/drop UI

### Advice to newcomers: duplicate theme, Git, avoid editing theme files
- source: https://community.shopify.com/t/need-advice-on-organizing-theme-customizations/644249
- date: 2026-06-30
- who: developer
- kind: workaround
- evidence: "updates can overwrite your custom CSS and code edits"
- weight: 282 views, 9 likes

### Settings data collides across branches/stores; automated merges fail
- source: https://community.shopify.com/t/shopify-multi-store-setup-with-github-sync/67082
- date: accessed 2026-12-23
- who: developer
- kind: complaint
- evidence: "snippet only: merge action fails if templates, settings_data or locales files changed"
- note: snippet only; community npm @smartimpact-it/json-merge-shopify exists as a homemade merge driver

### Long-standing: section data in JSON templates causes merge conflicts
- source: https://community.shopify.com/t/what-s-your-development-workflow-for-shopify-2-0/65298
- date: 2021-09-21
- who: developer
- kind: complaint
- evidence: "it does produce some merge conflicts between the two branches which all seem to be caused by the section data"
- weight: 425 views
- note: older, still the same shape in 2025 threads (inferred)

## theme dev, sync, local development

### --theme-editor-sync deletes JSON files edited by external tools
- source: https://community.shopify.dev/t/theme-editor-sync-deletes-json-files-when-modified-externally-e-g-by-ai-coding-tools/28292
- date: 2026-01-13
- who: developer
- kind: complaint
- evidence: "the CLI deletes the file entirely instead of syncing or merging"
- weight: 368 views, 11 likes, 3 developers confirm
- note: staff promised fixes; one dev stopped using the flag

### Developers avoid the editor-sync flag
- source: https://community.shopify.dev/t/theme-editor-sync-deletes-json-files-when-modified-externally-e-g-by-ai-coding-tools/28292
- date: 2026-01-13
- who: developer
- kind: workaround
- evidence: "I just avoid the flag"
- weight: +1
- note: gave up

### theme dev cart AJAX returned 401
- source: https://community.shopify.dev/t/cli-theme-dev-cart-ajax-401/28826
- date: 2026-01-27
- who: developer
- kind: complaint
- evidence: "any requests made to the cart ajax API seem to result in a 401"
- weight: 2247 views, 33 likes, 67 posts
- note: local proxy fidelity

### theme dev cart requests rate-limited (429)
- source: https://community.shopify.dev/t/429-too-many-requests/29212
- date: 2026-02-03
- who: developer
- kind: complaint
- evidence: "The local dev server at http://127.0.0.1:9292 starts returning HTTP 429"
- weight: 2344 views, 18 likes, 56 posts

### theme dev cannot serve subfolder markets; lose hot reload using preview URL
- source: https://community.shopify.dev/t/default-market-not-respected-by-shopify-theme-dev/39698
- date: 2026-11-13
- who: developer
- kind: complaint
- evidence: "subfolder based markets don't work within local development anyway"
- weight: 87 views

### theme dev prompts block non-interactive use
- source: https://community.shopify.dev/t/feature-request-add-non-interactive-reconciliation-strategy-flag-for-shopify-theme-dev/34135
- date: 2026-05-11
- who: developer
- kind: request
- evidence: "Failed to prompt: Reconciliation Strategy"
- weight: 3 voices, 3 likes
- note: concurrently/turbo/CI/agents

### Vite + theme editor broke on Chrome Local Network Access
- source: https://community.shopify.dev/t/theme-editor-major-cors-issues-for-theme-developers-using-vite/25694
- date: 2025-11-14
- who: developer
- kind: complaint
- evidence: "This is currently blocking my team's workflow completely"
- weight: 733 views, 6 likes
- note: staff hit it too

### Slow preview of section/block changes
- source: https://community.shopify.com/t/section-blocks-not-updating-using-shopify-theme-dev/326970
- date: 2025-08-18
- who: developer
- kind: complaint
- evidence: "This is a terrible dev experience. It's driving me crazy."
- weight: 232 views; 2024 original post same

### theme dev served the published theme instead of local files
- source: https://community.shopify.com/t/why-isnt-my-local-shopify-theme-dev-rendering-changes/298741
- date: 2024-02-22
- who: developer
- kind: complaint
- evidence: "localhost is showing the published theme and not my local files"
- weight: 1261 views, 33 likes
- note: 2024 CLI bug, probably fixed (inferred)

### No local Liquid server (old, still structurally true)
- source: https://community.shopify.com/t/simple-changes-to-improve-insanely-slow-theme-development-on-shopify/23905
- date: 2020-10-29
- who: developer
- kind: complaint
- evidence: "Shopify has no Local Development solution whatsoever"
- weight: 217 views, 2 posts
- note: evidence also of low engagement

### Offline development asked, barely engaged
- source: https://community.shopify.com/t/offline-development-without-internet-access/249281
- date: 2023-09-10
- who: developer
- kind: request
- evidence: "Is there a way I can setup my local machine to do development of my store completely offline?"
- weight: 437 views, 1 reply
- note: EVIDENCE AGAINST strong demand

### Liquid language server crashes offline
- source: https://community.shopify.dev/t/liquid-language-server-crashes-if-used-offline/25553
- date: 2025-11-13
- who: developer
- kind: complaint
- evidence: "Using LSP offline shouldn't crash the server"
- weight: 114 views
- note: telemetry also complained about

## Testing and debugging

### Local lint passes but real engine renders differently (whitespace)
- source: https://dev.to/iamrobindhiman/the-liquid-you-lint-isnt-the-liquid-shopify-runs-5bhp
- date: 2026-07-16
- who: developer
- kind: complaint
- evidence: "The Liquid was correct. The tool that checked it wasn't running the same Liquid that Shopify runs."
- note: EVIDENCE AGAINST non-Ruby local tests. Its claim that theme check runs LiquidJS looks wrong (theme-tools has its own parser and does not render) - inferred

### Private Playwright release gate for cart/checkout regressions
- source: https://community.shopify.com/t/using-a-small-release-gate-to-reduce-repeated-shopify-regression-work/621428
- date: 2026-05-06
- who: developer
- kind: tool
- evidence: "Manual QA often has to repeat the same regression checks again and again"
- weight: 423 views, 3 likes
- note: runs against a live demo store, not local Liquid

### Playwright on preview URL is the recommended way; theme editor hard to automate
- source: https://community.shopify.dev/t/automate-shopify-theme-customizer-ui-using-playwright/36121
- date: 2026-07-17
- who: developer
- kind: workaround
- evidence: "I heavily use Playwright / Chrome / Safari MCP to test my Shopify apps / theme changes."
- weight: 200 views
- note: E2E on real store preferred over local render

### Seeding a test store is slow, so E2E only before release
- source: https://community.shopify.dev/t/how-are-you-using-playwright-to-test-shopify-apps-and-extensions/35407
- date: 2026-06-20
- who: developer
- kind: statement
- evidence: "Shopify limitations make it slow to seed a test environment"
- weight: 172 views, 1 reply
- note: app context

### LiquidJS + Jest harness to render theme templates for SSR tests
- source: https://www.freshworks.com/saas/eng-blogs/parsing-shopify-liquid-templates-ssr/
- date: 2023-11-03
- who: vendor
- kind: workaround
- evidence: "uses LiquidJS to parse and render Shopify Liquid templates" (search summary)
- note: snippet only; fetched page text was mostly navigation

### Local section library with mock-data previews
- source: https://github.com/ronaklalwanii/shopify-sections
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: "snippet only: previews each section with mock data using liquidjs and a mock Shopify layer"
- note: snippet only

### Liquid snippet tester that still needs a live store
- source: https://github.com/gnikyt/liquid-fn-tester
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: "snippet only: runs snippets on the live store; earlier Ruby approach lacked Shopify filters"
- note: snippet only; fidelity forced a store round trip

### Profiler data not available through an API
- source: https://community.shopify.dev/t/request-official-api-or-partner-beta-for-theme-inspector-liquid-profiling-data/35788
- date: 2026-07-04
- who: vendor
- kind: request
- evidence: "title: request official API or partner beta for Theme Inspector Liquid profiling data"
- weight: 1 post
- note: search blurb only

## Build pipeline, TypeScript, Tailwind

### Teams bolt Vite + SCSS/TS onto themes
- source: https://community.shopify.dev/t/how-do-you-handle-modern-shopify-theme-development/16176
- date: 2025-05-27
- who: developer
- kind: workaround
- evidence: "It gives me a great setup with hot reload, SCSS/TS support, and outputs everything into the assets folder"
- weight: 813 views, 8 posts
- note: 3+ voices use Barrel shopify-vite; own TS boilerplates

### Merchant editor commits vs built assets need CI and branch choreography
- source: https://community.shopify.dev/t/optimizing-shopify-theme-development-with-vite-deployment-challenges-workflow-suggestions/9438
- date: 2025-02-26
- who: developer
- kind: workaround
- evidence: "For changes coming from the theme editor done by the merchant I use GitHub actions."
- weight: 980 views

### Tailwind widely used in themes, endorsed by staff
- source: https://community.shopify.dev/t/tailwind-for-scalable-theme/775
- date: 2024-10-24
- who: developer
- kind: statement
- evidence: "never looked back"
- weight: 4779 views, 12 likes
- note: highest view count of any tooling topic read

### Liquid inside comments in stylesheet tags leaks; only Theme Check guards it
- source: https://community.shopify.dev/t/liquid-comments-leak-lines-with-the-colon-character/36374
- date: 2026-07-27
- who: developer
- kind: complaint
- evidence: "I ... have a heavily customized theme-check system so this slipped through"
- weight: 107 views
- note: CSS inside Liquid tags is a blind spot

## Schema reuse, types, editor support

### Theme blocks lack the repeater section blocks had (metaobject lists)
- source: https://community.shopify.dev/t/missing-repeater-functionality-on-theme-blocks/10253
- date: 2025-03-06
- who: developer
- kind: complaint
- evidence: "Makes it kinda tough 100% migrating to theme blocks."
- weight: 1383 views, 21 likes, 23 posts
- note: platform gap, not tooling

### Developers look for a working formatter/completion extension
- source: https://community.shopify.dev/t/preferred-liquid-code-formatter/13319
- date: 2025-04-10
- who: developer
- kind: request
- evidence: "support seems to be declining and I can't reach the developer"
- weight: 1753 views
- note: about third-party Panoply extension; staff points to official one

### Prettier mangles LiquidDoc params
- source: https://community.shopify.dev/t/prettier-not-formatting-doc-blocks-correctly/27551
- date: 2025-12-18
- who: developer
- kind: complaint
- evidence: "@param declarations are getting reformatted improperly"
- weight: 107 views
- note: staff could not reproduce

### Theme version bump went from 2 to 183 Theme Check errors
- source: https://community.shopify.dev/t/new-horizon-3-5-0-update-now-183-errors/32475
- date: 2026-03-19
- who: developer
- kind: complaint
- evidence: "I'd love to be able to depend on shopify theme check"
- weight: 190 views
- note: non-technical merchant using Claude Code; Shopify themes should ship clean

## Theme Store vendors

### Dawn-derived themes are ineligible even if rewritten
- source: https://community.shopify.dev/t/theme-store-eligibility-theme-originally-started-from-dawn-substantially-rebuilt/38534
- date: 2026-10-12
- who: official
- kind: statement
- evidence: "replacing all Dawn code and component architecture would not make a theme that started from Dawn eligible"
- weight: 152 views
- note: vendors start from Skeleton or scratch

### Rejections without actionable feedback, 90-day wait
- source: https://community.shopify.dev/t/need-clarity-on-theme-rejection-after-final-submission-attempt/16819
- date: 2025-06-06
- who: developer
- kind: complaint
- evidence: "I couldn't get a clear explanation for the rejection."
- weight: 173 views
- note: design judgement; a linter would not help (inferred)

## Canvas, headless, direction of platform

### Canvas themes without app blocks alarm app devs
- source: https://community.shopify.dev/t/meet-canvas-a-new-way-for-merchants-to-design-their-online-store-with-sidekick/38212
- date: 2026-10-01
- who: developer
- kind: complaint
- evidence: "We are overwhelmed with all these changes!"
- weight: 2136 views, 89 likes, 55 posts
- note: platform churn is a risk to any theme tool

### Shopify says JSON templates stay supported, invests in Liquid block templates
- source: https://community.shopify.dev/t/liquid-templates-with-block-render-is-a-flexibility-regression/36236
- date: 2026-07-22
- who: official
- kind: statement
- evidence: "JSON templates will always be supported"
- weight: 255 views
- note: ben.sehl; tools tied to JSON templates remain valid but will not be the frontier

### Headless is chosen for requirements, not tooling
- source: https://community.shopify.com/t/what-have-you-built-with-hydrogen-that-a-liquid-theme-genuinely-couldnt-do/658375
- date: 2026-07-29
- who: developer
- kind: statement
- evidence: "it's not about making a storefront look better"
- weight: 168 views
- note: EVIDENCE AGAINST "go headless because of tooling": not found

## Thin or absent (searches done 2026-12-23)

### Stack Overflow has almost no theme-tooling discussion since 2023
- source: https://api.stackexchange.com/2.3/search/advanced?tagged=shopify&q=testing&site=stackoverflow
- date: accessed 2026-12-23
- who: developer
- kind: statement
- evidence: "no result for tags shopify+testing/lint/debugging after 2022 concerns Liquid testing"
- note: checked q=testing, unit-testing, local, debugging, lint, git, performance, plus unanswered shopify+liquid since 2024

### Hacker News has no thread on Liquid testing or theme tooling
- source: https://hn.algolia.com/?q=liquid+templating+testing
- date: accessed 2026-12-23
- who: developer
- kind: statement
- evidence: "0 hits for "liquid templating testing""
- note: EVIDENCE AGAINST broad demand

### Reddit refused automated access
- source: https://www.reddit.com/r/shopifyDev/
- date: accessed 2026-12-23
- who: developer
- kind: statement
- evidence: "HTTP 403 on search.json"
- note: not read; web search surfaced no Reddit threads either

## Testing, debugging, strictness (second pass)

### Manual whole-site check after every client change
- source: https://community.shopify.dev/t/how-do-you-guys-test-your-client-websites/32531
- date: 2026-03-23
- who: developer
- kind: complaint
- evidence: "after each change I am manually testing the whole website for 30 minutes"
- weight: 97 views; 5 clients
- note: staff answer: Theme Check, then Playwright/Cypress

### Local tools did not flag code that stricter parsing would reject
- source: https://community.shopify.dev/t/stricter-liquid-parsing-for-themes-and-theme-app-extensions/28294
- date: 2026-01-14
- who: developer
- kind: complaint
- evidence: "shopify theme check and the VS Code plugin don't pick up most of the examples in the migration guide"
- weight: 263 views
- note: staff suggested Cursor plus the .md guide

### No native debugger, silent Liquid failures; built an in-theme devtools panel
- source: https://dev.to/yakohere/stop-consolelog-debugging-your-shopify-themes-theres-a-better-way-of5
- date: 2026-01-11
- who: developer
- kind: tool
- evidence: "Most developers resort to sprinkling {{ some_object | json }} throughout their code"
- weight: 5 reactions, 4 comments

### New platform limit of 300 theme blocks found only by error
- source: https://community.shopify.dev/t/a-theme-can-contain-at-most-300-theme-defined-blocks-new-error-message/35593
- date: 2026-06-26
- who: developer
- kind: complaint
- evidence: "No info about this limit was given"
- weight: 270 views, 8 likes
- note: local checks could encode limits (inferred)

## Schema reuse and types (homemade tools)

### Schema cannot be shared; developers generate it from JS
- source: https://github.com/AlleyFord/schematic
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: "You can't put schema into partials to be included, breaking all hopes of modularity or code reuse"
- weight: 599 npm downloads last month; original archived 2026-04-23, fork @anchovie91471/schematic

### Same need in 2020, webpack plugin
- source: https://dev.to/davidwarrington/building-shopify-section-schemas-with-javascript-3oco
- date: 2020-11-13
- who: developer
- kind: tool
- evidence: "sections can't be reused with different settings, this requires section files to be duplicated"
- note: old; theme blocks partly address

### Several small schema/type generators exist
- source: https://www.pkgstats.com/pkg:shopify-codegen
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: "snippet only: shopify-codegen generates TypeScript types from section schemas"
- weight: 454 npm downloads last month
- note: also shopify-schema-utils, @snailicide/vite-plugin-shopify-theme-schema, section-schema-generator: fragmented, low adoption

## Adoption figures (npm, 2026-11-23 to 12-22)

### vite-plugin-shopify is a mainstream add-on
- source: https://api.npmjs.org/downloads/point/last-month/vite-plugin-shopify
- date: 2026-12-22
- who: maintainer
- kind: statement
- evidence: "100924 downloads last month"
- note: against 550840 for @shopify/theme-check-node

### Shopkeeper (settings/deploy tool) has real use
- source: https://api.npmjs.org/downloads/point/last-month/@thebeyondgroup%2Fshopkeeper
- date: 2026-12-22
- who: maintainer
- kind: statement
- evidence: "6330 downloads last month"

## Coverage
- Long threads read only in part (first 5-14 posts; 56- and 67-post theme dev threads barely sampled).
- Not read: Reddit (403; search tool also refuses reddit.com), X/Bluesky (nothing surfaced), podcasts, newsletters, conference talks, Medium (none opened).
- Thin: types for settings/metafields/metaobjects, translations, fixtures/seed data, Liquid performance, monorepos.

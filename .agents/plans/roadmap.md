# Themegate roadmap

Themegate is a small command-line toolkit for people who build Shopify themes and apps. It starts as a stricter, faster theme checker and grows by modules that share one core. The [overview](specs/overview.md) says what it is and isn't, the [architecture](specs/architecture.md) how it's allowed to grow, the [findings](specs/findings.md) and [checks](specs/checks.md) specs what it promises, and [decisions.md](decisions.md) what's settled and why.

## Order of work

| # | Work area | Scope | Depends on | Status |
| --- | --- | --- | --- | --- |
| | **Stage 1: a checker worth running** | | | |
| 1 | [project-setup](project-setup.done.md) | Repository, Rust toolchain, an empty `gate` command, CI | nothing | done, 65796e3 |
| 2 | [shopify-checks](shopify-checks.done.md) | `gate check` runs every Theme Check rule through Shopify's library | 1 | done, 15653d1 |
| 3 | [undefined-settings](undefined-settings.done.md) | The first check of our own: settings that no schema defines | 2 | done, 0e84b30 |
| 4 | [findings-output](findings-output.md) | JSON and GitHub output, and an honest "finished" signal | 3 | ready |
| 5 | [findings-baseline](findings-baseline.md) | Accept today's findings, report only new ones | 4 | ready |
| 6 | [theme-trial](theme-trial.md) | A month of real use beside stage 2; not a branch | 5 | ready |
| | **Stage 2: types** | | | |
| 7 | [type-tracking](type-tracking.md) | Port Shopify's type tracking and its tests to Rust | 5 | ready |
| 8 | [object-properties](object-properties.md) | `product.titel`, behind an option until it's precise enough | 7 | ready |
| 18 | [definition-sources](definition-sources.done.md) | Metafield and metaobject definitions from stores and apps, in one committed file | 1; its config option needs 3 | done, 1e830c6 |
| 9 | [metafield-definitions](metafield-definitions.md) | Metafields the store doesn't define | 8, 18 | ready |
| 19 | [metaobject-definitions](metaobject-definitions.md) | Metaobject types and fields that don't exist | 9 | ready |
| 20 | [definition-values](definition-values.md) | A missing `.value`, and comparisons a definition rules out | 19 | ready |
| 21 | [following-values](following-values.md) | Types through undocumented snippets, and keys built from known text | 19 | ready |
| 22 | [definition-changes](definition-changes.md) | What a changed definition or another store would break | 19 | ready |
| 10 | [snippet-arguments](snippet-arguments.md) | Variables of the wrong type passed to a documented snippet | 8 | ready |
| | **Stage 3: rename** | | | |
| 11 | [rename-setting](rename-setting.md) | Rename a setting in schemas, Liquid and JSON, with a preview | 5 | ready |
| | **Stage 4: apps** | | | |
| 12 | [app-extensions](app-extensions.md) | Check the theme app extensions inside an app project | 5 | ready |
| 13 | [app-definitions](app-definitions.md) | Check extension Liquid against the definitions in `shopify.app.toml` | 12, 19 | ready |
| | **Stage 5: release** | | | |
| 14 | [npm-release](npm-release.md) | npm packages and the release workflow, then the first public version | 5, and the trial judged | ready |
| | **Stage 6: tests, only if someone wants them** | | | |
| 15 | [liquid-engine](liquid-engine.md) | Run Shopify's own Ruby engine inside `gate` | the gate after 14 | ready |
| 16 | [snippet-tests](snippet-tests.md) | `gate test`: render a snippet with test data and compare | 8, 15 | ready |
| 23 | page-rendering | Render every template of a theme with its real settings and sample store data, and report what breaks or changes | 16 | needs a plan |
| | **Later** | | | |
| | not planned | Translations called without an argument they need. One real theme had 2 in 688 calls, neither a clear mistake | someone asking | |
| 17 | [embedded-css](embedded-css.md) | A probe: can an existing CSS checker read the CSS inside Liquid? | 5 | ready |

"Ready" means the plan is complete. An item starts only when everything it depends on is done.

## Rules of order

- **One item at a time on shared files.** Items 2 to 5 build on each other. After 5, items 7 and 11 can run side by side, and so can 12 with either. Items 8, 9, 10 and 19 to 21 all touch the type model, so they go one after another. Item 18 adds a reader and a model of its own to the core and shares only the config reader, so it can start right after 1 and run beside 2 to 7. The numbers are names, not the order: the table is the order.
- **The trial runs alongside.** Item 6 starts when 5 is merged and doesn't hold up stages 2 to 4. It's judged before item 14 publishes anything.
- **Readable before merged.** Every branch follows the code rules in the architecture spec, and every review includes its reading part (CR7). A branch that works but is hard to follow isn't done.
- **Gate before anything public.** Item 14 may build and test packages privately. Making the repository public, reserving names and publishing each need the user's yes at that moment.
- **Gate before stage 6.** After the first public version, show it to about five theme developers. Stage 6 starts only if the user or one of them wants snippet tests. The user asked on 2026-12-23 for fast rendering during development, for single files and whole projects, so that small mistakes are gone before the final preview on Shopify. First check whether Shopify has released its own local renderer, and whether Canvas themes can be used with Git yet.
- **Item 14 can move earlier.** It needs only stage 1, so it can go ahead of 7 to 13 if the user wants to publish sooner.
- **Before each stage,** look at the `theme-check` releases and Shopify's changelog for a check that does the same job. If Shopify has shipped it, drop ours and record that in decisions.md.
- **After each stage,** rerun the reference themes and record time and memory in the overview's table.

## When to stop

- Shopify ships its own fast `theme check` program with an undefined-settings check. Keep only what it still misses.
- The trial caught nothing that Theme Check missed. Keep the tool private and skip stage 5.
- Object properties can't get below 1 wrong report in 20 after two rounds of corrections. Leave them behind their option and go on.

## Current state

`gate check` runs Shopify's own rules and finds the same as Shopify's CLI on Horizon, Dawn and the private theme. `UndefinedSetting`, the first check of our own, reports settings that no schema defines: 22 on Horizon, 4 on Dawn, all confirmed by hand. `gate definitions` turns results saved with Shopify's CLI into one definitions file. It has only been tried on results written by hand, so a real one still has to be checked. Item 4 comes next and needs nothing from the user.

# Themegate roadmap

Themegate is a small command-line toolkit for people who build Shopify themes and apps. It starts as a stricter, faster theme checker and grows by modules that share one core. The [overview](specs/overview.md) says what it is and isn't, the [architecture](specs/architecture.md) how it's allowed to grow, the [findings](specs/findings.md) and [checks](specs/checks.md) specs what it promises, and [decisions.md](decisions.md) what's settled and why.

## Order of work

| # | Work area | Scope | Depends on | Status |
| --- | --- | --- | --- | --- |
| | **Stage 1: a checker worth running** | | | |
| 1 | [project-setup](project-setup.done.md) | Repository, Rust toolchain, an empty `gate` command, CI | nothing | done, 65796e3 |
| 2 | [shopify-checks](shopify-checks.done.md) | `gate check` runs every Theme Check rule through Shopify's library | 1 | done, 15653d1 |
| 3 | [undefined-settings](undefined-settings.done.md) | The first check of our own: settings that no schema defines | 2 | done, 0e84b30 |
| 4 | [findings-output](findings-output.done.md) | JSON and GitHub output, and an honest "finished" signal | 3 | done, 970c4ef |
| 5 | [findings-baseline](findings-baseline.done.md) | Accept today's findings, report only new ones | 4 | done, 638642a |
| 6 | [theme-trial](theme-trial.md) | A month of real use beside stage 2; not a branch | 5 | running until 2027-01-22 at the earliest |
| | **Stage 2: types** | | | |
| 7 | [type-tracking](type-tracking.done.md) | Port Shopify's type tracking and its tests to Rust | 5 | done, bf5f20a |
| 8 | [object-properties](object-properties.done.md) | `product.titel`, behind an option until it's precise enough | 7 | done, da8d55e, off by default |
| | **Stage 3: rendering** | | | |
| 15 | [liquid-engine](liquid-engine.done.md) | Run Shopify's own Ruby engine inside `gate` | 5 | done, 0586a7e |
| 24 | [rendering-base](rendering-base.done.md) | Shopify's filters and objects and a sample store, shared by pages and tests | 8, 15 | done, a2563b5 |
| 23 | [page-rendering](page-rendering.done.md) | `gate render`: every section of every template with its real settings; reports what breaks | 24 | done, 0d5ce50 |
| 27 | [watch-option](watch-option.md) | `--watch` for `gate check` and `gate render`: a result after every save, for people, editors and agents | 23 | step 1, `gate check --watch`, in `main` (2349356) |
| 16 | [theme-tests](theme-tests.md) | Tests for snippets, blocks and sections in Vitest, with `gate` rendering the Liquid | 23, 24, 27 | ready |
| 25 | [sample-store](sample-store.md) | Sold out, empty cart, a second language, metafields, and a theme's own data | 18, 23 | steps 1 and 2 in `main` (a3e643b) |
| 26 | [rendered-html](rendered-html.md) | Text escaped twice, broken nesting, empty CSS values, repeated IDs | 23, judged | ready |
| | **Stage 4: definitions and arguments** | | | |
| 18 | [definition-sources](definition-sources.done.md) | Metafield and metaobject definitions from stores and apps, in one committed file | 1; its config option needs 3 | done, 1e830c6 |
| 9 | [metafield-definitions](metafield-definitions.done.md) | Metafields the store doesn't define | 8, 18 | done, 8d183ed, off by default |
| 19 | [metaobject-definitions](metaobject-definitions.done.md) | Metaobject types and fields that don't exist | 9 | done, b980f9f, off by default |
| 20 | [definition-values](definition-values.done.md) | A missing `.value`, and comparisons a definition rules out | 19 | done, 854685f, off by default |
| 21 | [following-values](following-values.done.md) | Types through undocumented snippets, and keys built from known text | 19 | done, 0e1c0be |
| 22 | [definition-changes](definition-changes.md) | What a changed definition or another store would break | 19 | ready |
| 10 | [snippet-arguments](snippet-arguments.md) | Variables of the wrong type passed to a documented snippet | 8 | ready |
| | **Stage 5: rename** | | | |
| 11 | [rename-setting](rename-setting.md) | Rename a setting in schemas, Liquid and JSON, with a preview | 5, 21 | on hold; preview built, not merged, its counts are taken again now that 21 is done |
| | **Stage 6: apps** | | | |
| 12 | [app-extensions](app-extensions.done.md) | Check the theme app extensions inside an app project | 5 | done, 67b25ec |
| 13 | [app-definitions](app-definitions.md) | Check extension Liquid against the definitions in `shopify.app.toml` | 12, 19 | ready |
| | **Stage 7: release** | | | |
| 14 | [npm-release](npm-release.md) | npm packages and the release workflow, then the first public version | 5, and the trial judged | ready |
| | **Later** | | | |
| | not planned | A command that compares two runs of `gate render`. Its output folder and any diff tool do that first | that being awkward in use | |
| | not planned | Real products saved from a store with Shopify's CLI, for `gate render` | a mistake that only real content shows (25, P3) | |
| | not planned | Translations called without an argument they need. One real theme had 2 in 688 calls, neither a clear mistake | someone asking | |
| 17 | [embedded-css](embedded-css.md) | A probe: can an existing CSS checker read the CSS inside Liquid? | 5 | ready |

"Ready" means the plan is complete. An item starts only when everything it depends on is done.

## Rules of order

- **One item at a time on shared files.** Items 2 to 5 build on each other. After 5, items 7 and 11 can run side by side, and so can 12 with either. Items 8, 9, 10 and 19 to 21 all touch the type model, so they go one after another. Item 18 adds a reader and a model of its own to the core and shares only the config reader, so it can start right after 1 and run beside 2 to 7. The numbers are names, not the order: the table is the order.
- **The trial runs alongside.** Item 6 starts when 5 is merged and doesn't hold up the stages after it. It's judged before item 14 publishes anything.
- **Readable before merged.** Every branch follows the code rules in the architecture spec, and every review includes its reading part (CR7). A branch that works but is hard to follow isn't done.
- **Gate before anything public.** Item 14 may build and test packages privately. Reserving names and publishing each need the user's yes at that moment.
- **Rendering comes early (D32).** The user wants fast rendering during development, for single files and whole projects, so that small mistakes are gone before the final preview on Shopify. Item 15 shares nothing with 7 and 8, so it can run beside them. The other rendering items go one after another, because they share the core's engine folder, but they can run beside 9 and 19 to 22. Before each, check whether Shopify has released its own local renderer.
- **Watching before tests.** Item 27 builds the engine that stays open, which 16 uses too. It helps from the first day without a test being written.
- **Item 14 can move earlier.** It needs only stage 1, so it can go ahead of 7 to 13 if the user wants to publish sooner.
- **Before each stage,** look at the `theme-check` releases and Shopify's changelog for a check that does the same job. If Shopify has shipped it, drop ours and record that in decisions.md.
- **After each stage,** rerun the reference themes and record time and memory in the overview's table.

## When to stop

- Shopify ships its own fast `theme check` program with an undefined-settings check. Keep only what it still misses.
- The trial caught nothing that Theme Check missed. Skip the release.
- Object properties can't get below 1 wrong report in 20 after two rounds of corrections. Leave them behind their option and go on.
- The engine needs over 10 seconds to parse Horizon, or `gate render` over 30 for the private theme. Stop and ask before building more on it.
- `gate render` isn't used, or finds nothing. It's judged after 10 days on which theme code was changed, with a log like the trial's. Item 26 starts only if it found something that `gate check` missed, or if the user wants it anyway. Tests (16) and sample data (25) don't wait for that.
- Shopify releases its own local renderer. Then the rendering items become a thin layer over it, or go.

## Current state

`gate check` runs Shopify's own rules and finds the same as Shopify's CLI on Horizon, Dawn and the private theme. `UndefinedSetting`, the first check of our own, reports settings that no schema defines: 22 on Horizon, 4 on Dawn, all confirmed by hand. `gate definitions` turns results saved with Shopify's CLI into one definitions file. It has been tried on a real store's definitions, and the file it wrote equals them. Results also come as JSON and as annotations on GitHub, and a run that couldn't finish always says so ([docs/output.md](../../docs/output.md)). `gate baseline write` accepts a theme's findings, so that only new ones are reported ([docs/baseline.md](../../docs/baseline.md)). With `--watch`, `gate check` stays open and says about a second after a save what's new and what's fixed (27). Stage 1 is built. The trial (item 6) runs since 2026-12-23. The core knows the type of 7 to 8 in 10 values whose properties a theme reads (7). Shopify's own Liquid engine runs inside `gate` (15) and prints what Shopify's code prints, with Shopify's most used filters and a small sample store (24), and says what it can't know instead of guessing: 115 of Horizon's 146 snippets render with nothing unknown, and 18 of Dawn's 40. `gate render` uses it for a theme's pages (23): the sections with their real settings, layouts, section groups, Liquid templates and the sections that no page has. It reports Liquid errors and missing translations, for the whole theme or only for what uses the files it's given, and says which files it never got to. It found no mistakes on Horizon, Dawn and the private theme, where 91 to 94% of the values they print are known, and it finds the one recorded defect of its kind in the private theme's history. It also tries states such as a sold-out product and an empty cart, further languages, and test data of the theme's own (25). The private theme takes 7 seconds without these and 9 to 10 with them, one section 1 to 2. Types also follow a value into the snippets that get it (21). `UnknownProperty` and `UnknownObjectProperty` report properties that don't exist (8). Both are off by default: on 100 public themes the first gave 14 reports, too few to know how often it's wrong. The user decides after the trial. `UndefinedMetafield` compares the metafields a theme reads with the definitions files (9), off by default as well: it gave no reports on the public themes, so how often it's wrong isn't known. `UndefinedMetaobject` does the same for metaobject types and their fields (19), off by default for the same reason. `MetafieldValue` reports a missing `.value` and comparisons that a definition rules out (20). It's off by default too: the public themes gave it almost nothing to check. In an app's folder `gate check` checks all theme app extensions in one report (12).

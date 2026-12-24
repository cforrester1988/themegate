# Theme app extensions (roadmap 12)

Status: done, merged in 67b25ec
Repository: themegate · Branch: `feature/app-extensions` from `main`
Verified against: Shopify's documentation on theme app extensions and `theme-check` 0.2.0, 2026-12-23
Specs: overview.md, findings.md (FN2), checks.md (the `UndefinedSetting` table)
Integrate: automatically, once the checks and review pass

## Goal
An app developer runs `gate check` in the app's folder and gets the same quick, honest check for the Liquid the app adds to stores. It's the first step into apps, kept small because little demand was found.

## Requirements
- R1 Finding them: in a folder with `shopify.app.toml` or a variant such as `shopify.app.staging.toml`, `gate check` finds every extension of type `theme` and checks each, in `extensions/` or in the folders `extension_directories` names. A path to one extension also works.
- R2 Shopify's rules run with their theme app extension settings, as Shopify's own tools do.
- R3 `UndefinedSetting` in extensions: `block.settings` is checked against the block's own schema. `settings` and `section.settings` belong to whichever theme the app is installed in, so they're unchecked.
- R4 One report for the whole app, with paths from the app's root and one exit code.
- R5 An app without a theme extension ends with code 0 and says that there was nothing to check, in the JSON too.
- R6 One baseline for the app, in the app's root.

## Acceptance criteria
- [x] A1 Finding them (R1, R4): an app with two theme extensions and one Function gives findings from both extensions with the right paths, and ignores the Function. The same with `extension_directories` set. Shown by: tests.
- [x] A2 Same findings as Shopify's CLI run on the extension's folder (R2). Shown by: the parity script on the small test app.
- [x] A3 Settings (R3): a missing `block.settings.x` is reported; `settings.x` and `section.settings.x` are counted as unchecked. Shown by: tests.
- [x] A4 Nothing to check (R5) and an extension whose TOML can't be read, which gives code 2 and names the file. Shown by: tests.
- [x] A5 Themes are unaffected: the reference-theme test gives the same results. Shown by: that test.
- [x] A6 Baseline (R6): accepted findings in one extension don't hide the same finding in the other. Shown by: a test.

## Out of scope
- Functions, UI extensions, the app's own code and `app config validate`'s work (D23).
- Limits on size and number of files. Shopify's documentation says 100 KB of Liquid and its CLI enforces 500 KB, and its tools already stop a deploy.
- Definitions in the TOML file: the next item.

## Decisions
D23 from the decisions log.
- P1 The test app is written for this project, so nobody's private app is needed. If the user offers one of theirs, it's treated like the private theme: read-only and unnamed.
- P2 Which app file counts isn't known, so every `shopify.app*.toml` is followed (orchestrator, unattended).
- P3 `extension_directories` is searched in all folders that fit and everything below them. Shopify's documentation, forum and CLI 5.2.4 disagree on the depth, and an extension too many is better than one missed (orchestrator, unattended).
- P4 A path or pattern in `extension_directories` that no folder fits makes the run unfinished, except the usual `extensions`, `extensions/*` and `extensions/**`. The CLI says nothing. The cost is that an app has to take out an old entry (orchestrator, unattended).
- P5 One extension given by its path is checked without a baseline, with paths from its own folder, and `gate baseline write` refuses it, so R6 holds (orchestrator, unattended).
- P6 A folder with both a theme and an app is checked as a theme, as before, and so is an app's folder whose config has a `root`. A warning on standard error says that the extensions weren't checked; the JSON says finished, because the theme was asked for. Any other `.theme-check.yml` in an app's folder isn't used, as with the CLI, and a warning says so (orchestrator, unattended).
- P7 The JSON has `extensions` only for an app, so a theme's output stays the same to the byte (orchestrator, unattended).
- P8 Messages about a TOML file may show names of folders from it. Values are never shown, and a syntax error gives only the line (orchestrator, unattended).
- P9 The `toml` crate reads the files, see D38.
- P10 Links inside the app are followed, except to a folder above; an extension that's reached in two ways is checked once, under its real path; a link out of the app is a problem only where the pattern fits (orchestrator, unattended). So is a link that leads nowhere (settled while building).
- P11 A setting's name used as a variable, such as `{{ heading }}`, is unknown in an app block. Shopify documents that only for theme blocks, and a text setting `product` would otherwise make `product.title` a wrong report (settled while building).
- P12 An app's own folder can be an extension too. Files of an extension inside another one count only for the inner one, because Shopify's rules would look at them twice (settled while building).

## Open decisions
None.

## Boundaries
Don't read other projects on this machine to find test material.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. A project can be a theme, an extension or an app (R1, R4, R5, A1, A4, A5).
2. Shopify's rules and ours for extensions (R2, R3, A2, A3).
3. The baseline and the documentation (R6, A6).

## Progress
All steps are done. `scripts/parity.py` runs on `tests/example-app/extensions/reviews` and `banner`.

Known limit: Shopify's object list is fetched once per extension.

## Review
Reviewed at 98abd9d by reading. Ten findings, all reproduced and fixed: extensions missed behind links, in folders that can't be opened, beside an extension in the app's own folder and with a pattern that fits nothing; a theme that isn't built yet; and smaller ones. The folder search was rewritten for them. The same reviewer read the fixes at 84c0987, and sixteen apps with awkward folders gave the right answer. Five small points were left. Fixed: a warning when a config's `root` leaves only the extension beside the app, clearer messages for that config and for a `/` between braces, and a name that isn't valid UTF-8 is a problem. Not changed: a link to a folder above, in the middle of a pattern, isn't followed, as the rule for links says.

## References
- An extension has `assets`, `blocks`, `snippets`, `locales` and `shopify.extension.toml`. The library picks its extension settings by itself when a folder has no `.theme-check.yml` but does have an extension or app TOML file.
- `extension_directories`: https://shopify.dev/docs/apps/build/cli-for-apps/app-configuration
- Names of app files and the folder `extensions`: https://shopify.dev/docs/apps/build/cli-for-apps/app-structure
- The two forms of `shopify.extension.toml`: https://shopify.dev/docs/apps/build/app-extensions/configure-app-extensions
- The files of a theme app extension and `type = "theme"`: https://shopify.dev/docs/apps/build/online-store/theme-app-extensions/configuration
- Not documented, read in the code of CLI 5.2.4: any `*.extension.toml` counts, `node_modules` is skipped, and `theme_app_extension` is another name for the type.

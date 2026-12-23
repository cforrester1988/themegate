# Theme app extensions (roadmap 12)

Status: ready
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
- [ ] A1 Finding them (R1, R4): an app with two theme extensions and one Function gives findings from both extensions with the right paths, and ignores the Function. The same with `extension_directories` set. Shown by: tests.
- [ ] A2 Same findings as Shopify's CLI run on the extension's folder (R2). Shown by: the parity script on the small test app.
- [ ] A3 Settings (R3): a missing `block.settings.x` is reported; `settings.x` and `section.settings.x` are counted as unchecked. Shown by: tests.
- [ ] A4 Nothing to check (R5) and an extension whose TOML can't be read, which gives code 2 and names the file. Shown by: tests.
- [ ] A5 Themes are unaffected: the reference-theme test gives the same results. Shown by: that test.
- [ ] A6 Baseline (R6): accepted findings in one extension don't hide the same finding in the other. Shown by: a test.

## Out of scope
- Functions, UI extensions, the app's own code and `app config validate`'s work (D23).
- Limits on size and number of files. Shopify's documentation says 100 KB of Liquid and its CLI enforces 500 KB, and its tools already stop a deploy.
- Definitions in the TOML file: the next item.

## Decisions
D23 from the decisions log.
- P1 The test app is written for this project, so nobody's private app is needed. If the user offers one of theirs, it's treated like the private theme: read-only and unnamed.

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
Not started.

## Review
Not reviewed.

## References
- An extension has `assets`, `blocks`, `snippets`, `locales` and `shopify.extension.toml`. The library picks its extension settings by itself when a folder has no `.theme-check.yml` but does have an extension or app TOML file.

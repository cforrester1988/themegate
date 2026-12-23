# Release research notes (2026-12-23)
## Q1 names
- npm/org/crates/PyPI/GitHub/.dev (pubapi.registry.google/rdap/domain/X.dev; 404=unregistered) checked by curl.
- themewright: npm/crates/PyPI free; GitHub org taken (themewright, "Theme Wright", themewright.com, created 2020); themewright.dev registered 2026-10-28; github.com/adan35/themewright = theme audit skill+CLI (pushed 2026-12-22). CONFLICT.
- liquid-strict: all free incl. .dev. Shopify has "strict Liquid" parser mode (shopify.dev/docs/storefronts/themes/tools/strict-liquid-migration).
- tillproof: npm, org, crates, PyPI, GH, .dev all free; repo name search 0; web search nothing.
- themegate, themeward, themelint, liquidgate, stallproof, storegauge, shopassay, themegauge: free on all; themeproof.dev taken.
## Q3 npm
- docs.npmjs.com/trusted-publishers: stage publish always allowed; configs after 2026-09-03 default stage; npm>=11.5.1 node>=22.14; provenance automatic (public repo+pkg, GH/GitLab); first publish within 2 days.
- npm 12.0.0 2026-07-08: "Dependency lifecycle scripts are now blocked by default unless allowed by the root package's allowScripts policy." latest 12.2.3.
- biome/oxlint latest: optionalDependencies only, no postinstall.
- docs.npmjs.com/staged-publishing: new package can be staged; public placeholder 0.0.0-stage; approve needs 2FA; npm>=11.15.0. docs cli v12 npm-trust: "package you're configuring must already exist"; need --allow-publish/--allow-stage-publish.
- npm downloads last month to 2026-12-22 (api.npmjs.org/downloads/point): linux-x64 gnu > linux-x64-musl > linux-arm64 > darwin-arm64/win32-x64.
- cargo-npm 0.1.6 (MIT, 2026-12-10, github.com/abemedia/cargo-npm); cargo-about 0.9.3; cargo-deny 0.22.3; cargo-audit 0.23.0; dist 0.34.0.
- crates.io: blog 2025-07-11 / 2026-01-21: first release manual; GitHub + GitLab.com.
## Q3 dist/generator
- cargo-dist v0.34.0 templates/installer/package.json: "postinstall": "node ./install.js"; @axodotdev/dist@0.34.0 confirms. npm/binary-install.js run(): !exists() ? install(true) -> with --ignore-scripts downloads from release host on first run.
- cargo-npm README (abemedia/cargo-npm): optionalDependencies + shim, libc detection, MIT, 8 stars.
## Q2
- theme-tools LICENSE.md: "Copyright 2022-present, Shopify Inc." MIT; crates theme-check/liquid-parser/liquid-ast 0.2.0 MIT on crates.io. cargo-about 0.9.3 (--fail).
## Q6
- phpstan.org/user-guide/baseline: message regex+count+path. eslint.org/docs/latest/use/suppressions: file+rule+count; exceeded -> all reported. herb-tools.dev/projects/linter: `herb:disable rule N`. Psalm: file+type+trimmed selected_text (vimeo/psalm src/Psalm/ErrorBaseline.php). ty baseline ruff PR#27636 merged 2026-10-26 (rule, columns, line count, source order; experimental). Ruff: no baseline (issue 1149), add-noqa. Biome: --suppress comments only.
## Q7
- ruff docs/linter.md exit 0/1/2; no schema version in JsonDiagnostic. biome reporters: json "experimental and may change in patch releases". svelte-check machine-verbose 0-based vs machine 1-based. Shopify CLI main packages/theme/src/cli/services/check/types.ts: {valid,issues[],errorCount,warningCount,infoCount}, --json-schema; cli-kit CHANGELOG 5.0.0 (2026-10-27) "typed JSON output ... update scripts for the new schemas". No version field.
## Q2 extra
- static.crates.io theme-check-0.2.0.crate ships LICENSE.md + ThirdPartyNotices.txt (minimatch Blue Oak 1.0.0, brace-expansion, balanced-match, nonrecursive-glob-match); Cargo licence field only "MIT".
- rust-lang.github.io/api-guidelines/necessities.html C-PERMISSIVE recommends MIT OR Apache-2.0.
- stable Rust 1.100.1 (static.rust-lang.org channel file, 2026-11-25).
## Conclusions (inferred)
- name tillproof; licence MIT OR Apache-2.0; hand-written platform packages; musl-only Linux; no crates.io at first; cargo-deny only; baseline = rule+path+line-text hash+count.

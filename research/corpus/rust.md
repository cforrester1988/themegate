# Language and libraries for a fast Liquid theme checker

Format: FORMAT.md. Crate versions from the crates.io API, accessed 2026-12-23.

## 0. Finding that changes the question: Shopify already ships a Rust Theme Check

### Shopify publishes official Rust crates `liquid-ast`, `liquid-parser`, `theme-check`
- source: https://github.com/Shopify/theme-tools (Cargo.toml, crates/), https://crates.io/crates/theme-check
- date: first publish 2026-11-11; crates.io max 0.2.0 (2026-12-01); main says 0.3.0; accessed 2026-12-23
- who: official
- kind: source-code
- evidence: "It reports the same offenses, with the same messages, positions and fixes." (theme-check 0.2.0 README)
- weight: repo 251 stars; theme-check crate 23 downloads; MIT; crate owners include shopify-cargo and a Shopify team
- note: library API (`theme_check::check`, `Checker`, custom checks over the AST, cancelable runs, MemoryFs). rust-version 1.84, deps regex, serde_json, yaml-rust2. No LSP crate among the three. CLI in repo is not published. ~14k lines in parser+checks sampled. Inferred: build on these, do not write a parser.

### Theme Tools moved into Shopify's monorepo; public repo is a read-only mirror
- source: https://github.com/Shopify/theme-tools/issues/1468
- date: 2026-12-09
- who: official
- kind: statement
- evidence: "the Rust crates keep their names, and they keep publishing from this repository"; "no longer accepts pull requests"
- note: upstream fixes only by issue. Inferred: forking is the only way to change parser internals.

### Third-party Rust port already exists: rhgrieve/lq
- source: https://github.com/rhgrieve/lq
- date: created 2026-11-05, v0.3.0 2026-11-24
- who: developer
- kind: tool
- evidence: "`lq check` takes 0.054s against 3.4s for `shopify theme check`" (self-reported, Horizon theme)
- weight: 1 star; MIT
- note: own parser (lq-syntax), rayon, mimalloc, Biome git dependency pinned by tag for embedded CSS/JS/TS; npm tarball on GitHub releases. 80ms via npm shim vs 33ms direct vs 275ms npx (Dawn, self-reported).

### Other Rust Liquid crates
- source: https://crates.io/api/v1/crates?q=liquid+shopify
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: cobalt-org `liquid` 0.26.11 (2025-02-04), a renderer; `lsf-liquid` 0.5.0 (2026-12-22); `liquid-grammar-pest` 0.0.1 (2024-06)
- note: renderers/engines, not lossless lint parsers (inferred).

## 1. Syntax trees and parser libraries

| crate | version | released | licence | maintainer | 90-day downloads |
|---|---|---|---|---|---|
| rowan | 0.17.0 | 2026-08-02 | MIT/Apache-2.0 | rust-analyzer org | 9.9M |
| cstree | 0.15.0 (MSRV 1.95) | 2026-12-18 | MIT/Apache-2.0 | domenicquirl | 22k |
| tree-sitter | 0.27.3 | 2026-12-14 | MIT | tree-sitter org | 33M |
| logos | 0.16.2 | 2026-12-06 | MIT/Apache-2.0 | maciejhirsz | 47M |
| winnow | 1.0.5 | 2026-11-05 | MIT | winnow-rs | 487M |
| chumsky | 0.14.2 | 2026-11-17 | MIT | zesterer (Codeberg) | 7.6M |
| oxc / oxc_parser | 0.164.0 (MSRV 1.98) | 2026-12-21 | MIT | oxc-project | 9.9M |
| biome_* (css/js/html/json parser, rowan) | 0.7.3 | 2026-11-18 | MIT/Apache-2.0 | biomejs | css 6k, html 332 |

- source: https://crates.io/api/v1/crates/<name>
- biome_* and oxc crates are published and usable (lq instead pins Biome by git tag).

## Liquid grammars and formatter efforts

### Shopify/tree-sitter-liquid is archived; hankthetank27 is the live one, small
- source: GitHub API repos/Shopify/tree-sitter-liquid, repos/hankthetank27/tree-sitter-liquid
- date: last push 2024-03-27 (archived); 2026-04-02
- who: official / developer
- kind: source-code
- evidence: Shopify archived=true, 9 stars; hankthetank27 16 stars, MIT
- note: no `tree-sitter-liquid` crate on crates.io.

### Biome: no Liquid plan found
- source: https://github.com/biomejs/biome/discussions/4096 ; issue #4726 (HTML umbrella) ; https://biomejs.dev/blog/roadmap-2026/
- date: 2024-09-26 ; 2024-12-12 ; 2026-01-21
- who: developer / maintainer
- kind: request
- evidence: discussion "Add support to Liquid the Shopify language"; roadmap mentions neither Liquid nor template languages
- weight: 16 upvotes, 1 comment (not from a maintainer); #4726 73 reactions, has a user comment asking to ignore template tags
- note: HTML work targets Vue, Svelte, Astro.

### oxc / dprint / markup_fmt: no Liquid template support effort found
- source: GitHub issue search "liquid" in oxc-project/oxc, dprint/dprint, g-plane/markup_fmt
- date: accessed 2026-12-23
- who: maintainer
- kind: statement
- evidence: oxc hits are Liquid tags inside Markdown and Prettier bumps; dprint 0; markup_fmt 0
- note: searched titles/bodies only.

## What Ruff, rust-analyzer, Biome, oxc use

### Ruff: hand-written recursive descent, replacing a generated parser
- source: https://astral.sh/blog/ruff-v0.4.0
- date: 2024-04
- who: maintainer
- kind: statement
- evidence: "The generated parser, ironically, had become harder to maintain."; ">2x faster"
- note: also chosen as the base for error recovery.

### rust-analyzer: rowan, lossless and resilient trees
- source: https://github.com/rust-lang/rust-analyzer/blob/master/docs/book/src/contributing/syntax.md
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: "Parsing is lossless (even if the input is invalid..."

### Biome: own rowan fork, hand-written parsers from an ungrammar file, "Bogus" nodes for errors
- source: https://github.com/biomejs/biome/blob/main/crates/biome_parser/CONTRIBUTING.md
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: "Nodes for enclosing syntax errors must have the **Bogus** word"

### oxc_parser: hand-written, arena AST, partial recovery only
- source: https://github.com/oxc-project/oxc/blob/main/crates/oxc_parser/src/lib.rs
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: "When the parser cannot recover, it will abort and terminate parsing early."
- note: one fatal JS error leaves an empty program.

## 2. Embedded languages with holes

### Shopify's parser gives up on CSS in a <style> that contains Liquid
- source: liquid-parser 0.2.0 crate, src/html.rs:76
- date: 2026-12-01
- who: official
- kind: source-code
- evidence: `"style" if crate::has_liquid_open(body) => "text",`
- note: Prettier plugin then leaves it unformatted (printer/embed.ts maps text to null). `<script>` is always "javascript" or json etc.

### Shopify language server: CSS service only on {% stylesheet %} bodies, no substitution
- source: https://github.com/Shopify/theme-tools/blob/main/packages/theme-language-server-common/src/css/CSSLanguageService.ts
- date: accessed 2026-12-23
- who: official
- kind: source-code
- evidence: vscode-css-languageservice, document padded so line numbers match the .liquid file

### Prettier: substitute numbered placeholders, format, put expressions back
- source: https://github.com/prettier/prettier/blob/main/src/language-js/embed/css.js
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: `text += "@prettier-placeholder-" + (index - 1) + "-id";`

### djLint: same-length blanks keep offsets valid
- source: https://github.com/djlint/djLint/blob/master/src/djlint/formatter/compress.py
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: "replaced by a blank of the same length, so a token's offsets still"
- note: GPL-3.0; idea only, do not copy code. CSS/JS go to Python beautifiers.

### Volar: virtual documents plus explicit offset mappings
- source: https://github.com/volarjs/volar.js/blob/master/packages/source-map/lib/sourceMap.ts
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: Mapping { sourceOffsets, generatedOffsets, lengths, generatedLengths? }
- note: only needed if generated text differs in length.

### tree-sitter injections: parse the host, re-parse ranges; `injection.combined` joins fragments
- source: https://github.com/tree-sitter/tree-sitter/blob/master/docs/src/3-syntax-highlighting.md
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: parent tree and injected trees; child text excluded unless include-children
- note: gives ranges, not a way to keep CSS grammatical around a hole (inferred).

### stylelint: no Liquid custom syntax found
- source: https://stylelint.io/developer-guide/syntaxes/ ; npm search "postcss liquid syntax"
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: only postcss-html, postcss-scss etc. in npm results

### Biome CSS parser accepts opaque ranges ("metavariables"), built for GritQL
- source: crates/biome_css_parser/src/lib.rs at fe18712 (parse_css_with_metavariables)
- date: 2026-12-23
- who: maintainer
- kind: source-code
- evidence: "metavariables: &[TextRange]"
- note: possible hole mechanism, untested for Liquid; its token rules are Grit's (inferred).

### lightningcss error recovery drops the bad rule and warns
- source: https://github.com/parcel-bundler/lightningcss/blob/master/src/stylesheet.rs
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: `if options.error_recovery { options.warn(e); continue;`
- note: alpha.72, MPL-2.0; a minifier's tree, not lossless (inferred).

### Herb: its own error-tolerant HTML+ERB parser in C
- source: https://github.com/marcoroth/herb
- date: accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "a fast, portable, HTML-aware ERB parser written in C"
- weight: 1340 stars, MIT
- note: the closest precedent: one tree for template and HTML, not a spec HTML parser.

### html5ever is a WHATWG browser parser
- source: https://github.com/servo/html5ever
- date: 0.40.1, 2026-09-14
- who: maintainer
- kind: statement
- evidence: "parse and serialize HTML according to the WHATWG ... specs"
- note: repairs the tree as a browser would and is not lossless with spans, so wrong for a linter (inferred). Use liquid-parser's HTML tree.

## Measured: official Rust vs official TypeScript Theme Check, same theme

### Same 27 offences (same per-check tally); Rust 0.35 s / 74 MB, Node 4.0-4.6 s / 420-440 MB
- source: probe, since deleted, in research/scratch/rust/ (probe/, node/run.mjs, rss.sh); Dawn ff017e5 (90 .liquid files, repo's .theme-check.yml)
- date: 2026-12-23
- who: developer
- kind: source-code
- evidence: warm wall 0.340/0.341 s (crate 0.2.0), 0.388 s (git f2632be) vs 4.417-4.926 s (@shopify/theme-check-node 4.2.0, Node 26.13.1)
- note: one machine, one theme, 3 runs; first Rust run 3.2 s (docs download). Clean release build with deps 27 s wall (129 CPU s), rebuild after one-line change 10 s with thin LTO; 6 MB binary.
- note: trap seen: TS `themeCheckRun` with `..` in the root path reported 1011 offences instead of 27.

## 3. Diagnostics, testing, output

| crate | version | released | licence | maintainer |
|---|---|---|---|---|
| annotate-snippets | 0.12.18 | 2026-11-11 | MIT/Apache-2.0 | rust-lang |
| ariadne | 0.6.0 | 2025-10-28 | MIT | zesterer; development on Codeberg, GitHub repo archived |
| miette | 7.6.0 | 2025-04-27 | Apache-2.0 | zkat |
| insta | 1.49.0 | 2026-10-03 | Apache-2.0 | mitsuhiko (Biome and Ruff use it) |
| similar / similar-asserts | 3.3.0 / 2.0.0 | 2026-12-12 / 2026-04-01 | Apache-2.0 | mitsuhiko |
| serde-sarif | 0.8.0 | 2025-05-09 | MIT | psastras/sarif-rs (repo pushed 2026-12) |
| sarif_rust | 0.3.0 | 2025-09-17 | MIT/Apache-2.0 | khalid, 720 dl/90d |

- source: https://crates.io/api/v1/crates/<name>, GitHub and Codeberg APIs
- date: accessed 2026-12-23
- note: theme-check offences carry 0-based line positions in UTF-16 units (README); byte offsets are on the AST. Convert carefully for terminal underlines (inferred).

## 4. LSP

| crate | version | released | licence | maintainer / user |
|---|---|---|---|---|
| lsp-server | 0.10.0 | 2026-07-16 | MIT/Apache-2.0 | rust-analyzer repo; used by Ruff/ty (Cargo.toml) |
| gen-lsp-types | 0.11.0 | 2026-07-28 | MIT | ribru17; used by Ruff/ty |
| tower-lsp-server | 0.23.0 (0.24.0-rc.1 in repo, 2026-09-11) | 2025-12-07 | MIT/Apache-2.0 | community fork; used by Biome |
| async-lsp | 0.2.4 | 2026-04-24 | MIT/Apache-2.0 | oxalica, small |
| tower-lsp | 0.20.0 | 2023-08-11 | MIT/Apache-2.0 | stale (last push 2024-08) |
| lsp-types | 0.97.0 | 2024-06-04 | MIT | stale |

- source: crates.io API; https://github.com/biomejs/biome/blob/main/Cargo.toml ; https://github.com/astral-sh/ruff/blob/main/Cargo.toml
- date: accessed 2026-12-23
- note: lsp-server is synchronous, threads and channels, no tokio (inferred from use; fits a small tool).

## 5. Incremental computation

### salsa 0.29.0 (2026-12-16, Apache-2.0/MIT, MSRV 1.95), active
- source: https://github.com/salsa-rs/salsa ; Cargo.toml files of ruff and biome
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: ruff_linter has no salsa dependency, ty_project does; biome_module_graph and biome_service use it, biome_analyze does not
- note: used for cross-file semantic graphs, not per-file lint. With a measured 0.34 s full check of 90 files, a ~500-file theme needs no salsa; cache parse trees by file in the LSP first (inferred; 500 files not measured). No written Astral "lessons" post found.

## 6. Distribution

### npm: one small wrapper package plus per-platform binary packages in optionalDependencies
- source: https://registry.npmjs.org/@biomejs/biome/latest ; https://registry.npmjs.org/oxlint/latest
- date: accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: biome lists 10 @biomejs/cli-* optionalDependencies, no install script; oxlint 19 bindings
- note: lq reports 33 ms direct vs 80 ms via the npm Node shim vs 275 ms npx (Dawn, self-reported).

### dist (cargo-dist) is alive: 0.34.0 on 2026-11-01
- source: https://github.com/axodotdev/cargo-dist/releases ; commits
- date: 2026-12-06 last commit
- who: maintainer
- kind: statement
- evidence: releases Feb-Nov 2026; recent commits by outside contributors and Misty De Meo
- note: MIT/Apache-2.0; npm installer and Azure Artifact Signing support. Staffing of axo not checked.

### napi-rs 3.18.0 (MIT, 2026-12-22) and wasm-bindgen 0.2.130 (2026-10-30)
- source: crates.io API
- date: accessed 2026-12-23
- note: napi only needed to call the library from Node; a CLI/LSP binary does not need it. WASM build of theme-check untested.

### npm trusted publishing: OIDC from GitHub-hosted, GitLab.com or CircleCI runners
- source: https://docs.npmjs.com/trusted-publishers ; npm/cli docs npm-trust.md
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "Package must exist"; npm >= 11.5.1, Node >= 22.14
- note: first publish by hand for each platform package; a new config must publish within 2 days; configs can be stage-only (manual approval).

### crates.io trusted publishing: first release must be manual
- source: https://github.com/rust-lang/rfcs/blob/master/text/3691-trusted-publishing-cratesio.md
- date: RFC; docs page not readable by fetch
- who: official
- kind: statement
- evidence: "can only be created after an initial manual publishing of a crate"

### Windows signing: EU individuals cannot use Azure Artifact Signing
- source: https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options
- date: page updated 2026-11-10
- who: official
- kind: statement
- evidence: "Individual developers are currently limited to the USA and Canada."
- note: OV certificate $150-300/yr; EV no longer bypasses SmartScreen (since 2024); SignPath Foundation free for qualifying open source. Antivirus false-positive evidence specific to Rust: not searched in depth, none cited. Inferred: npm-installed binaries carry no Mark-of-the-Web, so SmartScreen rarely appears on that route (untested).

### macOS notarization
- source: https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: new Developer ID software "must be notarized to run" (macOS 10.15+)
- note: needs paid Apple Developer Program. Inferred, untested: npm installs set no quarantine flag, so an ad-hoc signed binary runs; only direct downloads need notarization.

## 7. Speed, memory, language choice

### TypeScript chose Go for a port, not a rewrite
- source: https://github.com/microsoft/typescript-go/discussions/411
- date: 2025-03
- who: maintainer
- kind: statement
- evidence: "Idiomatic Go strongly resembles the existing coding patterns of the TypeScript codebase"
- note: the reason does not apply to a new tool; they note other languages may suit a rewrite. TypeScript is now 7.1.2 on npm (native).

### esbuild: native code beats JIT for short-lived CLIs
- source: https://esbuild.github.io/faq/
- date: accessed 2026-12-23
- who: maintainer
- kind: statement
- evidence: "a worst-case performance situation for a JIT-compiled language."
- note: compares Go with JavaScript, not Rust.

### AI-agent language benchmark: Go slightly ahead of Rust, both ahead of TypeScript
- source: https://github.com/mame/ai-coding-lang-bench/blob/main/results/report.md
- date: 2026-03-04 (Claude Code 2.1.68)
- who: developer
- kind: tool
- evidence: Go 40/40, $0.50; Rust 38/40, $0.54; TypeScript 40/40, $0.62
- note: ~300-line programs, 10 trials, old model. Weak evidence; says nothing about a large codebase.

### Versions of the alternatives
- source: https://go.dev/dl/?mode=json ; https://ziglang.org/download/index.json ; npm registry
- date: accessed 2026-12-23
- evidence: Go 1.27.5; Zig latest tagged 0.17.1 (pre-1.0); TypeScript 7.1.2
- note: no Liquid parser matching Shopify's was looked for in Go or Zig beyond the absence of an official one.

### Case against Rust (inferred, with evidence above)
- Borrow checker and lifetimes are the largest learning cost for a self-taught developer; tree types with `<'a>` show up at once in theme-check's check API.
- Official TS theme-check already exists, has the LSP and VS Code extension; contributing checks there needs no new language (but upstream takes issues only).
- Release builds: 27 s clean for a small probe; adding Biome or oxc takes it to minutes (lq README) and raises MSRV (oxc 1.98).
- Biome and oxc APIs are 0.x and move fast.

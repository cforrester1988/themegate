# Toolchains and template-language tooling

Accessed 2026-12-23 unless dated otherwise. "inferred" marks conclusions.

## Part 1: template languages

### Herb (HTML+ERB): one HTML-aware parser, then tools stacked on it
- source: https://herb-tools.dev/ , https://github.com/marcoroth/herb (docs/docs/overview.md), GitHub API
- date: repo created 2024-05-28, first commits 2024-06; v0.1.0 2025-04-15; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "linter, the formatter, your editor and the renderer all share one foundation"; parser "written in C and reads HTML and ERB in one pass", Ruby inside tags goes to Prism
- weight: 1340 stars; Marco Roth 1891 commits, next human 59; 2026 gem.coop fellowship (grant cap $25k, snippet only for amount)
- note: order of release: v0.1 parser only (release body: "First public release."), v0.3 (2025-06) LSP + VS Code, v0.4 (2025-07) linter/formatter/highlighter, v0.7 (2025-09) rendering engine. In Rails 8.2 as default engine about 20 months after v0.1. Mostly one person. Bindings Ruby/JS/Java/Rust/WASM.

### Herb formatter still "experimental preview" 17+ months after linter-era start
- source: https://github.com/marcoroth/herb/blob/main/javascript/packages/formatter/README.md
- date: accessed 2026-12-23
- who: maintainer
- kind: statement
- evidence: "it may potentially corrupt files in edge cases. Only use on files that can be restored via git"
- note: formatting mixed HTML+template is the slow, risky part (inferred). Evidence against putting a formatter first.

### Herb linter: baselines as counted disable comments, rule set pinned by config version, safe vs unsafe fixes
- source: https://herb-tools.dev/projects/linter
- date: accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "Inline disable comments only affect the line they appear on."
- note: `<%# herb:disable rule 3 %>` file-scoped counts; `.herb.yml` `version` skips rules newer than it; `--fix` vs `--fix-unsafely`; formats detailed/simple/json/junit, GitHub annotations on by default in Actions. 168 rules (146 default).

### TwigStan: types Twig by compiling templates to PHP and reusing PHPStan
- source: https://github.com/TwigStan/TwigStan
- date: repo 2024-08-22; 0.1.0 2024-11-25; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "The goal is no longer to render the template but to analyze it."
- weight: 306 stars; mainly one dev (ruudk 223 commits, ondrejmirtes 94)
- note: context types harvested from PHP render calls; `{% types %}` as fallback; errors mapped back to Twig lines. Templates with no known context are not analysed by default. Still 0.x after two years; maintainer asks for sponsorship ("significant time and effort").

### Twig added a `{% types %}` declaration tag that does nothing by itself
- source: https://twig.symfony.com/doc/3.x/tags/types.html
- date: since Twig 3.13; accessed 2026-12-23
- who: official
- kind: statement
- evidence: "By default, this tag does not affect the template compilation or runtime behavior."
- note: a language-blessed annotation syntax that tools may read; still marked experimental. Liquid's equivalent is LiquidDoc (covered elsewhere).

### twig-cs-fixer: style lint+fix only, one maintainer, years of life
- source: https://github.com/VincentLanglet/Twig-CS-Fixer
- date: repo 2021-07; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "A tool to automatically fix Twig Coding Standards issues"
- weight: 359 stars; VincentLanglet 397 commits, next 8
- note: narrow scope is sustainable solo (inferred).

### Symfony anonymous components declare props in the template; missing required prop throws at render
- source: https://symfony.com/bundles/ux-twig-component/current/index.html
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: "Props are required by default, but it is possible to set a default value with `=`"
- note: testing API renderTwigComponent() returns output + CSS-selector crawler. Component = unit of test.

### Bladestan/Larastan: same compile-to-host-language trick; baseline inherited from PHPStan
- source: https://tomasvotruba.com/blog/introducing-bladestan-phpstan-analysis-of-blade-templates/ , https://github.com/larastan/larastan
- date: accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: (baseline) "create a configuration file with all of the current errors"
- weight: Bladestan 373 stars, Larastan 6.6k
- note: Bladestan reads view() calls, compiles Blade to PHP, maps errors to template and controller line. Continuation of an abandoned, crash-prone earlier package. Liquid has no typed host language to compile into, so this shortcut is unavailable (inferred).

### Laravel Blade testing and formatting
- source: https://laravel-news.com/blade-formatting-in-laravel-pint (snippet only)
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: snippet only: Pint 1.30.0 formats Blade via Prettier plugin, opt-in, needs Node
- note: the official formatter took years and delegates to Prettier.

### djLint: regex-style multi-dialect HTML-template linter/formatter, lists Liquid as a profile
- source: https://github.com/djlint/djLint README; issues API
- date: repo 2021-07; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "Generic HTML tools can't parse `{% %}` and `{{ }}`"; "AI coding agents get its findings"
- weight: 971 stars; open formatter bugs e.g. #868, #665, #839; #2302 linter false positive on multi-line script/style
- note: breadth over 10+ dialects without one real tree produces recurring formatter/linter false positives (inferred from issue titles). GPL-3.0.

### curlylint: experimental Jinja/Django/Twig/Liquid linter, stalled
- source: https://github.com/thibaudcolas/curlylint
- date: last push 2024-01-28
- who: maintainer
- kind: tool
- evidence: "Experimental HTML templates linting"
- weight: 257 stars
- note: forked from jinjalint; generic "all curly languages" linter did not survive (inferred).

### django-language-server (djls): Rust + salsa + hand-written parser, types no context variables
- source: ARCHITECTURE.md in github.com/joshuadavidthomas/django-language-server; https://djls.joshthomas.dev/en/latest/template-validation/
- date: repo 2024-12-05; v5.2.0 2025-09-09; accessed 2026-12-23
- who: maintainer
- kind: source-code
- evidence: "a hand-written recursive descent parser"; "Salsa drives incremental computation"; cannot check "whether a variable exists in the template context"
- weight: 208 stars
- note: borrows Ruff/ty layering and reuses ruff_python_parser; `djls check` CLI shares the engine with the LSP; suppresses "not found" diagnostics when project inventory is incomplete. Closest architectural analogue in Rust to a theme tool (inferred).

### django-template-lsp types context with comments
- source: https://pypi.org/project/django-template-lsp (snippet only)
- date: accessed 2026-12-23
- who: developer
- kind: tool
- evidence: snippet only: `{# type blog: blogs.models.Blog #}`
- note: annotation-in-comment as the opt-in typing route.

### jinja-lsp (Rust): infers backend variables for completion and lint
- source: https://github.com/uros-5/jinja-lsp
- date: repo 2023-11; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "autocompletion for ... variables, templates and filters defined on backend side" (paraphrase)
- weight: 177 stars

### TypeJinja (dbt Labs): static typing over MiniJinja found 30 real errors
- source: https://users.ece.utexas.edu/~gligoric/papers/DingETAL26TypeJinja.pdf
- date: ICSE-SEIP 2026 (April)
- who: official
- kind: tool
- evidence: "found 30 previously unknown type errors"; "developers do not need to modify their models or the dbt workflow"
- note: types for inputs come from the host's known schema plus annotations on macros; LSP inlay hints; `dbt jinja-check`. Company team, not one person. Shows gradual typing pays off on a Jinja-family language.

### templ (Go): typed by construction, LSP rides on gopls, embedded CSS/JS delegated
- source: https://templ.guide/developer-tools/ide-support , https://templ.guide/core-concepts/testing
- date: first release 2021-05; accessed 2026-12-23
- who: official
- kind: tool
- evidence: "Formatting `script` and `style` elements in templ files is handed off to prettier."
- weight: 10.6k stars; a-h 746 commits, joerdav 69
- note: tests are goquery CSS-selector expectations, or snapshot with formatted-HTML diff (needs prettier). Typing comes free because templates compile to Go.

### gopls on Go text/template: syntax-only
- source: https://go.dev/gopls/features/templates
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "it does not understand scoping"; "Missing functions do not produce errors."
- note: an untyped host contract leaves even the official server weak.

### Phoenix HEEx: declared attr/slot, literal-only compile-time checks, no runtime cost
- source: https://phoenix-live-view.hexdocs.pm/Phoenix.Component.html
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "LiveView does not perform any validation at runtime."
- note: warns on missing required, unknown attr, wrong literal type, value outside `:values`. Non-literal expressions are not checked. Cheap checks at the call site catch the common mistakes; this is the model for checking `{% render %}` arguments against declared params (inferred).

### TypeJinja method detail
- source: same PDF
- date: 2026-04
- who: official
- kind: statement
- evidence: "17/30" null dereference, "12/30" argument mismatch, 1/30 undefined variable; annotations "lightweight for an experienced dbt developer"
- note: most real template bugs were nil access and wrong argument to a macro (their domain). Analysis runs on MiniJinja's compiled IR. Authors: untyped macros may give false positives, unknown types give false negatives.

### Angular: strict template checking started opt-in, became the default much later
- source: https://angular.dev/tools/cli/template-typecheck
- date: page for v22; accessed 2026-12-23
- who: official
- kind: statement
- evidence: "Strict mode is the default"; `$any()` disables checking per expression
- note: levels plus a local escape hatch let a large installed base migrate (inferred; the page does not give the history).

### Volar (Vue, also Astro etc.): virtual code + source maps to reuse existing language services
- source: https://volarjs.dev/core-concepts/embedded-languages/ ; search result summary for details (snippet only)
- date: accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "drastically simplify the mappings needed"; snippet only: VirtualCode with `embeddedCodes`, per-mapping feature flags
- weight: vuejs/language-tools 6778 stars, johnsoncodehk 5121 commits
- note: the standard answer for embedded CSS/JS: extract to a virtual document, keep a position map, run the existing CSS/JS tool, map diagnostics back. Template holes must be replaced by same-length or mapped placeholders (inferred).

### svelte-check: editor diagnostics also available headless, with machine formats
- source: https://github.com/sveltejs/language-tools/blob/master/packages/svelte-check/README.md
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: `machine-verbose` prints "one newline-delimited JSON record per diagnostic"
- note: CLI added so CI and terminal see what the editor sees; `--watch`, `--incremental` cache, `--fail-on-warnings`.

### Glint: Ember's Handlebars type checking via TypeScript
- source: https://typed-ember.gitbook.io/glint/ ; GitHub API
- date: repo 2020-04; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "a wrapper around TypeScript's `tsc` command" (paraphrase of ember-tsc)
- weight: 119 stars after 6 years
- note: internals not read (not found on the page opened).

### Astro compiler: rewritten from Go to Rust; old repo archived
- source: https://github.com/withastro/compiler
- date: accessed 2026-12-23
- who: maintainer
- kind: statement
- evidence: "has been replaced by a new compiler written in Rust"

### Razor: typed by one declaration line; untyped means `dynamic`
- source: https://learn.microsoft.com/en-us/aspnet/core/mvc/views/razor
- date: updated 2026-12-02
- who: official
- kind: statement
- evidence: "If the `@model` directive isn't specified, the `Model` property is of type `dynamic`."
- note: one-line opt-in contract per template; absent means unchecked, not guessed.

## Part 2: toolchains

### Ruff's first release was a small, rough proof of concept that proved one thing (speed)
- source: https://notes.crmarsh.com/python-tooling-could-be-much-much-faster
- date: 2022-08-30 (GitHub v0.0.18 2022-08-29, several releases per day after)
- who: maintainer
- kind: statement
- evidence: "I've only implemented a small subset of Flake8's supported checks."; "It's not even production-ready"
- note: one person; reused an existing Rust parser (RustPython); shipped with cache, watch, pyproject config; no autofix, no plugins, no incremental. Plugins: meta issue ruff#283 open since 2022-09-29, 409 reactions, still open.

### Ruff: safe/unsafe fixes, add-noqa adoption path, preview channel for new rules
- source: https://docs.astral.sh/ruff/linter/ , https://docs.astral.sh/ruff/versioning/
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "Ruff only applies safe fixes by default."; "New rules should always be added in preview mode."
- note: `--add-noqa` for legacy code, RUF100 flags stale suppressions, exit codes 0/1/2.

### Ruff ecosystem check: every PR diffed against real projects; snapshot tests with insta
- source: https://github.com/astral-sh/ruff/blob/main/CONTRIBUTING.md
- date: accessed 2026-12-23
- who: official
- kind: source-code
- evidence: "run your changes against a number of real-world projects from GitHub and report on any linter or formatter differences"

### ty: gradual via explicit Unknown; built incremental from the start; team effort
- source: https://astral.sh/blog/ty , https://docs.astral.sh/ty/features/type-system/
- date: 2025-12-16 (beta)
- who: official
- kind: statement
- evidence: "built around 'incrementality'"; `Unknown` is the implicit counterpart of `Any`
- note: ten-person core team; first tags 2025-05. Not a solo-project model.

### uv: first release scoped as drop-in for an existing interface
- source: https://astral.sh/blog/uv
- date: 2024-02-15
- who: official
- kind: statement
- evidence: "designed as a drop-in replacement for `pip` and `pip-tools` workflows"
- note: adoption without config change; bigger ambitions deferred.

### rust-analyzer: parser never fails, data-driven snapshot tests, one incrementality invariant
- source: https://rust-analyzer.github.io/book/contributing/architecture.html
- date: accessed 2026-12-23
- who: maintainer
- kind: statement
- evidence: "parsing never fails, the parser produces `(T, Vec<Error>)`"; "tests are data driven and do not test the API."

### matklad: query-based incrementality is a fallback, not a default
- source: https://matklad.github.io/2026/02/25/against-query-based-compilers.html
- date: 2026-02-25
- who: maintainer (rust-analyzer's original author)
- kind: statement
- evidence: "third, fall-back option"; dependency structure of the language limits effectiveness
- note: AGAINST adding salsa early. Theme files are small and mostly independent (only render/section/schema edges), so per-file reparse plus a diffed project index suffices (inferred).

### gopls had to redesign for memory after keeping everything in RAM
- source: https://go.dev/blog/gopls-scalability , https://go.dev/gopls/design/design
- date: 2023-09-08
- who: official
- kind: statement
- evidence: "memory footprint that was proportional to and much larger than the source code"
- note: design page also admits extensibility goal unmet. Theme projects are tiny next to Go monorepos; not a first-version concern (inferred).

### Biome: CST with trivia and error recovery shared by all tools
- source: https://biomejs.dev/internals/architecture/ , https://biomejs.dev/blog/annoucing-biome/
- date: announce 2023-08-29; accessed 2026-12-23
- who: official
- kind: statement
- evidence: "Resilient: the parser can resume parsing after it encounters syntax errors"; (Rome) "The team always struggled with versioning."
- note: predecessor Rome promised a full toolchain at a VC-funded company, which closed; the community fork survived (the post's account).

### oxlint 1.0 shipped without plugins, type-aware rules or per-glob config
- source: https://oxc.rs/blog/2025-06-10-oxlint-stable
- date: 2025-06-10
- who: official
- kind: statement
- evidence: "JavaScript plugin support is coming soon."
- note: repo created 2023-02, so 2+ years to 1.0. Ships a migrate tool and tells users to run alongside ESLint: coexist rather than replace.

### TypeScript native: a port, for speed and memory; template checkers depend on its API
- source: https://devblogs.microsoft.com/typescript/typescript-native-port/
- date: 2025-03
- who: official
- kind: statement
- evidence: "native port of the TypeScript compiler and tools"; 10x builds, about half memory
- note: tools layered on the JS compiler API (Volar, svelte-check) must adapt; riding a host checker is a dependency risk (inferred).

### Deno: one binary, zero config, lint directives with reason and unused-ignore rule
- source: https://docs.deno.com/runtime/reference/cli/lint/
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: `ban-unused-ignore` flags directives that no longer suppress anything

### Diagnostics surface: codes with explain, several reporters, scripted suppression, changed-only runs
- source: https://biomejs.dev/reference/cli/ , https://docs.astral.sh/ruff/settings/#output-format
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: `biome explain noDebugger`; reporters include `github`, `junit`, `sarif`; "`json` ... experimental and may change in patch releases"
- note: `--suppress --reason`, `--changed --since`. Even Biome has not frozen its JSON; version the schema from the start (inferred).

### SARIF 2.1.0 is the only version GitHub code scanning takes
- source: https://docs.github.com/en/code-security/code-scanning/integrating-with-code-scanning/sarif-support-for-code-scanning
- date: accessed 2026-12-23
- who: vendor
- kind: statement
- evidence: supports only SARIF "2.1.0"; 5,000 results displayed per run
- note: GitHub annotation commands are a cheaper first CI output than SARIF (inferred).

### Sorbet: per-file strictness levels, default level still useful with zero annotations
- source: https://sorbet.org/docs/static
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "Fixing these errors is the baseline for adopting Sorbet in a new codebase"
- note: ignore/false/true/strict/strong; annotation raises what is checked, never runtime behaviour.

### liquid-spec (Shopify): language-neutral conformance suite with JSON-RPC adapter and agent guide
- source: https://github.com/Shopify/liquid-spec
- date: repo 2022-05; pushed 2026-12-21
- who: official
- kind: tool
- evidence: "thousands of executable examples drawn from Shopify's reference implementation"
- weight: MIT, 21 stars
- note: includes parser-error matrices, Dawn theme fixtures, production recordings; `missing_features = [:shopify_tags, :shopify_filters]` opt-out. A Rust parser can be tested against it without writing a suite. Which Shopify objects it covers not verified.

### golden-liquid: JSON conformance cases for standard Liquid only
- source: https://github.com/jg-rp/golden-liquid
- date: pushed 2026-11-01
- who: developer
- kind: tool
- evidence: "Not to be confused with the extended variation of Liquid used for Shopify stores."

## Part 3: snapshot and component testing

### insta: pending .snap.new, interactive review, never writes in CI, redactions, inline
- source: https://insta.rs/docs/quickstart/
- date: accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "Insta behaves differently in CI environments. For instance it will not write new snapshot files."
- weight: 3006 stars; Ruff uses it
- note: copy the accept/reject loop; also the Rust library to use for the tool's own tests.

### Jest: determinism is the user's job; review habit is the weak point
- source: https://jestjs.io/docs/snapshot-testing
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "fight against the habit of regenerating snapshots when test suites fail"
- note: mask ids/dates (property matchers), mock time, keep snapshots short.

### Vitest: file snapshots with real extension, CI fails on missing and obsolete
- source: https://vitest.dev/guide/snapshot
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: `toMatchFileSnapshot()`
- note: store `.html` files so editors and diff tools highlight them.

### Empirical study: snapshots add fault detection but review load and false positives are the cost
- source: https://arxiv.org/abs/2610.29549
- date: 2026-10-21 (preprint v1)
- who: developer
- kind: statement
- evidence: "1.3 times more mutants"; 340 repos, 60 practitioners (paraphrased from abstract)
- note: complements assertions, does not replace them.

### templ, Symfony, ViewComponent, Laravel: render one component with given data, query with CSS selectors or diff
- source: https://templ.guide/core-concepts/testing , https://viewcomponent.org/guide/previews.html
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: templ: "It simply checks that the output hasn't changed"
- note: the previews pattern (named cases with fixture arguments, viewable in browser, reused by tests) maps onto snippet/section fixtures (inferred).

### Chromatic: visual diffs need baseline accept flow; flakiness from animation, load timing, DPR
- source: https://www.chromatic.com/docs/snapshots/
- date: accessed 2026-12-23
- who: vendor
- kind: statement
- evidence: "If not paused during testing, the snapshot will be captured mid-animation and trigger false positives."
- note: pixel diffing is a different, costlier product than HTML diffing.

### Against render snapshots for Liquid: no faithful offline renderer for Shopify themes
- source: https://liquidjs.com/tutorials/differences.html
- date: accessed 2026-12-23
- who: maintainer
- kind: complaint
- evidence: platform features "should be maintained as plugins"
- note: LiquidJS differs in truthiness, numbers, date and more, and lacks Shopify tags/filters. A local snapshot tool would test its own emulator (inferred). Faithful alternative is snapshotting HTML from a real dev store, which needs a store and volatile-value masking.

### djls first release and later
- source: https://github.com/joshuadavidthomas/django-language-server/blob/main/CHANGELOG.md
- date: 5.1.0 alphas 2024-12/2025-01; v6.1.1 current
- who: maintainer
- kind: source-code
- evidence: "Basic diagnostics for template syntax"; "Initial completion provider"
- note: solo (822 commits). First release: document sync, syntax diagnostics, tag completion. Django versioning scheme.

## Coverage limits
Not read: Volar internals and source maps beyond a search summary; Glint internals; Razor tooling architecture; three-architectures post (404 at the URL tried); Herb slides/talks; Vue language-tools docs; Laravel testing docs (page truncated; unsourced); Svelte compiler internals; Twig component lint. WebFetch answers come through a summarising model, so quotes are its quotes of the page.

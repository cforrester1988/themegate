# Architecture

The rules that let a small tool grow without being rewritten. A plan may add to them; breaking one is a decision for [decisions.md](../decisions.md).

## Parts

```
gate (commands and options)
 ├─ modules: check, rename, definitions, render, test   each one a folder; they never use each other
 │
 └─ core
     ├─ project   finds the theme, or the app and its theme extensions, and lists the files
     ├─ shopify   the adapter: the only code that names Shopify's crates
     ├─ model     what each name is: settings, blocks, snippet parameters, types
     ├─ objects   Shopify's list of objects and filters, with our corrections
     ├─ engine    Shopify's Ruby Liquid, its filters and the sample store
     ├─ page      the parts of a theme's pages, with their settings, blocks and data, for the engine
     ├─ report    findings, unchecked counts, output formats, exit codes
     ├─ watch     runs again after every save: looking, waiting, what's new and fixed, printing
     └─ baseline  the accepted findings: the file, and leaving them out of a report
```

## Rules

- **AR1 Modules depend on the core only.** A module never uses another module, and the core never uses a module. If two modules need the same thing, it moves into the core.
- **AR2 One adapter.** `theme_check`, `liquid_parser` and `liquid_ast` are named only in the adapter's folder. Other code gets the syntax tree's types from the adapter. An update to Shopify's crates then has one place to fix for names and paths.
- **AR3 One report.** Every module reports through the same findings type, so text, JSON and exit codes behave the same everywhere. The contract is [findings.md](findings.md).
- **AR4 Unknown is a value.** Anything the model can't determine is an explicit "unknown" with a reason. It's never an empty list, a missing entry or a default.
- **AR5 No hidden state.** Nothing is cached or written outside the project, except Shopify's shared copy of its object list. If a cache is ever needed, it needs a measurement that shows why.
- **AR6 No async code and no background process.** A process that answers another program's questions and ends with it, as for tests, isn't one. Neither is `--watch`, which stays open in front of the user and ends with the program that started it. The work is reading files, building one model and printing. Threads are fine inside a module when a measurement shows they help.
- **AR7 Panics are bugs.** Bad input gives a finding or a clear error, never a crash. A crash inside Shopify's library ends the run with exit code 2 and a plain message.
- **AR8 Ruby only prints.** The engine gets texts and finished values from Rust and gives back text and errors. It doesn't read files, fill in settings or choose what to render. Ruby files sit in the engine's folder, one family of filters or tags each, and the code rules hold for them too.

- **AR9 gate starts no program but itself.** `gate check --watch` starts each check as `gate check-for-watch`, a command that the help doesn't list, so that it can stop one that a newer save has overtaken. The program prints the whole report, with what the public JSON leaves out. Only one file may do this, and it has no other name to start. Shopify's library runs `curl` by itself.

AR1, AR2 and AR9 are checked by a test, `tests/source_rules.rs`, that searches the source for forbidden paths (`crate::check`, `theme_check::` and so on, not the bare words), so they hold without anyone remembering them. It reads text, so an import that renames a crate can get past it; the review has to catch that.

## Code

The person who maintains this is new to Rust and works alone. Code that a newcomer can follow wins over code that is shorter, cleverer or a little faster.

- **CR1 One job per file.** Each file opens with a line or two on what it's for. If that takes an "and", split the file.
- **CR2 Short functions with plain names,** in the words theme developers use: setting, section, snippet. No function over 100 lines, which is the linter's own limit; most should fit on a screen.
- **CR3 Comments say why,** or point to the Shopify behaviour that forces something odd. They don't repeat the code.
- **CR4 One error type** for the program, with messages a user can act on. No `unwrap`, `expect` or `panic!` outside tests, and no `unsafe` but the one call that loads the compiled engine (D36).
- **CR5 The plain way first.** No macros of our own. No trait or generic type until it has two real users. Copy a value instead of adding a lifetime, unless a speed limit in the overview is missed and a measurement shows why.
- **CR6 A check is one file:** what it reports, its message and its tests, plus one line in the list of checks. It's a plain function that takes the model and returns findings and unchecked places. Two checks that differ only in what they look at may share their code in a file beside them. Settings, severity, `ignore`, silencing comments and counting exist once, outside it.
- **CR7 Reading is part of the review.** For each new or much-changed file, the reviewer writes in two sentences what it does, from the code alone, and names anything that had to be read twice. Those places are findings, to be fixed before the merge.

CR2, CR4 and the ban on macros of our own are lint settings or a search, so the check command enforces them. An exception carries a comment with its reason. The rest is judged under CR7.

## Adding a module

A module needs a plan that says who asked for it or what real work needed it, which command it adds, and what it leaves to existing tools. It gets a folder, one command, and tests on small themes written for this project. It may not add a config file of its own.

## Shopify's crates

- Pinned to exact versions, `=0.2.0` at the start. 0.3.0 was in Shopify's repository on 2026-12-23 but not on crates.io.
- An update is its own branch. It runs the reference themes before and after and lists every finding that changed.
- What the crate does that callers must know, as read in 0.2.0:
  - `check` reads `.theme-check.yml` in the theme's root and runs Shopify's rules. It takes no object list or file system from the caller.
  - `Checker` runs checks we pass in. It ignores `.theme-check.yml`, but does honour the disable comments.
  - A rule that fails inside Shopify's library is dropped without a trace, and so is a file that can't be read. A panic is passed on to the caller.
  - It fetches its object list by running `curl` with no time limit, once per run. The saved copy is shared with Shopify's own CLI and never expires.
  - With neither a saved copy nor a connection it looks for a `data` folder beside the program, then goes on with an empty list and reports success. Only the messages it hands to the caller's log function tell what it loaded.
  - A saved copy with a broken or missing file is used as it is and never repaired, because only its version number is compared. A missing schema isn't logged either.
  - The rules for the size of remote files run `curl` too, and find nothing when it fails.
  - Custom checks can report a finding, but not offer a fix, read another file's schema or check JSON files.
  - The notes behind this, with file and line, are in [research/corpus/crate-internals.md](../../../research/corpus/crate-internals.md).
- **Our checks don't go through `Checker`.** It would silence findings for us, but it wants fixed function tables full of lifetimes, and has no way to hand in our model or get unchecked counts back. The adapter parses each file once and gives our own code the tree. In return we read the silencing comments and the `ignore` list ourselves, with tests that compare the result with Shopify's.

## Dependencies

Start with Shopify's crates, `serde_json`, `clap`, `annotate-snippets`, a YAML reader, and `insta` for tests. `strsim` (MIT) measures how alike two names are for the hints. `wasmtime` (Apache-2.0 with LLVM exception) runs the Ruby engine, without its compiler and its async parts; its version is fixed together with the one in `scripts/liquid_engine.py`. `toml` (MIT or Apache-2.0) reads an app's `shopify.app.toml` and `shopify.extension.toml`. Each later one is named in the plan that adds it, with its licence. No code that talks to a network and no async runtime.

## Scripts

Helper scripts are Python 3 with its standard library only, typed, and one file each. Nobody should need a second scripting language to maintain this. The one exception is `themegate/test`, the plain JavaScript file through which Vitest asks `gate` for HTML (D40), with its tests.

## Tests

- **Small themes made for this project** in the repository, one per behaviour, with the expected findings beside them. They run on every change.
- **The reference themes,** downloaded at fixed commits into an ignored folder, with their expected findings recorded. They run in CI and before every merge. They use the fixed object list `f158488` instead of the latest, so a change in the results always comes from our code. That takes `SHOPIFY_TLD_ROOT` pointing at the list, together with a home and cache folder made for the test, because the library can otherwise overwrite the real shared copy.
- **Parity with Shopify's CLI,** by a script that runs both on the same theme and compares every finding. Run before a merge that touches the adapter, and before a release. A run of Shopify's CLI with a home folder made for the test needs `CI=1`, or the CLI replaces its own global install by a newer version.
- **Shopify's own tests for Liquid,** downloaded like the reference themes. What the engine doesn't pass is listed with its reason and its result in `src/core/engine/shopify_specs/known-misses.txt`.
- Tests cover behaviour that can break. No tests for constants, types or what the compiler proves.

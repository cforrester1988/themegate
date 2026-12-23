# Decisions

One line per settled decision. "User" means the user said it themself; "planning" means it was settled from the research or the documentation on 2026-12-23 and can be reopened with new evidence; "orchestrator, unattended" means the agent running the roadmap decided it while the user was away, and the user can reverse it.

## Open

None.

## Settled

| # | Decision | Reason | By |
| --- | --- | --- | --- |
| D1 Name | The project and package are `themegate`. The command is `gate`, and `themegate` is installed as a second name for it. | The user's choice. `themegate` was free on npm, crates.io, PyPI, GitHub and .dev. A Minecraft proxy (Minekube Gate) also installs a `gate` program, so the longer name is there for anyone who has both. | User |
| D2 How to call it before it's installed | Documentation says `npx themegate`, never `npx gate`. | An unrelated npm package called `gate` exists since 2012, and `npx gate` would download that one where themegate isn't installed. | Planning |
| D3 Repository | A private GitHub repository on the personal account `cforrester1988`. Branches merge into `main` once their checks and review pass, and `main` and merged branches are pushed without asking. | Backup, and CI on Linux and macOS from the start. | User |
| D4 What still needs a yes | Making the repository public, publishing any package, reserving a name, and anything on a store. | Hard to undo, or outside this project. | User |
| D5 Trial | A month of real use runs beside stage 2 and is judged before the first public release. | The settings check already found a real mistake on the first private theme, so waiting proves little; releasing without real use would prove less. | User |
| D6 Language | Rust, building on Shopify's `theme-check`, `liquid-parser` and `liquid-ast` crates. | Shopify's own parser is the hardest part and it exists only in Rust and TypeScript. In Rust the same findings took about a tenth of the time and memory. | Planning |
| D7 Licence | The code is under the AGPL, version 3 only. The documentation, which is every Markdown file, is under CC BY-SA 4.0. Ported code keeps Shopify's copyright line and MIT licence text in `THIRD-PARTY-NOTICES`. | Whoever changes it and passes it on, or runs it as a service, has to share the source. CC BY-SA asks the same for the texts. "Version 3 only" can become "or later" at any time, but not the other way round. | User, 2026-12-24. The Creative Commons variant and "only" were chosen by the orchestrator. |
| D8 One crate | One program in one crate, with modules as folders. Split into several crates only when something else needs to use a part of it. | Easier to learn in and quicker to build. | Planning |
| D9 No plugins | No plugin system or custom checks written by users. | Every comparable tool put it off, and the demand found was 19 issues with 6 reactions in all. | Planning |
| D10 Upstream versions | Shopify's crates are pinned to exact versions and updated by hand, on their own branch. | They are 0.x and take no outside patches. An update can change findings, and that has to be seen. | Planning |
| D11 Hidden functions | Functions the crates mark as internal may be used only inside the adapter, each covered by a test. | Some are useful, such as the config reader. The exact pin makes that safe until the next update, and the test shows what broke then. | Planning |
| D12 Settings for our checks | Our checks are configured in the theme's `.theme-check.yml`, under their own names, in the root file only. | Shopify's CLI and the crate both ignore names they don't know, as long as the value is a block. One file to keep instead of two. | Planning |
| D13 Fail level | `gate check` fails on errors by default, and `--fail-level` changes that. | The same default as `shopify theme check`, so swapping one for the other doesn't turn a passing build red. | Planning |
| D14 Baseline matching | A finding matches the baseline on check, file, message and a hash of the first flagged line, with a count. No line numbers. | Line numbers go stale with every edit above them, and without the message one mistake could hide another on the same line. | Planning |
| D15 No network | Runs use Shopify's saved object list when there's no network. With no list at all, the run counts as unfinished. No list is shipped with the program and there's no offline option, until someone needs them. | Without a list Shopify's library still reports success, and probably flags nearly every filter and object. Shipping one adds packaging and refreshing for a first run without a network, which is rare. | Planning |
| D16 First systems | Linux and macOS, on x64 and arm64. Windows only after it has been shown to work. | Shopify's crate says Windows paths aren't supported yet. Windows users can run it in WSL. | Planning |
| D17 npm layout | One package per system plus a small wrapper, and no install scripts. | npm 12 blocks install scripts by default, and `npm ci --ignore-scripts` is common. `dist`'s npm installer needs a script or a download on first run. | Planning |
| D18 crates.io | Not published there at first. | It would freeze a public library surface nobody has asked for. | Planning |
| D19 Unused settings | No check for settings that are declared and never read. | In a real theme 32 of 161 global settings looked unused, nearly all of them heading styles that the theme reads through a name held in a variable (`settings[size_setting]`). The check would mostly be wrong. | Planning |
| D20 Private themes stay private | No private theme, store or path is named in tracked files. They live in `.agents/local.md`, which Git ignores. | The repository is meant to become public with its history. | Planning |
| D21 Themes for testing | Horizon, Dawn and Skeleton are downloaded at fixed commits when needed and never committed. | Their licences allow use only for building themes. | Planning |
| D22 Metafields without a definition | Reported as a warning, off by default, in themes and in apps. | A store can hold metafields that have no definition, so a missing one isn't proof of a mistake. | Planning |
| D23 Apps | The app side covers only the Liquid in theme app extensions and the definitions in `shopify.app.toml`. It stays in the plan although little demand was found. | Apps are part of the project's scope, set by the user. Shopify already has test tools for Functions and UI extensions, and `app config validate`. Nothing found checks extension Liquid against the TOML file. | User, scope; planning, limits |
| D24 Agent tooling | Hooks, skills and MCP servers stay a separate project. | They need only the JSON output and exit codes, which this project keeps stable. | Planning |
| D25 Telemetry | None, ever. The only network use is Shopify's public object list, plus the remote file checks Shopify's own rules make when a theme turns them on. | Part of what the tool promises. | Planning |
| D26 Readable code | The rules under "Code" in the architecture spec apply to every branch, and every review checks them. | The user wants code that is clear, simple, easy to maintain and easy for a person to read. | User |
| D27 Checks are plain functions | Our checks take the model and return findings. They don't use Shopify's `Checker`. | Easier to read and to test, for the price of handling silencing comments ourselves. | Planning |
| D28 Definitions checks live here | Metafield and metaobject definitions, from live stores and from apps, are checked in Themegate and not in one theme's own Theme Check setup, with the other checks found worth adding. | It serves every theme, is faster, and a check that crashes can't look like a pass. Evidence against hurry: none of the 92 defects recorded for one real theme was a misspelled or changed definition. | User, scope; planning, choice of checks |
| D29 Gate never fetches definitions | It only reads files that Shopify's own CLI has saved, or that an app wrote. The user runs the CLI. | Gate never handles access to a store. The price is an extra command when definitions change. | User |
| D30 One committed file | Definitions are kept in our own versioned format, which imports Shopify's. | Shopify's file leaves out metaobjects, choices and reference targets, and Git ignores it. | Planning |
| D31 Shopify's Ruby engine renders | Rendering uses Shopify's own `liquid` gem, on Ruby in WebAssembly. No engine kept by a single author, such as `lsf-liquid`. | A project with one maintainer may be a hobby and can stop. The gem is the engine Shopify wrote, and scored 98.9% on its published tests. The price is about a second to start and a 36 MB file. | User, the engine; planning, WebAssembly |
| D32 Rendering comes early | Local rendering is built right after the check for object properties, before the first public release. | It's for catching small mistakes while a theme is being developed. The price is a later release. | User |

D19's count came from a rough text search, not from this project's parser.

# GitHub issues and discussions (pulled 2026-12-23)

Scope: all issues (open and closed) and Discussions of the 16 repos in the brief; cli and shopify-cli filtered to theme mentions. 7,317 items. Horizon has issues and Discussions disabled. Raw JSON and scripts: ../scratch/issues/.

## Theme clusters (title keyword match; overlaps; approximate)

| theme | issues | reactions | comments | span | open | closed completed* | not planned |
|---|---|---|---|---|---|---|---|
| theme dev reliability / hot reload / upload | 458 | 327 | 3162 | 2015-2026 | 2 | 431 | 14 |
| auth / store password / login | 122 | 146 | 922 | 2015-2026 | 0 | 118 | 2 |
| editor JSON vs code sync (settings_data, templates, overwrite, multi-store) | 82 | 144 | 517 | 2014-2026 | 9 | 66 | 7 |
| build step / Sass / TS / bundlers / Tailwind | 121 | 98 | 606 | 2015-2025 | 18 | 100 | 3 |
| CSS/JS inside Liquid tags | 20 | 9 | 77 | 2021-2026 | 6 | 13 | 1 |
| formatter (Prettier) breakage/churn | 85 | 39 | 190 | 2021-2026 | 10 | 70 | 5 |
| linter false positives / suppression / config | 80 | 22 | 166 | 2020-2026 | 8 | 66 | 5 |
| custom checks / extensibility | 19 | 6 | 31 | 2020-2026 | 3 | 16 | 0 |
| types / completion / LiquidDoc / snippet contracts | 167 | 82 | 297 | 2013-2026 | 27 | 129 | 8 |
| metafields / metaobjects | 30 | 15 | 106 | 2021-2025 | 11 | 17 | 1 |
| schema authoring / validation / reuse | 78 | 44 | 293 | 2017-2026 | 19 | 55 | 2 |
| translations / locales | 65 | 20 | 201 | 2010-2026 | 10 | 50 | 5 |
| folders / project structure | 17 | 29 | 76 | 2016-2026 | 3 | 12 | 2 |
| language ergonomics (ternary, boolean logic, macros, snippet args) | 15 | 432 | 253 | 2012-2025 | 11 | 4 | 0 |
| debugging / errors / line numbers / source maps | 52 | 52 | 314 | 2010-2026 | 12 | 40 | 0 |
| CI / automation / non-interactive | 44 | 36 | 164 | 2017-2026 | 7 | 35 | 2 |
| performance profiling / Lighthouse | 33 | 13 | 175 | 2014-2026 | 6 | 19 | 8 |
| testing Liquid output (unit/snapshot/fixtures) | 0 | 0 | 0 | - | 0 | 0 | 0 |
| AI agents | 23 | 2 | 15 | 2026-2026 | 19 | 2 | 1 |

*"completed" includes stale-bot closures (cli, shopify-cli). Dawn is excluded from most rows. "testing" row is 0 by title; see its section.

## Theme dev reliability, upload, auth

### CLI network failures in theme dev/push were collected into one tracking issue
- source: https://github.com/Shopify/cli/issues/6062
- date: 2025-07
- who: maintainer
- kind: statement
- evidence: "main issue for network-related problems that have been hindering developers using `theme` commands"
- weight: 58 comments, 1 reaction; closed 2025-10
- note: Recurring class; closure includes stale-bot process.

### theme dev showed the published theme instead of the development theme
- source: https://github.com/Shopify/cli/issues/3466
- date: 2024-02
- who: developer
- kind: complaint
- evidence: "Shopify theme dev returns published theme instead of development theme"
- weight: 74 comments, 14 reactions; fixed 3.60
- note: Maintainer karreiro reported the fix in May 2024.

### Storefront bot verification (429) blocked local preview
- source: https://github.com/Shopify/cli/issues/6416
- date: 2025-09
- who: developer
- kind: complaint
- evidence: "Your connection needs to be verified before you can proceed"
- weight: 65 comments; closed 2026-01
- note: Staff said in Nov 2025 they could not reproduce. Caused by platform-side protection (inferred).

### cli repo stopped taking new issues, and closed issues are not tracked
- source: https://github.com/Shopify/cli/issues/6416#issuecomment-4032665316
- date: 2026-03
- who: maintainer
- kind: statement
- evidence: "This repository no longer tracks issues (you'll notice that you can't create new ones)."
- weight: n/a
- note: So 2026 demand in the CLI is under-represented in this data.

### About 30% of closed theme-related CLI issues were closed by a stale bot but show as completed
- source: https://github.com/Shopify/cli/issues
- date: accessed 2026-12-23
- who: developer
- kind: source-code
- evidence: "(count) 284 of 927 closed Shopify/cli and 153 of 405 closed shopify-cli theme issues carry a stale notice in their last 4 comments"
- weight: n/a
- note: Inferred lower bound. "Closed/completed" does not mean fixed.

## Editor JSON vs code: overwrite, sync, multi-store

### Developers cannot run one branch against several stores because merchant JSON lives beside code
- source: https://github.com/Shopify/cli/issues/3509
- date: 2024-03
- who: developer
- kind: request
- evidence: "(title) [Feature]: Multiple Stores Using Same Github Branch"
- weight: 10 reactions, 51 comments; OPEN (reopened after stale close); "Still relevant" 2026-12
- note: Unsolved.

### Shopify staff: not forgotten, no timeline
- source: https://github.com/Shopify/cli/issues/3509#issuecomment-4661951727
- date: 2026-06
- who: maintainer
- kind: statement
- evidence: "We may be looking at this in the near future but I cannot promise any kind of timeline."
- weight: 2 reactions
- note: Platform owner reserves this problem; a restructure could obsolete third-party workarounds (inferred).

### Content in settings_data.json is easy to overwrite
- source: https://github.com/Shopify/shopify-cli/issues/2455
- date: 2022-07
- who: developer
- kind: complaint
- evidence: "It's very easy to overwrite content without knowing it."
- weight: 16 comments; closed 2023-05 with the CLI 2 sunset, not fixed
- note: Staff said it was not a CLI-level problem.

### App and online-editor edits get overwritten on deploy
- source: https://github.com/Shopify/themekit/issues/330
- date: 2017-02
- who: developer
- kind: complaint
- evidence: "(title) Detecting remote changes to theme"
- weight: 14 reactions, 56 comments; closed 2017-08
- note: Themekit added version checks, later removed for inconsistencies (themekit#540). Same pain recurs in slate#403.

### --theme-editor-sync asks for a reconciliation strategy every run
- source: https://github.com/Shopify/cli/issues/4715
- date: 2024-10
- who: developer
- kind: complaint
- evidence: "(title) CLI always requesting reconciliation strategy for settings_data.json"
- weight: 8 reactions; closed not planned 2025-03; still reported 3.86.0 (2025-11)
- note: Partly solved. A flag for it (cli#4533, 13 reactions) was closed 2024-12; commenters asked why.

### Editor-sync override prompt confuses and still happens
- source: https://github.com/Shopify/cli/issues/4667
- date: 2024-10
- who: developer
- kind: complaint
- evidence: "I can confirm this is still an issue"
- weight: 9 comments; closed 2025-01; reconfirmed 2026-07
- note: Unsolved for some.

## Types, snippet contracts, completion

### LiquidDoc RFC: snippets have weak interfaces
- source: https://github.com/Shopify/liquid/issues/1852
- date: 2024-11
- who: maintainer
- kind: statement
- evidence: "their weak interfaces make it easy to overlook dependencies when rendering them"
- weight: 19 reactions, 19 comments; shipped as {% doc %} (liquid PR 1895)
- note: Shopify has taken the snippet-contract ground.

### Discouraging globals passed to snippets was dropped
- source: https://github.com/Shopify/theme-tools/issues/423#issuecomment-2420401700
- date: 2024-10
- who: maintainer
- kind: statement
- evidence: "In 2 years we haven't found a good solution to this problem. I'm willing to let it go."
- weight: 1 reaction
- note: Closed in Oct 2024 backlog triage.

### A commenter ties several lint requests to missing real types
- source: https://github.com/Shopify/theme-tools/issues/423#issuecomment-2420766555
- date: 2024-10
- who: developer
- kind: statement
- evidence: "probably reopen if there's ever actual TYPEs , or object creation, we can evaluate in liquid"
- weight: 0
- note: Weak signal for a type checker.

### Block settings cannot be narrowed by block type
- source: https://github.com/Shopify/theme-tools/issues/223
- date: 2023-11
- who: developer
- kind: request
- evidence: "(title) Support discriminated unions"
- weight: 2 reactions; OPEN
- note: Maintainer sketched a control-flow-graph design; not built. Unsolved.

### doc-param types are not checked for variable arguments
- source: https://github.com/Shopify/theme-tools/issues/818
- date: 2025-02
- who: maintainer
- kind: request
- evidence: "(title) [LiquidDoc] Support param type validations when value is a variable"
- weight: 0; OPEN
- note: Unsolved gap in type checking.

### Types are lost through array filters
- source: https://github.com/Shopify/theme-tools/issues/1086
- date: 2025-11
- who: developer
- kind: complaint
- evidence: "Liquid currently lacks a lot in the array manipulation area"
- weight: 6 comments; OPEN
- note: Unsolved.

### doc tag causes Unknown object warnings for globals
- source: https://github.com/Shopify/theme-tools/issues/944
- date: 2025-05
- who: developer
- kind: complaint
- evidence: "Could this be prioritized? We're having a lot of pollution warnings due to this."
- weight: 4 comments; OPEN; +1 2026-02
- note: Unsolved.

### strict_variables cannot test whether a variable exists
- source: https://github.com/Shopify/liquid/issues/1034
- date: 2018-09
- who: developer
- kind: complaint
- evidence: "(title) strict_variables throws exception on checking if variable exists"
- weight: 22 reactions, 25 comments; OPEN
- note: Open-source Liquid users, mostly outside themes.

### Unknown filters are silently ignored
- source: https://github.com/Shopify/liquid/issues/422#issuecomment-227186634
- date: 2016-06
- who: developer
- kind: complaint
- evidence: "Just wasted 30 minutes figuring out why a filter I tried to use didn't generate expected results."
- weight: 3 reactions; issue OPEN
- note: Theme Check UnknownFilter covers themes (inferred).

## Metafields and metaobjects

### No check that referenced metafields exist
- source: https://github.com/Shopify/theme-tools/issues/575
- date: 2024-11
- who: maintainer
- kind: request
- evidence: "We need to verify if metafields being used in the code are valid."
- weight: 0 reactions; OPEN
- note: Unsolved 2026-12; author wording reads as internal ticket (inferred).

### Metaobject completion is missing
- source: https://github.com/Shopify/theme-tools/issues/544
- date: 2024-10
- who: developer
- kind: request
- evidence: "Metaobjects are hard to code with. Let's make that better."
- weight: 2 reactions; OPEN
- note: Unsolved.

### Metafield usage search: build it yourself
- source: https://github.com/Shopify/cli/issues/5528#issuecomment-3002074143
- date: 2025-06
- who: maintainer
- kind: statement
- evidence: "You would generate your own Admin API token and then query the API yourself."
- weight: closed not planned
- note: Refusal; opening for a small tool.

## Linter trust: false positives, silent failure, configuration

### Unmodified Horizon fails theme check, breaking the feedback loop
- source: https://github.com/Shopify/theme-tools/issues/1133
- date: 2026-02
- who: developer
- kind: complaint
- evidence: "I depend on the feedback loops, especially when Claude Code is not great on the relatively obscure Shopify codebase."
- weight: closed not planned 2026-03
- note: Staff said some warnings would be fixed in tooling and Horizon. Baseline/ratchet need (inferred).

### False JSONMissingBlock forces disabling the check
- source: https://github.com/Shopify/theme-tools/issues/1144
- date: 2026-03
- who: developer
- kind: complaint
- evidence: "This issue force us to ignore the JSONMissingBlock check on affected templates."
- weight: 8 reactions; OPEN
- note: Unsolved; a contributor offered a fix before PRs closed.

### A clean result may not mean a completed scan
- source: https://github.com/Shopify/theme-tools/issues/1367
- date: 2026-10
- who: developer
- kind: request
- evidence: "verify that all selected checks completed successfully, rather than treating a returned list of offenses as proof"
- weight: 0; OPEN, no reply
- note: Reporter says rejected check pipelines appear ignored without onError (their claim, not verified).

### Parse errors make the theme graph report false dead code
- source: https://github.com/Shopify/theme-tools/issues/1290
- date: 2026-09
- who: developer
- kind: complaint
- evidence: "buildThemeGraph` silently emits that file as a node with **zero dependencies**"
- weight: 0; OPEN
- note: Silent failure.

### UndefinedObject in snippets was never restored under the old design
- source: https://github.com/Shopify/theme-tools/issues/448#issuecomment-2420408501
- date: 2024-10
- who: maintainer
- kind: statement
- evidence: "This issue is a downstream effect that I don't think we need to keep track of."
- weight: 10 comments
- note: Superseded by LiquidDoc.

### Theme Check assumes the standard layout; build-step users are told to lint the output
- source: https://github.com/Shopify/theme-tools/issues/278#issuecomment-1941670004
- date: 2024-02
- who: maintainer
- kind: statement
- evidence: "Normally the recommendation is to disable the ones you don't like in `src/.theme-check.yml`"
- weight: closed not planned 2025-09
- note: Source-layout linting is refused.

### Offline Theme Check startup was judged very low value
- source: https://github.com/Shopify/theme-tools/issues/21#issuecomment-1727712673
- date: 2023-09
- who: maintainer
- kind: statement
- evidence: "Terribly low value. You need to lose wifi connection between downloading the extension and then using it."
- weight: issue still OPEN
- note: Evidence against offline operation as a selling point.

### Custom check documentation lacks a working example
- source: https://github.com/Shopify/theme-tools/issues/366
- date: 2024-06
- who: developer
- kind: complaint
- evidence: "I've been trying to add some custom checks to my theme, but I could not make it work."
- weight: 2 comments; OPEN
- note: Extensibility is weakly demanded: 19 titled issues, 6 reactions in all.

## CSS, JS, TypeScript and build steps

### IntelliSense inside stylesheet/javascript tags
- source: https://github.com/Shopify/theme-tools/issues/860
- date: 2025-03
- who: developer
- kind: request
- evidence: "We're talking about adding support for JavaScript, too, but it's a slightly larger lift."
- weight: 1 comment; OPEN
- note: Staff (graygilmore) reply: CSS merged (PR 851), JS not yet.

### Click-through to CSS classes and JS functions
- source: https://github.com/Shopify/theme-tools/issues/523
- date: 2024-10
- who: developer
- kind: request
- evidence: "It's hard to find CSS classes and JS functions when they are all in giant files"
- weight: 0; OPEN
- note: Unsolved.

### Running real CSS tooling needs: Dawn CSS loading questioned
- source: https://github.com/Shopify/dawn/issues/1392
- date: 2022-02
- who: developer
- kind: complaint
- evidence: "(title) Question about the CSS loading strategy"
- weight: 11 reactions, 16 comments; closed not planned 2025-07 (bulk)
- note: Theme design, not tooling. No issue found asking to run stylelint/eslint on Liquid-tag CSS/JS.

### Official bundling toolchain was abandoned
- source: https://github.com/Shopify/slate/issues/1020
- date: 2019-04
- who: developer
- kind: complaint
- evidence: "(title) Slate Discontinued?"
- weight: 13 reactions, 21 comments; repo archived
- note: Build-step demand (121 titled issues) is mostly Slate era, 2017-2019.

## Project structure, deprecations

### Subfolders for snippets and sections
- source: https://github.com/Shopify/slate/issues/289
- date: 2017-09
- who: developer
- kind: request
- evidence: "(title) Allow code to be organized in subfolders in `src/snippets` and `src/sections`"
- weight: 24 reactions, 23 comments; OPEN on archived repo
- note: Platform still needs flat folders (inferred).

### Official tooling churn distrusted
- source: https://github.com/Shopify/slate/issues/1087
- date: 2020-01
- who: developer
- kind: complaint
- evidence: "Every year or so there's a new tool that comes out from Shopify and then, six months later, it gets deprecated."
- weight: 31 reactions
- note: Argues for layering on official engines, not replacing them.

### theme-tools closed to outside pull requests
- source: https://github.com/Shopify/theme-tools/issues/1468
- date: 2026-12-09
- who: maintainer
- kind: statement
- evidence: "This repository no longer accepts pull requests, and only people with write access can open one."
- weight: n/a
- note: Gaps cannot be fixed by upstream PR; issues still accepted.

## Language ergonomics

### Ternary refused in 2013, later admitted wrong
- source: https://github.com/Shopify/liquid/issues/236#issuecomment-22038311
- date: 2013-08
- who: maintainer
- kind: statement
- evidence: "Hm I don't think we will implement this. Not a big demand for this at Shopify. Sorry."
- weight: 360 reactions; issue 208 reactions
- note: Asked again: #1264 (87, open), #2033 (21, open). Highest reaction weight in the data.

### Macros refused to keep templates simple
- source: https://github.com/Shopify/liquid/issues/580#issuecomment-246692373
- date: 2016-09
- who: maintainer
- kind: statement
- evidence: "This isn't something we're interested in supporting in Shopify, because it would significantly increase the complexity of templates."
- weight: issue 22 comments, OPEN
- note: A compile step adding syntax would fight this stance (inferred).

### render stays literal-only so tools can analyse statically
- source: https://github.com/Shopify/liquid/issues/1269#issuecomment-671417009
- date: 2020-08
- who: maintainer
- kind: statement
- evidence: "This will make it possible to statically analyze the dependencies"
- weight: 14 reactions on issue, 5 on comment
- note: Static analysability is a design goal.

## Debugging, console, performance

### Liquid REPL requested and shipped as theme console
- source: https://github.com/Shopify/cli/issues/1344
- date: 2023-02
- who: developer
- kind: request
- evidence: "(title) [Feature]: Introduce the `shopify theme console` command"
- weight: 35 reactions, 22 comments; fixed 2023-09
- note: Strongest solved signal for quick evaluation without test files.

### Parse errors without line numbers
- source: https://github.com/Shopify/liquid/issues/1413
- date: 2021-03
- who: developer
- kind: complaint
- evidence: "(title) Is it possible to show error line when there are parsing errors?"
- weight: 2 reactions; OPEN
- note: Open-source gem users.

### theme profile platform and auth bugs
- source: https://github.com/Shopify/cli/issues/5414
- date: 2025-02
- who: developer
- kind: complaint
- evidence: "(title) `profile` command not working on Windows on WSL"
- weight: 33 comments; closed
- note: Little demand for new profiling tools: few reactions.

## Testing, offline rendering, fixtures (evidence mostly against)

### No issue in about 7,300 asks by title for unit or snapshot testing of theme Liquid
- source: https://github.com/Shopify/theme-tools/issues
- date: accessed 2026-12-23
- who: developer
- kind: source-code
- evidence: "(search) title and body regexes for unit test, snapshot test, fixtures, mock data, local rendering over all listed repos"
- weight: 0 titled requests
- note: Inferred from keyword search; forums not covered. Absence in trackers is not proof of no need.

### One 2018 request names missing unit testing, on an archived tool
- source: https://github.com/Shopify/slate/issues/422
- date: 2018-03
- who: developer
- kind: request
- evidence: "No code validation or unit testing available A missing component for Slate"
- weight: 15 reactions, 0 comments; OPEN
- note: Title asks for linting; testing only mentioned.

### A Liquid preview tester was asked for once
- source: https://github.com/Shopify/liquid/issues/1448
- date: 2021-05
- who: developer
- kind: request
- evidence: "I am searching for a liquid tester"
- weight: 2 reactions, 0 comments
- note: Weak signal.

### Local server demand was about devices and assets, not offline rendering
- source: https://github.com/Shopify/cli/issues/1259
- date: 2023-01
- who: developer
- kind: request
- evidence: "(title) [Feature]: Local server"
- weight: 1 reaction, 24 comments; fixed 3.55.0
- note: Do not count as offline rendering demand.

### LiquidJS users hit Shopify compatibility gaps
- source: https://github.com/harttle/liquidjs/issues
- date: accessed 2026-12-23
- who: developer
- kind: source-code
- evidence: "(count) 103 of 560 issues/discussions mention Shopify; 15 reactions; 2016 onward"
- weight: low reactions
- note: Any local renderer inherits a fidelity burden (inferred). Examples #465, #326, #387.

### Reference-spec suite itself has disagreements with Ruby Liquid
- source: https://github.com/Shopify/liquid-spec/issues/170
- date: 2026-11
- who: developer
- kind: complaint
- evidence: "Five liquid-spec cases appear to disagree with Shopify's open-source Ruby Liquid 5.14.0"
- weight: 0; OPEN
- note: Fidelity testing has an imperfect oracle.


# A type checker and test kit for Shopify themes

A small open-source command-line tool, written in Rust, that runs Shopify's own theme checks much faster and adds the ones they miss. It starts with one new check and grows by modules that share one core. This is a personal project, separate from any store's work. The research behind it is indexed in [research/README.md](research/README.md).

Status: plan only. Nothing here is built except throwaway probes in `research/prototype/`. The stages are planned in detail in [.agents/plans/roadmap.md](.agents/plans/roadmap.md), which wins where the two differ. This file stays as the reasoning behind it.

## What the research changed

The first idea was a local test runner for Liquid snippets. It stays in the plan, as the third module. A checker for names and types goes first, for four reasons.

1. **Local rendering filled up this autumn.** Three projects that render themes offline appeared in October 2026, and Shopify wrote in December that its new Rust renderer is tested on developers' own machines. A one-person renderer would be chasing all of them.
2. **Nobody asks for snippet tests.** About 7,300 GitHub issues hold no request for them, and developer forums hold almost none. They do ask for checks on metafields and argument types, and those requests are still open. No request for the settings check turned up either, so its case rests on what it finds.
3. **Shopify published its Liquid parser as a Rust library in November.** The hardest part of a checker is now a dependency. The library parses and lints, but it doesn't follow what a variable holds.
4. **A probe found real mistakes on the first try.** About 50 dense lines of Rust on that parser reported 26 settings that Horizon and Dawn read but never define. All 26 were right, and Theme Check reports none of them. It took under 0.1 s and 8 MB per theme.

One example: Horizon's "add to cart" block prints `settings.button_text_case`, but the settings are called `button_text_case_primary` and `button_text_case_secondary`. The page gets an empty CSS value and nobody is told.

**The honest limit:** in one mature theme's history of 92 defects, static checks like this would clearly have caught 8, and rendering roughly 20. Finished code has few live misspellings. The checker earns its place while code is being written and when a setting is renamed; tests catch wrong logic. That is why tests stay in the plan.

## What it is

For a developer or small agency working on themes in Git, often with a coding agent. It runs Shopify's Theme Check inside it, so one command replaces `shopify theme check`.

- **It leaves alone** what others do well: formatting (`lq`), the editor's language server, local storefronts (`local-storefront`), bundling (`shopify-vite`), and settings merges (Shopkeeper).
- **It never guesses.** When it can't tell what a variable holds, it reports nothing for that line and counts it. Once the type tracking is in, every run ends with the share of reads it could check, so a clean result can't be mistaken for a complete one.
- **It needs no store or login** and has no telemetry. Shopify's library fetches its public object list and keeps a copy, and a few of its checks look up remote files.

## How it fits together

```
                 ┌─ Shopify's checks (theme-check crate) ─┐
theme files ─────┤                                        ├──> one report: text, JSON, GitHub
                 └─ our checks, run by the same crate ────┘
                          │
                          └─ model: settings, snippet parameters, object types
                                    └──> rename (module 2), test (module 3)
```

The tool runs Shopify's linter inside itself and adds its own checks to it. That brings the parser, the theme's existing `.theme-check.yml`, and the comments that silence a finding, without writing any of them. The model is our own part: what each name is and which type it has.

This was tried on the published crate. One program ran both sets of checks on Horizon in 0.67 s. On a large theme it gave exactly the Shopify CLI's 52 findings plus ours, in 0.74 s instead of about 10.

Modules are folders compiled into one program. There is no plugin system: the tools studied all postponed one.

## Why Rust

It is strictly typed, starts in milliseconds and uses a few megabytes. What settles it is that Shopify's parser is now a Rust library: Go or Zig would mean writing and maintaining a Liquid parser first. TypeScript is the serious alternative: Shopify's editor tooling already tracks some types there, and it is much easier to learn. The price is speed and memory. On Dawn, Shopify's own checker took 0.34 s and 74 MB in Rust, against 4 s or more and 420 MB in TypeScript, for the same 27 findings.

The cost is learning Rust's ownership rules and slower builds. This program suits a beginner better than most, since it reads files, builds one model and prints findings, with no async code and little shared state.

**First dependencies:** `theme-check`, which includes the parser, `serde_json`, `clap` for the command line, `annotate-snippets` to show the code around a finding, and `insta` for the tool's own tests. Shopify's crates are version 0.x and take no outside patches, so pin exact versions, keep every use of them in one file, and use only the functions they document as public. They are MIT, so a fork is possible if they stop.

## Module 1: check

### First version: Shopify's checks, plus settings that don't exist
Runs every Theme Check rule with the theme's own configuration, then adds one of ours.

Reports `settings.x`, `section.settings.x` and `block.settings.x` when no schema defines `x`, with the closest real name as a hint.

Done when:
- Shopify's findings match `shopify theme check` line for line on Horizon, Dawn and one real theme.
- It reports the 26 known cases on Horizon `4a79bff` and Dawn `ff017e5`, and nothing else.
- A snippet that receives its own `settings` from a caller isn't reported.
- `block.settings.x` in a section is checked against that section's block types, and accepted if any of them defines `x`. A section that also takes shared theme blocks is left alone for now and counted as unchecked.
- Findings come as readable text, JSON and GitHub annotations. Exit code 0 means clean, 1 means findings, 2 means one of our checks didn't finish. Shopify's library hides crashes in its own checks, so the report says so instead of promising more.
- Theme Check's own comments silence it. A baseline file accepts today's findings, so an existing theme can start clean and a coding agent sees only what it added.
- Horizon takes under 1 s and 120 MB.

### Second: object properties
`product.titel`, or `.width` on something that isn't an image. The probe could check about 70% of all property reads in both themes, but most of its reports on objects were wrong, because Shopify's published list has gaps (`line_item.index` is missing, for example) and the probe simplified some types. The fix is to copy, not invent: Shopify's language server has 1,174 lines of TypeScript that follow types through assignments, loops and filters, with 34 tests, under MIT. Port that and its tests. It also needs a corrections file, and stays off by default until fewer than 1 report in 20 is wrong on four public themes, counted by hand.

### Third: the store's own fields and snippet arguments
Metafields from `.shopify/metafields.json`, which the Shopify CLI already writes, and variables passed to a snippet whose `{% doc %}` asks for another type. Shopify has open issues for both. Metaobject definitions aren't in that file, so they wait.

It uses the `{% doc %}` types Shopify already has. No new syntax.

## Module 2: rename

`rename setting old new` changes a setting's name in the schema, its presets, the Liquid that reads it and the theme's JSON files, and shows the edits before writing them. Shopify's editor renames variables, not settings, and the 26 leftovers show what a half-done rename leaves behind. The check finds the damage; this prevents it.

It must warn that a live store keeps its own copy of those JSON files: until they are pulled and updated too, the merchant's saved value under the old name is lost. Nothing here has been tried yet, so start with a probe on a copy of Horizon.

## Module 3: test

The original idea, smaller. Shopify has published nothing for this in Rust. A case is a file beside the snippet holding its data; the tool renders the snippet and compares the result with what was approved. The model from module 1 checks the test data, so a misspelled field in a test is an error.

Don't write an engine. `lsf-liquid` is an MIT Rust engine whose author reports 4,608 of 4,630 applicable specs passing. It is 12 weeks old with one author, so it has to earn its place first:

- Score it on the 2,571 specs used in the research. Shopify's own engine got 98.9%; accept 98% or more. This wasn't done in the research: the run was blocked by a permission check.
- In CI, render the same cases through Shopify's Ruby engine in WebAssembly, which the research got working, and compare.
- If it fails, use the Ruby engine for tests. It takes about a second to start, which is acceptable there.

An unsupported filter fails the test by name. Rendering something close would bring back the silent mistakes this is meant to catch.

## Later: styles

Hand the CSS inside Liquid files to an existing CSS checker and map its findings back to the right line. No such bridge was found. Blocks with Liquid in them need the Liquid blanked out at the same length first, which nobody here has tested. JavaScript is left out, because Shopify has an ESLint plugin for themes in progress.

## Not planned

A language server (Shopify's answers an edit in 0.2 s), a formatter, a "what does this change affect" report (tried: on Horizon the answer is nearly always everything), Shopify Functions tooling, a local storefront, a new template syntax, a plugin system, automatic theme updates, a hosted service, or anything that logs in to a store. Agent tooling is a separate project; its findings are in [research/agent-infrastructure.md](research/agent-infrastructure.md).

## Order of work

Each step fits one session and ends with something usable.

1. Name, licence and an empty Rust project with its checks. Suggested: MIT, and `themewright` or `liquid-strict`, both free on npm and crates.io on 2026-12-23. Keep "Shopify" out of the name, since its terms allow the mark only to say a product is compatible.
2. Shopify's checks through the library, plus the settings check, with the 26 known cases as its test.
3. Baseline, JSON and GitHub output, and a test of what happens with no network.
4. **Stop and use it** on real theme work for a month. Continue only if it caught something Theme Check missed; if it was only faster, keep it as it is.
5. Port the type tracking, then object properties behind an option.
6. A probe of `rename`, then the module if the probe holds up.
7. Packaging: one binary per system, installed through npm the way Biome does it, since theme developers already have Node. `dist` can build the releases. Signing for direct downloads on Windows and macOS costs money, so npm comes first.
8. **Stop and ask.** Show it to five theme developers. Module 3 starts only if you or they want it.

CI downloads Horizon and Dawn at fixed commits and shows how the findings changed. Their licences forbid copying their code into this repository.

## When to stop

- Shopify publishes its own fast `theme check` program and adds the settings check. Then keep only what it still misses. This is the main risk over the next year: Shopify adds type checks in small steps, and announced "typed contracts" for Liquid blocks this autumn.
- After a month of real use it has caught nothing.
- Shopify releases its local renderer. Then module 3 becomes a thin layer over it, or goes.

## A risk to the whole idea

Shopify's AI theme editor, Canvas, arrived in October. Its help page says a theme edited there can't be downloaded, and staff expect Canvas to become the default editor. No local tool reaches those themes. Developers are asking for Git support and staff say it's "on our radar". Shopify is also previewing templates written in Liquid instead of JSON, which favours a tool that reads Liquid. Check both before module 3.

## Room to grow

If it catches on, the paid part would be for agencies: one report across many client themes, and a check of what a theme update would break. The research found nobody paying for developer tooling of this kind, so treat that as a possibility and keep the tool useful for free.

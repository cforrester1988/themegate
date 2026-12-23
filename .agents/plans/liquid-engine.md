# Run Shopify's Ruby engine (roadmap 15)

Status: ready
Repository: themegate · Branch: `feature/liquid-engine` from `main`
Verified against: `liquid` 5.14.1 on rubygems.org, `@ruby/3.3-wasm-wasi` 2.10.1, `Shopify/liquid-spec` v2.1.0 and the research's own scores, 2026-12-23
Specs: architecture.md (Dependencies, AR8), rendering.md (RN5)
Integrate: automatically, once the checks and review pass

## Goal
`gate` can render a piece of Liquid with Shopify's own engine, on a machine without Ruby. Tests and previews are built on this, and an engine that's slightly wrong would hide the very mistakes they're meant to show. It fails if the engine starts too slowly to run after an edit, or if a misspelled name renders as nothing.

## Requirements
- R1 The engine is Shopify's `liquid` gem, unchanged, at a fixed version, on Ruby built for WebAssembly (D31).
- R2 One way to run it, chosen by trying both on the same cases: inside `gate` through `wasmtime`, or by starting Node, which theme developers already have. Inside `gate` wins unless it breaks a limit in A2, because then nothing else has to be installed and no other program is started.
- R3 The engine gets no network, and only the files it's given.
- R4 A misspelled name in test data can be made an error, at any depth of `{% render %}`.
- R5 One start serves a whole run: many renders share one engine, and one render can't change the next.
- R6 An error in the Liquid, in the engine or in starting it is reported with its cause. It never looks like empty output.
- R7 One broken tag doesn't stop the rest: the error comes back with its file and line, and the rest of the text still renders. A filter, tag or name the engine doesn't know comes back the same way, and never passes its input through unchanged. [Whole pages](page-rendering.md) depend on this.
- R8 A whole theme can be loaded: the engine takes all of a theme's Liquid at once, or only the files a render uses, whichever the measurement in A2 favours.

## Acceptance criteria
- [ ] A1 The right engine (R1): the scoring script gives about the 98.9% the research measured on the 2,571 specs, and every miss is on a committed list with a one-line reason. Shown by: the score in CI.
- [ ] A2 Speed and size (R2, R8): start time, memory, time for 100 small renders, time to parse all of Horizon's Liquid (0.9 MB without schemas, CSS and JavaScript) and to render its largest snippet, download size and build time for both ways, in a table in Progress. Rough targets: ready in 1 second, 300 MB, and Horizon parsed in 3 seconds, because rendering a whole theme should take under 10. Shown by: timed runs.
- [ ] A3 Closed off (R3): Liquid and Ruby code that try to open a file outside the given ones, or a connection, fail. Shown by: a test.
- [ ] A4 Strict names (R4): `level.titel` inside a snippet rendered by a snippet gives an error with a line number. A `{% doc %}` parameter that wasn't given doesn't. Shown by: tests.
- [ ] A5 Shared start (R5): two renders with the same variable names don't see each other's values. Shown by: a test.
- [ ] A6 Failures (R6): a syntax error, an endless loop stopped by a limit, and a missing engine file each give their own message. Shown by: tests.
- [ ] A8 The rest still renders (R7): a file with an unknown filter, an unknown tag and a division by zero gives three errors with lines, and all of the text around them. Shown by: a test.
- [ ] A7 Recorded (R2): the decisions log names the way it's run, the versions, the score and the licences. Shown by: the entry.

## Out of scope
- Writing an engine, or using one kept by a single hobby author (D31).
- Shopify's own filters, tags, objects and sample data: [rendering-base](rendering-base.md).

## Decisions
D31 from the decisions log.
- P1 If Shopify has released its own local renderer by then, score that first. It wins if a program can call it and its licence allows it.
- P2 Shopify's own filters and tags will be written in Ruby, in small files, because the engine calls them directly. That's a second language to maintain, for much less code between the two. Ruby only prints: reading files and deciding what to render stays in Rust (AR8).

## Open decisions
None.

## Boundaries
- If it's run by starting Node, the source rule against starting programs gets one exception, for one file, with its reason.
- `gate check` must not load the engine or get slower because of it.

## Checks
- The project's check command and the scoring job pass.

## Steps
1. Look for a renderer from Shopify (P1). Then get the gem to run both ways and fill in A2's table (R1, R2, A2). If neither comes near the targets, or parsing Horizon takes over 10 seconds, stop and ask: whole pages wouldn't be worth building on it.
2. The engine's own module in the core, with its errors and its limits (R3, R5 to R8, A3, A5, A6, A8).
3. Strict names (R4, A4).
4. The scoring job and the record (A1, A7).

## Progress
Not started.

## Review
Not reviewed.

## References
- `research/corpus/engine.md`, and `rb.mjs`, `kit.rb`, `fair.mjs` and `proof.mjs` in `research/prototype/`. Measured there under Node: 0.7 to 1.2 s to start, a 36 MB file and an 11 MB download.
- Ruby 3.3's `strscan` is older than the gem asks for, so two small methods had to be added. The Ruby 4.0 build lacks `bigdecimal`. A build with both is the clean fix, not tried yet.
- An unknown tag is an error while the file is parsed, which stops the whole file. R7 needs a stand-in for it.
- The engine's strict mode has two traps, both described there: it's off inside `{% render %}`, and it raises too early on shared names.

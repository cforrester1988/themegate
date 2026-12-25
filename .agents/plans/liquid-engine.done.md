# Run Shopify's Ruby engine (roadmap 15)

Status: done, merged in 0586a7e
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
- R7 One broken tag doesn't stop the rest: the error comes back with its file and line, and the rest of the text still renders. A filter, tag or name the engine doesn't know comes back the same way, and never passes its input through unchanged. [Whole pages](page-rendering.done.md) depend on this.
- R8 A whole theme can be loaded: the engine takes all of a theme's Liquid at once, or only the files a render uses, whichever the measurement in A2 favours.

## Acceptance criteria
- [x] A1 The right engine (R1): the scoring script gives about the 98.9% the research measured on the 2,571 specs, and every miss is on a committed list with a one-line reason. Shown by: the score in CI. Evidence: 2,548 of 2,571 (99.1%) at `28e13eb`. The 23 misses are in `src/core/engine/shopify_specs/known-misses.txt`, each with its reason and with the text and errors that `gate` gives, and any change in them fails the test. It's part of the check command, so CI prints it from the first push on.
- [x] A2 Speed and size (R2, R8): start time, memory, time for 100 small renders, time to parse all of Horizon's Liquid (0.9 MB without schemas, CSS and JavaScript) and to render its largest snippet, download size and build time for both ways, in a table in Progress. Rough targets: ready in 1 second, 300 MB, and Horizon parsed in 3 seconds, because rendering a whole theme should take under 10. Shown by: timed runs. Evidence: the table below.
- [x] A3 Closed off (R3): Liquid and Ruby code that try to open a file outside the given ones, or a connection, fail. Shown by: a test. Evidence: `ruby_reaches_no_files_programs_or_connections`, `liquid_reaches_only_the_files_it_was_given`.
- [x] A4 Strict names (R4): `level.titel` inside a snippet rendered by a snippet gives an error with a line number. A `{% doc %}` parameter that wasn't given doesn't. Shown by: tests. Evidence: `a_misspelled_name_in_a_nested_snippet_is_an_error`, `strict_names_accept_what_a_theme_can_rely_on`, `a_misspelled_name_is_an_error_on_every_kind_of_value`.
- [x] A5 Shared start (R5): two renders with the same variable names don't see each other's values. Shown by: a test. Evidence: `renders_do_not_see_each_other`, `a_render_prints_the_same_after_others_as_alone`, `a_full_memory_does_not_stop_the_next_render`.
- [x] A6 Failures (R6): a syntax error, an endless loop stopped by a limit, and a missing engine file each give their own message. Shown by: tests. Evidence: `a_syntax_error_is_printed_in_place_of_its_file`, `a_render_that_exceeds_a_limit_is_named_and_the_others_go_on`, `a_missing_damaged_or_other_engine_file_is_named`, `an_engine_that_cannot_start_says_why`, `a_file_that_is_not_there_is_not_empty`.
- [x] A8 The rest still renders (R7): a file with an unknown filter, an unknown tag and a division by zero gives three errors with lines, and all of the text around them. Shown by: a test. Evidence: `an_error_leaves_the_rest_of_the_file`, `an_unknown_tag_with_an_end_is_one_error`, `an_unknown_tag_is_an_error_where_it_is_not_run`.
- [x] A7 Recorded (R2): the decisions log names the way it's run, the versions, the score and the licences. Shown by: the entry. Evidence: D36.

## Out of scope
- Writing an engine, or using one kept by a single hobby author (D31).
- Shopify's own filters, tags, objects and sample data: [rendering-base](rendering-base.done.md).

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
All steps are done, and the findings of the first review are fixed. The check command passes at `28e13eb` on Linux x64. Not run: macOS, and CI itself, which start with the push.

**No renderer from Shopify (P1).** On 2026-12-23 its repositories hold the gem, the spec suite and the Rust parser crates, and nothing that renders.

**The two ways, measured.** Both ran the same Ruby program and the same input on 8 cores: Ruby 3.3.3, `liquid` 5.14.1, `wasmtime` 52.0.1, Node 26.13.1. Another project kept the machine at a load of 2 to 4, so each time is the fastest of at least five runs and can only be better on a quiet machine.

| | Inside `gate`, compiled in advance | Inside `gate`, compiled at each start | Through Node | Target |
| --- | --- | --- | --- | --- |
| Ready to render | 0.25 s | 1.6 s with the quick compiler, 6 s with the good one | 0.5 s | 1 s |
| Memory, ready / after Horizon | 59 / 74 MB | 425 / 434 MB, or 645 MB | 199 / 211 MB | 300 MB |
| 100 small renders | 0.12 s | 0.12 s | 0.14 s | |
| Parsing all of Horizon's Liquid (285 files, 1.0 MB) | 2.6 s | 2.2 s | 1.6 s | 3 s |
| Largest snippet, `icon` (133 KB, 2 bytes of output) | 0.01 s | 0.01 s | 0.01 s | |
| Largest output, `header-drawer` (57 KB) | 0.13 s | 0.12 s | 0.11 s | |
| Download for a user | 20 MB (55 MB on disk), one file per system | 5 MB | 5 MB, and Node | |
| Added to the program | under 2 MB, and 0.3 MB until a command uses it | under 16 MB | nothing | |
| Added to a clean release build with 4 jobs | 1 to 2 min | 3 min 30 s | nothing | |

**Chosen: inside `gate`, compiled in advance.** It's the only one inside `gate` that stays within A2's limits, so R2 decides. It starts in half of Node's time with a third of the memory, nothing has to be installed, and a render can be limited by counted steps, which end at the same point on every machine.

What that costs:
- One `unsafe` call, because loading compiled code means trusting the file. CR4 forbids `unsafe`, so this needs an exception: one function, with its reason, held to that by `tests/source_rules.rs`. The safe calls all compile at the start, which breaks the limits.
- One file per system and processor. The official `wasmtime` program makes all four on one machine, in about 10 seconds each, so contributors never build the compiler.

**R8:** Rust hands over all of a theme's Liquid, and the engine parses a file when a render first uses it. Sending the texts costs next to nothing, parsing them is what takes the time.

**In use:** all 285 files of Horizon parsed and rendered once with empty data take 4 to 5 s with 85 MB, Dawn's 90 take 2 s, and none of them stops the engine. `gate check` on Horizon is unchanged: 1.1 s and 85 MB, against 1.2 s and 85 MB before. Building everything and running the check command takes about 5 minutes, so CI needs no job of its own. The dependencies are built with `opt-level = 1`: the check command then takes 41 s instead of 93 on a warm build, and a clean build costs 6 minutes more processor time, spread over all cores.

**Where this Ruby gave other answers than Shopify's servers.** The score showed all but the first. The first is evened out in `early_exits.rb`, the last was in `gate`, and the others are evened out in `shopify_liquid.rb`:
- About 65 nested calls of `Array#each` crash Ruby in WebAssembly, and Liquid allows 100 levels. A snippet that renders itself was enough. The method is now written in Ruby, as Ruby 3.4 does itself.
- Items that sort as equal changed places, such as products with the same price.
- `{{ 5 | size }}` gave 4 instead of 8, because this Ruby has 32 bits.
- `serde_json` read some decimals wrong in the last digit, until its `float_roundtrip` was turned on.

**Memory that this Ruby loses.** Each time a block is left early inside a method written in C, 24 KB are gone for good, and the gem did that on every read of a missing property. Each rescued error also takes a part of the stack until the C method around it ends, and about 40,000 of them crash Ruby. `early_exits.rb` has the methods that the gem leaves early, in Ruby, and a frame for each render and each tag. They were found by running the verifier's 1,124 templates 500 times each and watching the memory. 100,000 reads of a missing property, or 10,000 renders of a loop over 10 products, now stay at 55 MB, and Horizon ten times over at 70 MB. If the memory passes half of its limit of 1 GB anyway, the next render gets a fresh start.

**Compared with the unchanged gem** in the same Ruby, each render on its own: the text is the same for all files of Horizon and Dawn, with and without data, and for the 1,124 templates except 15. Those are the size of numbers and the order of equal items from the list above, and with only these two evened out for the gem too, none differs. The text is also the same with strict names and in reverse order. So it is for 130 of 135 files with 50 to 120 levels of `if`, `for`, `case`, `render` and others, mixed. The other five nest more than about 1,400 blocks through snippets. There `gate` gives an error of its own, and the gem itself stops too in four of them.

Decided while building (implementer):
- The engine's files lie beside the program in `liquid-engine/`, not inside it. `gate check` then stays small, builds without the engine and never touches it. An npm package can hold both.
- `wasmtime-wasi` isn't used, because it brings an async runtime. Ruby asks for 12 system functions, which are written here. There is none for files or connections, which is what makes R3 hold.
- All renders of a run are handed over at once and come back as a list. That needs no threads and no conversation between Rust and Ruby. A render that has to be stopped ends Ruby, and the rest gets a new start, for a quarter of a second.
- A misspelled name is reported and the tag goes on with nil, as on Shopify. The gem's own strict mode would drop the whole tag. The gem's code decides what's printed, and only after a nil does `names.rb` look for the part that's missing. What is read from a name without a value isn't reported, because nothing is known about it.
- In the gem, `-%}` or `-}}` at the end of a file trims the start of the file parsed after it. A parsed file is kept for each of the two ways it can start, so a render never depends on those before it.
- Unknown tags are noted while a file is parsed, and reported in every render that uses the file, after the errors from rendering. `elseif` is one of them.
- `made-by` has the versions, sizes and checksums of the engine's files. `gate` compares versions and sizes, and the script compares the checksums and makes damaged files again.
- A render may print 10 MB. Horizon's largest output is 57 KB.
- Shared objects and a file's own variables are given separately, so a snippet can't read what wasn't passed to it.
- `{% schema %}`, `{% stylesheet %}` and `{% javascript %}` are known already here. No plan named them, and Horizon's schemas would be syntax errors as Liquid.
- The clock stands still at 2024-01-01 00:01:58 UTC, the time in Shopify's tests, and random bytes are fixed (RN10).
- `liquid-spec` has no tag v2.1.0. Its version file says 2.1.0 at commit `dac7f18`, which is used instead. The gem of that name on rubygems.org isn't Shopify's.

Known limits, for the plans that build on this:
- `{% render block %}` for an app block is Shopify's own extension, and a syntax error for the gem. It stops 8 of Dawn's files until page-rendering handles it.
- The strictest parser is used (`strict2`), as in the scored tests. The gem also has older, more lenient ones. Which one Shopify uses for a given theme wasn't checked.
- An unknown tag with an `{% else %}` of its own still stops the file, with a syntax error. The unknown tag is reported beside it.
- More than about 40,000 errors of `{% render %}`, `{% for %}` or another tag that holds others, in one render, end that render with "Its memory or its stack was full". They can't get a frame each, because only 65 fit inside each other. A name, a filter or `assign` can fail as often as it likes, until the limit of steps.
- More than about 1,400 blocks inside each other, counted through all snippets, end the render with "too many snippets and blocks are inside each other". Liquid only limits blocks to 100 in a file and snippets to 100.
- A changed byte in `ruby.cwasm` or `library` isn't noticed by `gate`, only by the script.
- Numbers of more than 64 bits in the data are read as decimals.
- The Ruby file also holds other projects' code, such as OpenSSL and zlib. `NOTICE` in the npm package `@ruby/3.3-wasm-wasi` 2.10.1 lists their licences, and a release has to ship it.
- Ruby 3.3 gets no more fixes from about March 2027. Newer builds lack `bigdecimal`, so moving on needs a build of our own.

## Review
The first review and the verification at `6469cbb` found text that depended on earlier renders, silent misspellings and unknown tags, the lost memory, and damaged engine files that weren't noticed. All were fixed. The second review, by reading only, found six more points, and all of them proved right: a property after the first letter of a text, `cycle` without a line, names inside deep blocks, one more way to lose memory in `sort`, and two places that were hard to read. Checking them showed that an error of Ruby itself in a filter lost the whole render. All are fixed and tested.

## References
- `research/corpus/engine.md`, and `rb.mjs`, `kit.rb`, `fair.mjs` and `proof.mjs` in `research/prototype/`. Measured there under Node: 0.7 to 1.2 s to start, a 36 MB file and an 11 MB download.
- Ruby 3.3's `strscan` is older than the gem asks for, so two small methods had to be added. The Ruby 4.0 build lacks `bigdecimal`. A build with both is the clean fix, not tried yet.
- An unknown tag is an error while the file is parsed, which stops the whole file. R7 needs a stand-in for it.
- The engine's strict mode has two traps, both described there: it's off inside `{% render %}`, and it raises too early on shared names.

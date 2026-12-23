# Choose a Liquid engine (roadmap 15)

Status: ready
Repository: themegate · Branch: `chore/liquid-engine` from `main`
Verified against: `lsf-liquid` 0.5.0 on crates.io, `Shopify/liquid-spec` v2.1.0 and the research's own scores, 2026-12-23
Specs: architecture.md (Dependencies)
Integrate: automatically, once the checks and review pass

## Goal
Know which engine can render a snippet the way Shopify does, before building tests on it. A test tool on an engine that's slightly wrong would hide the very mistakes it's meant to show.

## Requirements
- R1 Score `lsf-liquid` on the 2,571 specs the research used, with the same rules for what counts.
- R2 Accept it at 98% or more, with no wrong output in silence among the misses that a theme author would plausibly write. Otherwise use Shopify's Ruby engine in WebAssembly.
- R3 Reference check: the Ruby engine renders the same cases in CI, and any difference fails the job.
- R4 A misspelled name in test data can be made an error, at any depth of `{% render %}`.
- R5 The choice, the figures and the engine's state of maintenance are recorded in the decisions log.

## Acceptance criteria
- [ ] A1 Same yardstick (R1): the scoring script first gives the Ruby engine about its known 98.9%, then scores `lsf-liquid`. Shown by: both results with their commits.
- [ ] A2 Every miss is sorted (R2): wrong output, an error, or a doubtful spec, with a one-line reason. Shown by: the list.
- [ ] A3 Differences a theme author meets (R2): whole-number division, rounding, comparing text with numbers, `render ... for`, printed ranges and white space match the Ruby engine. Shown by: tests.
- [ ] A4 Reference job (R3): a case changed on purpose fails it. Shown by: the run.
- [ ] A5 Strictness (R4): `level.titel` inside a snippet rendered by a snippet gives an error with a line number. Shown by: a test.
- [ ] A6 Recorded (R5): the decisions log names the engine, its version, both scores and the date of its last release. Shown by: the entry.

## Out of scope
- Writing an engine.
- Shopify's own filters and objects: the next item.

## Decisions
- P1 The 98% comes from the user's first plan: Shopify's own engine gets 98.9% on these specs, so 98 means as good as the real one within a few cases.
- P2 If Shopify has released its own local renderer by then, score that first. It wins if it can be called from a program and its licence allows it.
- P3 An engine with one author is acceptable if its licence allows a copy and it's pinned. The Ruby engine in CI is what makes a later replacement safe.

## Open decisions
None.

## Boundaries
- Starts only after the gate before stage 6.
- An earlier session's permission check blocked running `lsf-liquid`, which is someone else's code. Ask the user before building and running it, and say what it is. If they say no, use the Ruby engine and skip R1.
- Run both engines without network access.

## Checks
- The project's check command passes, and the reference job is green.

## Steps
1. Check the gate, Shopify's renderer and the user's answer on running `lsf-liquid` (P2).
2. The scoring script, tried on the Ruby engine first (A1).
3. Score, sort the misses and decide (R1, R2, R5, A2, A3).
4. The reference job and strict names (R3, R4, A4, A5), then the record (A6).

## Progress
Not started.

## Review
Not reviewed.

## References
- `research/corpus/engine.md`, and `conf.mjs`, `fair.mjs`, `proof.mjs` and `kit.rb` in `research/prototype/`.
- The Ruby engine's strict mode has two traps, both described there: it's off inside `{% render %}`, and it raises too early on shared names.
- `lsf-liquid` 0.5.0 asks for Rust 1.97 or later.

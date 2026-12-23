# Baseline (roadmap 5)

Status: in review
Repository: themegate · Branch: `feature/findings-baseline` from `main`
Verified against: the comparison of seven tools in the naming and release research, 2026-12-23
Specs: findings.md (FN16 to FN22, FN30)
Integrate: automatically, once the checks and review pass

## Goal
A theme with 50 old warnings can start using the tool today, and a developer or coding agent sees only what they just caused. It fails if a new mistake can hide behind an old one, or if editing one part of a file brings back findings from another.

## Requirements
- R1 Using it: when `.themegate-baseline.json` exists, `gate check` leaves out the findings it holds, from Shopify's rules and ours, and the exit code counts only the new ones.
- R2 Matching as FN18 to FN21.
- R3 `gate baseline write` creates the file from the current findings, or brings it up to date by dropping entries that no longer match. If that would accept new findings, it stops and lists them, and goes on only with `--accept-new`.
- R5 `gate check --no-baseline` shows everything.
- R6 No baseline from a run that didn't finish: `write` ends with code 2 and leaves the file as it was.
- R7 Broken file: an unreadable baseline, or one from a newer format, gives code 2 and says how to recreate it. It's never treated as empty.
- R8 Fingerprints appear in the JSON output (FN16).

## Acceptance criteria
- [x] A1 Clean start (R1, R3): after `write` on Horizon, `check` prints no findings and gives 0, and the summary says how many were left out. Shown by: a test on the reference theme.
- [x] A2 Moved code (R2): 20 lines added at the top of a file with accepted findings bring nothing back. Shown by: a test.
- [x] A3 Edited line (R2): changing the flagged line itself brings its finding back; changing only its indentation doesn't. Shown by: tests.
- [x] A4 A second copy (R2): duplicating a line with an accepted finding prints both, marked ambiguous, with code 1. Shown by: a test.
- [x] A5 Fixed one, added another (R2): fixing an accepted finding and adding a different one in the same file and check reports the new one. Shown by: a test.
- [x] A6 Old entries (R3): a fixed finding is counted as stale, `check` still gives 0, and `write` removes only that entry. Shown by: a test.
- [x] A12 Two mistakes on one line (R2): with one accepted, fixing it and adding a different one on the same line reports the new one. Shown by: a test.
- [x] A7 Accepting is explicit (R3): `write` over an existing file with one new finding changes nothing and names it; with `--accept-new` it's added. Shown by: a test.
- [x] A8 Unfinished run and broken file (R6, R7): both cases, with the file's content unchanged. Shown by: tests.
- [x] A9 Merges (FN17): two branches that each add an entry in different files merge without a conflict. Shown by: doing it once in a temporary repository.
- [x] A10 Shopify leaves it alone: `shopify theme push`'s own file rules don't include the file. Shown by: the line in Shopify's CLI source that decides it, cited in Progress. No push is made.
- [x] A11 Seeing everything (R5, R8): `--no-baseline` gives the same findings as before the file existed, and the JSON gives each finding a fingerprint that stays the same after its line moves. Shown by: tests.

## Out of scope
- Silencing by comment, which Theme Check already has.
- Finding out when each finding appeared, or comparing with a Git commit.
- A baseline per section of a theme.

## Decisions
D14 from the decisions log.
- P1 The file name starts with a dot and sits beside `.theme-check.yml`, because a Shopify theme's own folders may hold only theme files.
- P2 When two versions of the same line are ambiguous, both are printed. The other tools show the last ones by position and can name the wrong one.

## Open decisions
None.

## Boundaries
Only the baseline file is ever written, and only by `gate baseline write`.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Fingerprints and matching, tried on edited copies of the small themes (R2, R8, A2 to A5, A12).
2. The file: reading, writing and its errors (R3, R6, R7, A6 to A9).
3. `check` with and without it, on the reference themes (R1, R5, A1, A10, A11).
4. A page in the documentation on starting with an existing theme and on using it with a coding agent, including the advice not to let the agent run `write --accept-new`.

## Progress
All steps are built.

- A1, A2: `tests/baseline.rs` accepts all findings of Horizon and Dawn, then adds 20 lines at the top of every Liquid file. Nothing comes back. The same on a copy of the private theme, by hand.
- A3 to A8, A12: `tests/baseline.rs`, on small themes. Each broken file is compared byte for byte afterwards.
- A9: done in a temporary repository. One branch accepted a finding in `b.liquid`, the other in `d.liquid` and `z.liquid`, with `a`, `c`, `e` and `g` accepted before. Git merged them without a conflict, and `gate check` was clean on the result.
- A10: `shopify theme push` 5.2.4 lists what it uploads in `dist/chunk-LTAM4X3U.js`, line 99: `fs=["AGENTS.md","DESIGN.md","assets/**/*.*","config/**/*.json",...]`, used as `D(fs,{cwd:e,deep:3,...})`. Every pattern names a file or starts with one of the theme's folders, so a file with another name in the root never matches.
- A11: `tests/baseline.rs`, and `tests/output.rs` for the examples in the documentation.
- Time and memory with a baseline: Horizon 0.55 to 0.59 s and 88 MB, Dawn 0.33 s and 78 MB, the private theme 0.8 to 1.2 s and 96 MB on a busy machine (0.6 s without). The parity script shows no differences on the three.

Where the specs didn't hold, corrected there:
- FN18 as written brought back `LiquidComplexity`, whose message names a line, and findings about a whole file, which mark line 1.
- FN17 said the theme's root and P1 beside `.theme-check.yml`. With `root: ./dist` those are two folders. It's P1's now, because a build can empty the other one and Git often ignores it.
- An accepted syntax error would have hidden every later mistake in its file, so such a finding is never accepted (FN30). The cost: a theme with a file that Shopify's parser can't read doesn't get to code 0 by a baseline alone. The file has to be fixed or ignored in the config.

Calls made by the implementer:
- `staleBaseline` is `null` in an unfinished run, since what wasn't found can be in what wasn't looked at. It counts findings and not entries, so one of two alike that is fixed shows up too.
- What was accepted in a file that has a syntax error now is kept by `write`. Otherwise one bad edit, and following the advice to run `write`, would bring it all back later.
- `write` ends with code 1 when it refuses new findings and prints them as `gate check` does. The first `write` accepts everything, with no extra option, as R3 says.
- A baseline that can't be used has the code `bad-baseline`, and `gate check` lists all findings then.
- The same entry twice, as a merge can leave it, counts once. Adding them up would accept more than either branch did.
- The hash is FNV-1a, written out in six lines, because Rust's own may change between versions and a crate for it isn't worth a dependency.
- `write` is part of the check module, since modules can't use each other and it needs a whole check. The file and the comparison are in the core, for the app's baseline later.
- Writing a file safely moved from the definitions file to `src/core/project/replace_file.rs`, for both.

Known limits, the first three also in `docs/baseline.md`:
- Deleting an accepted line and adding an identical one elsewhere in the file looks the same as moving it.
- A finding comes back when a number in its message changes, such as a file's size or a section's complexity, also when the edit was somewhere else in the file.
- Two branches that add a line at the same spot in the file still conflict.
- An accepted warning stays accepted when the config makes it an error.

## Review
Not reviewed.

## References
- ESLint's suppressions count per file and rule, so fixing one and adding one hides the new one. A5 is there for that case.

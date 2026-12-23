# Baseline (roadmap 5)

Status: done, merged in 638642a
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

- A1, A2: `tests/baseline.rs` accepts all findings of Horizon, then adds 20 lines at the top of every Liquid file. Nothing comes back. By hand on copies of Horizon, Dawn and the private theme: 20 lines at a random line in every file, five times with blank lines and five times with HTML outside of tags. None of the 72, 31 and 75 accepted findings came back.
- A3 to A8, A12: `tests/baseline.rs`, on small themes. Each broken file is compared byte for byte afterwards.
- A9: done in a temporary repository. One branch accepted a finding in `b.liquid`, the other in `d.liquid` and `z.liquid`, with `a`, `c`, `e` and `g` accepted before. Git merged them without a conflict, and `gate check` was clean on the result.
- A10: `shopify theme push` 5.2.4 lists what it uploads in `dist/chunk-LTAM4X3U.js`, line 99: `fs=["AGENTS.md","DESIGN.md","assets/**/*.*","config/**/*.json",...]`, used as `D(fs,{cwd:e,deep:3,...})`. Every pattern names a file or starts with one of the theme's folders, so a file with another name in the root never matches.
- A11: `tests/baseline.rs`, and `tests/output.rs` for the examples in the documentation.
- Time and memory with a baseline: Horizon 0.55 to 0.59 s and 88 MB, Dawn 0.33 s and 78 MB, the private theme 0.8 to 1.2 s and 96 MB on a busy machine (0.6 s without). The parity script shows no differences on the three.

Where the specs didn't hold, corrected there:
- FN18 and D14 hashed the first marked line only. A new `<img` hid behind a fixed one when both began on a bare `<img` line. All marked lines count now, and for a lone bracket the next two lines with a word.
- FN18 also brought back findings after an edit somewhere else, for six rules that mark code which isn't the mistake. Those go by their message.
- FN17 said the theme's root and P1 beside `.theme-check.yml`. With `root: ./dist` those are two folders. It's P1's now, because a build can empty the other one and Git often ignores it.
- An accepted syntax error would have hidden every later mistake in its file, so such a finding is never accepted (FN30). The cost: a theme with a file that Shopify's parser can't read doesn't get to code 0 by a baseline alone. The file has to be fixed or ignored in the config.

Calls made by the implementer:
- `staleBaseline` is `null` in an unfinished run, since what wasn't found can be in what wasn't looked at. It counts findings and not entries, so one of two alike that is fixed shows up too.
- While a checked file can't be parsed, `write` keeps every old entry and `staleBaseline` is `null`, because such a file also hides findings in files that use it. gate parses the files a second time to find out, only when accepted findings weren't found.
- An accepted syntax finding is named under `unreadCode` when it can have left something unchecked (FN6).
- A baseline that is a link stays one. A link to a missing file ends with code 2, since it isn't known what was accepted.
- `write` ends with code 1 when it refuses new findings and prints them as `gate check` does. The first `write` accepts everything, with no extra option, as R3 says.
- A baseline that can't be used has the code `bad-baseline`, and `gate check` lists all findings then.
- The same entry twice, as a merge can leave it, counts once. Adding them up would accept more than either branch did.
- The hash is FNV-1a, written out in six lines, because Rust's own may change between versions and a crate for it isn't worth a dependency.
- `write` is part of the check module, since modules can't use each other and it needs a whole check. The file and the comparison are in the core, for the app's baseline later.
- Writing a file safely moved from the definitions file to `src/core/project/replace_file.rs`, for both.

Known limits, also in `docs/baseline.md`:
- Deleting accepted code and adding an identical piece elsewhere in the file looks the same as moving it.
- A finding comes back when a number in its message changes, such as a file's size or a section's complexity, also when the edit was somewhere else in the file.
- It also comes back after an edit anywhere in what the rule marks. Some mark a lot: a whole `{% if %}` or `{% for %}` up to its end tag (`LiquidSyntaxError`), a whole `<script>` with its code (`ParserBlockingScript`), a whole `block_order` (`SchemaPresetsBlockOrder`), a preset's block (`SchemaPresetsStaticBlocks`), a `{% doc %}` in the wrong place (`UnsupportedDocTag`). Their messages can't tell two mistakes apart, so the code has to count. None of them occurs in the three themes, where the longest mark is two lines, of one `UnusedDocParam` each in Horizon and the private theme.
- With a file that stays broken, entries are never taken out. A broken file that the config ignores isn't looked at, so what it hides in other files counts as gone.
- Two branches that add a line at the same spot in the file still conflict.
- An accepted warning stays accepted when the config makes it an error.

## Review
Reviewed on 6856703 by a reviewer who read it, the reading part (CR7) included, and a verifier who ran it. Both found the same serious mistake: a new mistake hid behind a fixed one when the marked code had several lines. The same reviewer read the fixes again on 3745328 and found no way left to hide a mistake or lose an entry. Two limits were written down after that, and two places made easier to read.

Also fixed, each with a test:
- An edit elsewhere brought back a missing translation or a missing layout object.
- `write` dropped accepted findings that a broken file hid, in other files or with the syntax rule turned off.
- Two runs writing at the same time shared a temporary file, and one of them failed. The definitions file had the same.
- A linked baseline was replaced by a file, and a link to nothing counted as a first run.
- An accepted syntax error left unchecked reads without the place that caused them.
- Messages about a broken baseline say first what to do.

Read twice: what `Baseline::accepting` was for in the comparison, the order of steps and the sums in `write_baseline.rs`, and a field `line` that held a hash.

Not fixed, too rare: two `@param` lines with the same name (Shopify reports only the last), a byte order mark on line 1, counts near 2^64, and JSON nested thousands deep.

## References
- ESLint's suppressions count per file and rule, so fixing one and adding one hides the new one. A5 is there for that case.

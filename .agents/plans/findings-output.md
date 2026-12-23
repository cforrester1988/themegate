# Output for scripts, and an honest "finished" (roadmap 4)

Status: in review
Repository: themegate · Branch: `feature/findings-output` from `main`
Verified against: the source of `theme-check` 0.2.0, read but not run, 2026-12-23
Specs: findings.md (FN5 to FN16), architecture.md (Shopify's crates)
Integrate: automatically, once the checks and review pass

## Goal
A script, a CI job or a coding agent can read the result and know whether to believe it. The failure to avoid is a run that couldn't do its job and still looks clean.

## Requirements
- R1 JSON and GitHub output as FN12 to FN15, with `--format text|json|github`.
- R2 Finished signal as FN5 to FN7 and exit code 2 as FN9, in every format.
- R3 Files that were skipped: Shopify's library leaves out a file it can't read without saying so. `gate` compares its own list with the library's and reports what's missing. Today a theme file without read permission is left out and the run ends with code 0.
- R4 No object list: when there's no saved copy and none can be downloaded, the run isn't finished. The problem says to run once with a network, and Shopify's findings aren't printed, since they'd be mostly wrong. A missing `curl` counts as no network.
- R5 With a saved copy and no network, the run works as usual.
- R6 The JSON format is documented in the repository, with one example per exit code, and so is the known limit in P2.

## Acceptance criteria
- [x] A1 JSON shape (R1, FN12): the output for a clean run, one with findings and one that fails on a wrong option each parse as one object with the spec's fields, with nothing else on standard output. Shown by: tests.
- [ ] A2 GitHub escaping (R1): a message with `%`, a line break, `:` and `,` shows up whole on GitHub. Shown by: a test, and one real annotation in a CI run of this repository.
- [x] A3 A check that fails (R2): with one of our checks made to fail, the code is 2, `finished` is false, the check is named, and the other findings are still there. Shown by: a test.
- [x] A4 An unreadable file (R3): a theme file without read permission gives code 2 and its name. Shown by: a test, skipped when run as root.
- [x] A5 No network, saved copy (R5): the same findings as with a network. Shown by: a run with the network cut off (`unshare -rn`, or the closest thing available).
- [x] A6 No network, no copy, and no `curl` (R4): code 2, a problem that says what to do, and no flood of unknown filters. Shown by: runs with an empty home and cache folder.
- [x] A7 Documentation (R6): the examples are the program's own output. Shown by: a test that compares them.

## Out of scope
- An offline option and a list shipped with the program (D15).
- SARIF, JUnit and watching files for changes.
- The baseline fields (next item).
- Seeing failures inside Shopify's rules, which its library doesn't allow (FN7).

## Decisions
D11, D15, D25 from the decisions log.
- P1 Online runs keep using the copy shared with Shopify's CLI, so both give the same findings.
- P2 Known limit: Shopify's library downloads its list with no time limit, so a server that accepts the connection and never answers would hang the run. Preventing that means managing the download ourselves, which isn't worth the code until it happens to someone.

## Open decisions
None.

## Boundaries
Tests never touch the real shared copy (`~/.cache/theme-liquid-docs-nodejs`, or `~/Library/Caches` on macOS). They set both `HOME` and `XDG_CACHE_HOME` to a test folder, because macOS ignores the second.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Try the library first with a saved copy, without one, and without a network, and once with Shopify's rules for remote file sizes turned on, since those make requests of their own. Correct the architecture spec if it differs from what was read (R4, R5, A5, A6).
2. The finished signal and the skipped files (R2, R3, A3, A4).
3. JSON, GitHub output and their documentation (R1, R6, A1, A2, A7).

## Progress
All steps are built. A2 is half open: a run in CI has to show one real annotation.

- A1: `tests/output.rs`, and `src/main.rs` for the format that wrong options ask for.
- A2: the test in `src/core/report/github.rs`. For the real one, the workflow has a step "Show an annotation" that runs on a push to `main`, on Linux only, and gives a warning, so the job stays green. On the run's summary page there has to be one warning titled `UndefinedSetting`, in `annotation theme/templates/page, 100%.liquid` from line 2, with the text ``The theme setting `50% off: a, b``, a line break, and ``second line` isn't defined in config/settings_schema.json.`` The step has two commits of its own, to be reverted after a look at it.
- A3: the test in `src/check/runner.rs`.
- A4: `tests/unfinished.rs`, for Liquid, JSON and whole folders, and each is named once. A locked folder is left out only when the config ignores every file that could be in it.
- A5: Horizon with `unshare -rn` and a saved copy gave the same output, byte for byte, as with the network. `tests/unfinished.rs` does the same on a small theme.
- A6: `unshare -rn` with an empty home gave code 2 on Horizon and none of Shopify's findings, where it gave 5,296 findings and code 1 before. The same without `curl`, also as a test.
- A7: `tests/output.rs` compares the examples in `docs/output.md` with what gate prints.
- Time with JSON output: Horizon 0.67 to 0.88 s and 88 MB, Dawn 0.43 to 0.48 s and 78 MB, the private theme 0.78 to 0.87 s and 95 MB. The parity script shows no differences on the three.

What step 1 showed, beyond what was read:
- The library tells its log function what it loaded, so gate reads that instead of loading the list a second time.
- A saved copy with a broken file is never repaired. With a broken `filters.json` Horizon got about 2,000 false findings, also with a network. That counts as no list now, and the message says which folder to remove.
- The rules for the size of remote files find nothing without a network, and nothing tells. It's in the documentation as a known limit.

Calls made by the implementer:
- A file or folder that can't be read is one problem with one message, whoever needed it. For a Liquid file, our checks still don't run at all, which the documentation says.
- gate looks for unread files in the same places as the library, so also outside the theme's own folders. Ignored files don't count, except Liquid files that our own checks need.
- Two additions to the JSON: `customChecksSkipped`, because only standard error told that custom checks weren't run, and `unreadCode` under `unchecked`, for the tag that the text output names. Both are in the spec now.
- `source` is `shopify` or `gate`. The codes of problems are in `docs/output.md`.
- `toolVersion` is the version without the commit, so the examples in the documentation stay the same between releases.
- The JSON is spread over lines, so people can read it too.
- GitHub gets absolute paths, which its runner turns into paths from the repository's root. Without that, a theme in a subfolder would have annotations on files that don't exist. The columns are left out for a place of several lines, because GitHub ignores them there.
- With `--format github` nothing is printed when there's nothing to report. The unchecked counts are only in the text and the JSON.
- `serde_json` has its `preserve_order` option named in `Cargo.toml`. Shopify's library turned it on already, so nothing new is built.

- A section or block that has the word `schema` in it and that the parser can't read at all counts as one with a broken schema, because nobody can tell what's in it. The cost is code 2 instead of a finished run when the schema is fine, and only when the theme turned Shopify's syntax rules off.
- gate works out the folder of the saved list by itself, since the library's log doesn't name it when nothing was loaded.
- A theme's folder that may not be read has the code `unreadable-file` and the path `.`.
- Problems with the config have no path, because the config isn't always in the theme's root.

Known limits: those in `docs/output.md`. Also:
- When Shopify's syntax rules are turned off, a single tag that the parser left as text isn't named, only a syntax error that stops the whole file.
- A syntax error that no finding mentions is named only when our check left something unchecked, as for the other tags.

## Review
Reviewed on b19be93 by a reviewer who read it, the reading part (CR7) included, and a verifier who ran it. The same reviewer read the fixes again on d5f7b7d and found no wrong code or `finished` left, only small corrections to the documentation and three places to read more easily, made after that.

Runs that looked clean and weren't, fixed:
- A locked folder counted as ignored when a pattern matched its name but none of its files, such as `vendor`.
- With Shopify's syntax rule turned off or ignoring the file, a section with a syntax error and a broken schema gave code 0 without a word. Whether the error is reported is now looked up in the findings.

Advice that didn't help, fixed: a list that can't be saved, a saved copy with only its version left, a locked theme called no theme, and the library's messages about a config.

Also fixed: `problems` has a `path`, the documentation says what GitHub leaves out and has examples for a script and a workflow, and linked and half-locked folders have tests. Read twice: `find_problem`, the part about folders in `unread_files.rs`, `requested_format`, and code that nobody could read had three names. It's `unread_code` everywhere now, and `unread_code.rs` is `effects.rs`.

## References
- With neither a saved copy nor a network, version 0.2.0 looks in a `data` folder beside the program, then goes on with an empty list and reports success.

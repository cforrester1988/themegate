# Output for scripts, and an honest "finished" (roadmap 4)

Status: ready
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
- [ ] A1 JSON shape (R1, FN12): the output for a clean run, one with findings and one that fails on a wrong option each parse as one object with the spec's fields, with nothing else on standard output. Shown by: tests.
- [ ] A2 GitHub escaping (R1): a message with `%`, a line break, `:` and `,` shows up whole on GitHub. Shown by: a test, and one real annotation in a CI run of this repository.
- [ ] A3 A check that fails (R2): with one of our checks made to fail, the code is 2, `finished` is false, the check is named, and the other findings are still there. Shown by: a test.
- [ ] A4 An unreadable file (R3): a theme file without read permission gives code 2 and its name. Shown by: a test, skipped when run as root.
- [ ] A5 No network, saved copy (R5): the same findings as with a network. Shown by: a run with the network cut off (`unshare -rn`, or the closest thing available).
- [ ] A6 No network, no copy, and no `curl` (R4): code 2, a problem that says what to do, and no flood of unknown filters. Shown by: runs with an empty home and cache folder.
- [ ] A7 Documentation (R6): the examples are the program's own output. Shown by: a test that compares them.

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
Not started.

## Review
Not reviewed.

## References
- With neither a saved copy nor a network, version 0.2.0 looks in a `data` folder beside the program, then goes on with an empty list and reports success.

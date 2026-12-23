# Shopify's checks (roadmap 2)

Status: ready
Repository: themegate · Branch: `feature/shopify-checks` from `main`
Verified against: `theme-check` 0.2.0 from crates.io and Shopify CLI 5.2.4, 2026-12-23
Specs: findings.md (FN1 to FN4, FN9 to FN11, FN14, FN23), architecture.md (reference themes, parity)
Integrate: automatically, once the checks and review pass

## Goal
`gate check` replaces `shopify theme check` for a theme developer: the same findings, about ten times sooner. If one finding differs from Shopify's without a known reason, people can't trust it, however fast it is.

## Requirements
- R1 Command: `gate check [path]` checks the theme at the path, or in the current folder, with Shopify's rules and the theme's own `.theme-check.yml`.
- R2 Same findings: file, position, check, severity and message match Shopify's CLI on the reference themes.
- R3 Text output as FN11, sorted as FN4, with positions as FN3.
- R4 Exit codes 0, 1 and 2 as the findings spec says, with `--fail-level`.
- R5 Not a theme: a folder without a theme's layout ends with code 2 and says what was looked for. An app project says that apps aren't supported yet.
- R6 Broken config: an unreadable `.theme-check.yml` ends with code 2 and names the file and the reason. A `require` entry gives a warning that custom JavaScript checks aren't run.
- R7 Reference themes: one script downloads Horizon and Dawn at the commits in the overview, and the fixed object list, into an ignored folder, and does nothing if they're already there.
- R8 Parity script: runs Shopify's CLI and `gate` on a given theme and prints only the differences.
- R10 CI runs the recorded findings of Horizon and Dawn with the fixed object list, as the architecture spec describes.
- R9 Crash: a panic inside Shopify's library ends with code 2 and a plain message, not a stack trace.

## Acceptance criteria
- [ ] A1 Parity (R1, R2, R8): no differences on Horizon, Dawn and the private theme with the same CLI, object list and config. Shown by: the parity script's output for each. A difference caused by the crate being older than the CLI may stay if it's listed with its upstream changelog entry.
- [ ] A2 Parity can fail (R8): changing one line in the output makes the script report it. Shown by: trying it once.
- [ ] A3 Accents and emoji (R3): a finding after `é` and after an emoji on the same line has the column VS Code shows. Shown by: a test.
- [ ] A4 Exit codes (R4): a clean theme gives 0; one with only warnings gives 0, and 1 with `--fail-level warning`; one with an error gives 1. Shown by: tests.
- [ ] A5 Wrong places (R5): an empty folder, a missing path and an app project each give code 2 and their own message. Shown by: tests.
- [ ] A6 Config cases (R6): no file, a file with `extends` and `ignore`, invalid YAML, and one with `require`. Shown by: tests.
- [ ] A7 Crash (R9): a panic forced inside the call gives code 2. Shown by: a test.
- [ ] A8 Speed: Horizon and the private theme stay within the overview's limits, after one run to fill the object list. Shown by: three timed runs each, with memory.
- [ ] A9 Nothing written (R1): checking a theme leaves it unchanged. Shown by: `git status` on the reference themes after a run.
- [ ] A11 CI and the fixed list (R10): the job passes, and Shopify's real shared copy is unchanged after the same test on a developer's machine. Shown by: the run, and the folder's content before and after.
- [ ] A10 Download script (R7): a second run downloads nothing, a different commit in the folder is an error, and Git ignores the folder. Shown by: running it twice, once with a changed checkout.

## Out of scope
- Our own checks, JSON, GitHub output, runs without a network and the baseline: the next three items.
- Applying fixes. Shopify's library can write them, but that isn't asked for yet.
- Windows (D16).

## Decisions
D10, D11, D13, D21 from the decisions log.
- P1 Shopify's rules run through `check`, not `Checker`: only `check` reads the theme's config. With `Checker`, Dawn gave 35,037 findings instead of 27.
- P2 The parity script needs Shopify's CLI, so it isn't part of CI. CI compares with recorded findings instead.
- P3 The recorded findings for Horizon and Dawn hold check, file, position and message only, no theme code, because of the themes' licences.

## Open decisions
None.

## Boundaries
The private theme is read-only, by the path in `.agents/local.md`. Its results stay out of tracked files: give only counts and "no differences". Set `SHOPIFY_CLI_NO_ANALYTICS=1` when running Shopify's CLI.

## Checks
- The project's check command passes.
- The parity script shows no unexplained differences on the three themes.

## Steps
1. The adapter calls Shopify's rules and turns their findings into ours, with positions converted (R1 to R3, A3).
2. Finding the theme, config errors, exit codes and crashes (R4 to R6, R9, A4 to A7).
3. The download script, recorded findings, the parity script and the timings (R2, R7, R8, R10, A1, A2, A8 to A11).

## Progress
Not started.

## Review
Not reviewed.

## References
- `research/prototype/native-check/main.rs` calls the same library.
- Shopify's CLI prints `{valid, issues, errorCount, warningCount, infoCount}` with absolute paths in `filePath`. Compare its row and column numbers on a known line before trusting the script's conversion.

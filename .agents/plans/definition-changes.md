# Definition changes (roadmap 22)

Status: ready
Repository: themegate · Branch: `feature/definition-changes` from `main`
Verified against: the plans it builds on, 2026-12-23
Specs: checks.md (DF1 to DF6), findings.md (exit codes)
Integrate: automatically, once the checks and review pass

## Goal
Two things break a working theme without a line of it changing: releasing to a store that lacks a definition, and an app that renames a field. Both are caught before they ship, on the side that causes them.

## Requirements
- R1 `gate definitions compare <old> <new>` lists what was removed, changed type, lost a choice or points to another metaobject. Additions are listed apart and never fail.
- R2 `--used-by <folder>` keeps only differences that the theme in that folder reads, with each file and line. Reads that can't be decided are counted.
- R3 Before a release: `gate check --definitions <file>` checks against another store's file, once, without a config change.
- R4 In an app's tests: `--used-by` also takes a list made by `gate definitions used`, so an app can test its contract without a copy of the theme.
- R6 For a public repository: `--used` on `pull` and `import` keeps only the names the project's code reads, and marks the file as reduced. Names in reads that can't be decided are listed, so they can be kept by hand.
- R5 Exit codes: 0 for nothing that breaks, 1 for something, 2 for not finished. The same JSON output as the other commands.

## Acceptance criteria
- [ ] A1 Each kind of change (R1, R5), and two equal files. Shown by: tests.
- [ ] A2 Used (R2, R4): the folder and the list give the same answer, and a list older than its format or for another version isn't accepted. Shown by: tests.
- [ ] A3 Another store (R3): a definition present in one file and missing from the other is reported only with the second. Shown by: a test.
- [ ] A5 Reducing (R6): the reduced file gives the same findings as the full one on the same code, and an undecided read is listed. Shown by: tests.
- [ ] A4 A reduced or partly read file (DF4) gives code 2 where it can't answer. Shown by: tests.

## Out of scope
- Changing a store to match.
- Running this inside another project: each project adds the command to its own checks.

## Decisions
D28 to D30 from the decisions log.

## Open decisions
None.

## Boundaries
No store is contacted: both sides are files.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Comparing two files (R1, R5, A1, A4).
2. What a theme reads, from a folder or a list, and reduced files (R2, R4, R6, A2, A5).
3. The option on `gate check` (R3, A3).

## Progress
Not started.

## Review
Not reviewed.

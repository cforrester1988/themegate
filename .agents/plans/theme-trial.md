# A month of real use (roadmap 6)

Status: running since 2026-12-23, ends 2027-01-22 at the earliest
Changes: nothing in this repository except this plan. The program is installed on the user's machine and run on the private theme.
Verified against: the private theme as described in `.agents/local.md`, 2026-12-23
Specs: none
Integrate: after the user's review; there is no branch

## Goal
Find out whether the tool earns its place in daily theme work, before anyone else is asked to use it. Speed alone isn't enough for a public release: it has to catch something Theme Check misses.

## Requirements
- R1 Easy to run: `gate` is on the user's path, built from `main`, with one command to update it.
- R2 Starting point: a run on the private theme on the first day, with each of our findings confirmed by hand.
- R3 Log: one line per finding of ours that mattered or was wrong, in `.agents/trial.md`, which Git ignores: date, what it said, whether it was right, whether Theme Check said it too, and what the user did.
- R4 Length: 30 days from the first run, and at least 10 days on which theme code was changed. If there were fewer, it goes on until there are.
- R5 Judgement: at the end the user gets the figures and a recommendation, and decides.

## Acceptance criteria
- [ ] A1 Installed (R1): in a new terminal, `gate --version` prints the version and commit. Shown by: the user's terminal, or a fresh login shell.
- [x] A2 First run (R2): every known undefined setting is reported, and none that exists. Shown by: the log's first entries.
- [x] A3 The theme isn't changed (R2): its Git status is the same before and after. Shown by: both outputs.
- [ ] A4 Judged (R5): right, wrong and missed counts, against the three outcomes below. Shown by: the user's decision, recorded in the decisions log without private names.
- [ ] A5 Enough use (R3, R4): the log covers 30 days with at least 10 on which theme code changed. Shown by: its dates, and the private theme's commit dates.

## Out of scope
- Adding the tool to the private theme's own checks, hooks or CI. If the user wants that, it's a plan in that repository.
- Checks from later stages, unless the user turns them on. Their findings are logged separately.

## Decisions
D5, D20 from the decisions log.
- P1 Outcomes. Go on to the release: at least one right finding in code written or changed during the trial, that Theme Check missed, and no wrong one still unfixed. Go on, but fix first: right findings and wrong ones. Keep it private: nothing caught. The mistake found on 2026-12-23 shows the check works, but it doesn't count as one caught during the trial.
- P2 The trial runs without a baseline, since the file would sit in the private theme. If the old findings get in the way, adding one there is the user's choice, as a change in that repository.

## Open decisions
None.

## Boundaries
The private theme stays read-only for this project. The program goes in Cargo's own folder in the user's home.

## Checks
- The log has an entry for the first run, and its totals add up.

## Steps
1. Install it, do the first run and look up every finding (R1, R2, A1 to A3).
2. Tell the user how to run and update it, where the log is, and the end date.
3. Whenever a session touches either project, add what happened to the log (R3, R4, A5). Fix a wrong report on its own `fix/` branch within the week.
4. At the end, count, recommend and ask (R5, A4).

## Progress
Installed from `main` at b23ca85 with `cargo install --path . --locked`, run in the repository's folder. The same command updates it. The first run on 2026-12-23 gave 23 findings of ours, all right, and changed nothing in the theme. A1 waits for Cargo's folder to be on the user's path, a change to a shell setting that only the user makes.

## Review
Not applicable.

## References
None.

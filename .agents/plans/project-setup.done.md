# Project setup (roadmap 1)

Status: done
Repository: themegate · Branch: `chore/project-setup` from `main`
Verified against: the folder as it was on 2026-12-23: `plan.md`, `research/` and `.agents/`, no Git, no Rust on the machine
Specs: architecture.md
Integrate: automatically, once the checks and review pass

## Goal
A repository where the next session can write code straight away: the planning files are committed, `gate --version` runs, and CI checks every push. It fails if anything private gets into the history, since that history is meant to become public.

## Requirements
- R1 Private files stay out: the ignore rules exist before the first commit and cover `.agents/local.md`, `.agents/trial.md`, `run.md`, `research/scratch/`, downloaded themes, build output and `.claude/worktrees/`.
- R2 First commit: `main` starts with the planning files and research as they are, so later changes show against them. If the search for private words finds one, stop and reword that place first.
- R3 Toolchain: Rust is installed for the user with rustup, and the repository pins one exact stable version with `rustfmt` and `clippy`.
- R4 Program: one crate that builds a program called `gate`. `gate --version` prints `themegate`, the version and, when built from a Git checkout, the short commit. `gate` alone prints help. An unknown option ends with code 2.
- R5 Layout: the folders and the two dependency rules of the architecture spec (AR1, AR2) exist, with a test that enforces them.
- R6 Checks: one documented command runs formatting, lints, tests, dependency licences and advisories, and a search for private words. The search covers the files and the whole history, commit messages included, and has to pass before every push.
- R7 CI: the same checks run on Linux for every push and on macOS for `main`, with read-only permissions and actions pinned to full commit hashes.
- R11 Code rules: the linter settings and the search that enforce CR2, CR4 and CR5 of the architecture spec are on from the first commit of code.
- R8 Instructions: `AGENTS.md` holds the facts an agent needs here, the code rules included, `CLAUDE.md` points to it, and `README.md` says in a few lines what this is and that it isn't affiliated with Shopify.
- R9 Remote: a private GitHub repository named `themegate` under `cforrester1988`, with `main` pushed.
- R10 Licence: `LICENSE` is MIT (the AGPL since 2026-12-24, D7), and `THIRD-PARTY-NOTICES` exists for code ported later.

## Acceptance criteria
- [x] A1 Clean history (R1): no private word from `.agents/local.md` occurs in any commit, and the first commit doesn't contain `research/scratch` or `local.md`. Shown by: the private-word search over `git log -p --all`, and `git ls-tree -r --name-only` of the first commit.
- [x] A2 Private-word search works (R6): it fails when a listed word is put in a tracked file, in a commit that a later one undoes, or in a commit message, and says it was skipped, without failing, where `.agents/local.md` doesn't exist, as in CI. Shown by: trying both.
- [x] A3 Command (R4): the three cases print what's described, with codes 0, 0 and 2. Shown by: tests.
- [x] A4 Boundaries hold (R5): naming `theme_check` outside the adapter, or one module inside another, fails the test. Shown by: trying each once and undoing it.
- [x] A5 Fresh clone (R3, R6): the check command passes in a new clone with only rustup and `cargo-deny` installed. Shown by: running it in a temporary clone.
- [x] A6 CI (R7): the Linux job passes on the branch, and the macOS job on `main` after the merge. Shown by: the run links.
- [x] A7 Right account (R9): the repository belongs to `cforrester1988`, is private, and every commit is signed with the personal key. Shown by: `gh repo view` and `git log --format='%G? %ae %s'`.
- [x] A9 Code rules (R11): an `unwrap`, a macro of our own and a function of 101 lines each fail the check command outside tests. Shown by: trying each once.
- [x] A8 Files in place (R2, R8, R10): the first commit holds the plans and research, unchanged but for any private word that was reworded, `AGENTS.md` covers every point under References, and the licence, notices and README exist. Shown by: reading them against the list.

## Out of scope
- Any use of Shopify's crates, which comes next.
- Publishing, reserving names, or a website.
- Removing or rewriting `plan.md` and the research.

## Decisions
D1, D3, D6, D7, D8, D10, D20, D26 from the decisions log.
- P1 Research is committed except `scratch/`: it's the evidence the plans cite. The raw 30 MB of issue data can be downloaded again.
- P2 macOS only on `main`: a private repository's free CI minutes are counted ten times over on macOS.
- P3 Dependabot proposes updates for everything but Shopify's crates, which are ignored there and updated by hand.
- P4 `cargo-deny` alone covers advisories and licences, so no second audit tool.

## Open decisions
None.

## Boundaries
- The user approved installing Rust with rustup in their home folder, creating this private repository, and pushing. Nothing else on the machine changes, the shell's start-up files included: let rustup skip editing them and tell the user the one line to add.
- Use the GitHub account as `.agents/local.md` describes. Never switch the active one, and never print a token.
- The machine has 8 GB of memory and `/tmp` is small. Build in the repository's own `target` folder, one build at a time.

## Checks
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo deny check` and the private-word search all pass, through the one documented command.

## Steps
1. Write the ignore rules, start the repository on `main`, search what's staged for private words, and commit the planning files and research (R1, R2, A1).
2. On the branch: install Rust, pin it, and create the crate with its folders, command and boundary test (R3 to R5, R11, A3, A4, A9).
3. Add the check command, the licence rules, the private-word search and the licence files (R6, R10, A2).
4. Write `AGENTS.md`, `CLAUDE.md` and `README.md` (R8, A5, A8).
5. Create the private remote, push `main` and the branch, add CI and get it green (R7, R9, A6, A7).

## Progress
Done and merged into `main` as 65796e3 on 2026-12-23. The checks passed on that tree on this machine, and in CI on [the branch](https://github.com/cforrester1988/themegate/actions/runs/51396698569) (Linux) and on [`main`](https://github.com/cforrester1988/themegate/actions/runs/51396888187) (Linux and macOS). GitHub shows every commit as verified.

- The check command is `python3 scripts/check.py`. The bans on macros and on forbidden paths are one test, `tests/source_rules.rs`.
- `cargo-deny` is the project's own prebuilt release, checked against its published checksum, in `~/.cargo/bin`.
- The word search reads the list from the main checkout, so it also works in a worktree. It covers names of files, branches and tags, and commit authors too.
- Dependabot also proposes new Rust versions, since the toolchain is pinned.
- The empty modules exist as one-line files, so the folders of the architecture spec are there from the start.

## Review
One round on e22b4e6, 2026-12-23: a reviewer who read it, the reading part (CR7) included, and a verifier who ran it. No blocker, and nothing private in the history. A1 to A5, A8 and A9 passed, and the Linux job of A6. For A9, the linter counts the lines inside the braces: 101 fail and 100 pass.

Fixed, and read again by the same reviewer:
- Boundary test: `use super::*` and `use crate::*` let one module reach another. It refuses ordinary imports in unit tests, matches the start of longer names, and doesn't search `tests/`. A new module folder isn't covered until it's listed.
- Word search: a word list rewritten as bullets or with a sentence in it finds nothing and still passes. The script says it never prints a word, but a file's name can hold one.
- The check command says everything passed when the word search was skipped.
- Read twice, so they need a comment: why `build.rs` names itself, the unused parse in `src/main.rs`, the mark before each commit and the joined merge parts in `scripts/private_words.py`, and the condition in `check.yml`.

That second reading found that the new boundary test let `pub use super::check;` through. The fix is a few lines, tried on 27 lines of code that should and shouldn't pass, and not read by the reviewer again.

Left as they are:
- An import that renames a crate gets past the boundary test, because it reads text.
- The word list takes single words only, separated by commas or lines, with no comma at the end of a line. Anything else stops the search with an error.
- `git log --format='%G?'` prints `N` for every commit on this machine, because Git has no file of allowed signers. A7 is shown with such a file given to that one command.
- The word search misses a word that is staged but already gone from the file (it's found once committed), other spellings of accented letters (no word on the list has any), and compressed files.
- The check command needs a Git checkout, and `gate` prints no message when its output can't be written.
- `todo!` and `unreachable!` pass the linter, since CR4 names only `panic!`.

## References
- `AGENTS.md` should cover: what the project is, where the plans are, the check command, `main` as the integration branch, branch names (`feature/`, `fix/`, `chore/`, `docs/`), plain commit subjects in sentence case without plan IDs or attribution, signed commits, no-ff merges, the code rules and the reading part of a review (CR1 to CR7), what needs the user's yes (D4), and that `.agents/local.md` is private.
- Release notes from the naming research: Rust 1.100.1 and cargo-deny 0.22.3 were current on 2026-12-23.

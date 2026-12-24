# Themegate

A command-line toolkit, in Rust, for people who build Shopify themes and apps. The project is `themegate`, the command is `gate`. The repository and its history are public, so nothing private goes into a file, a commit message or a branch name.

## Where things are
- [.agents/plans/roadmap.md](.agents/plans/roadmap.md): the order of work, one plan per item beside it. `decisions.md` there holds what's settled, `specs/` what the program promises.
- [.agents/plans/specs/architecture.md](.agents/plans/specs/architecture.md): the parts, the rules between them (AR1 to AR7) and the code rules (CR1 to CR7). Read it before writing code.
- `research/` and `plan.md`: the evidence and first reasoning behind the plans. The roadmap wins where they differ.
- `.agents/local.md`: private names, paths and account facts. Git ignores it. Never commit it or copy from it into a tracked file, a commit message or a branch name; write "the private theme" instead.

## Checks
Run this before every commit that changes code, and always before a push:

```bash
python3 scripts/check.py
```

It runs formatting, lints, tests, licences and advisories (`cargo-deny`), and a search of the files and the whole history for the words in `.agents/local.md`. It needs rustup, which installs the version pinned in `rust-toolchain.toml` by itself, and `cargo-deny`. CI runs the same command, but skips the word search because the list isn't there, so only a local run protects the history. A word that got into an unpushed commit has to be removed from that commit, not in a later one.

It first downloads the reference themes, the fixed object list and Shopify's tests for Liquid into `reference-themes/`, and prepares the Liquid engine in `liquid-engine/`, unless they're there. Before a merge that touches `src/core/shopify`, also run `python3 scripts/parity.py <theme folder>` on Horizon, Dawn and the private theme. It lists every finding where `gate` and Shopify's CLI differ.

## Code
The person who maintains this is new to Rust and works alone, so code a newcomer can follow wins over shorter, cleverer or slightly faster code.

- One job per file, stated in its first line or two (CR1).
- Short functions with plain names, in theme developers' words. None over 100 lines (CR2).
- Comments say why, not what (CR3).
- One error type, with messages a user can act on. No `unwrap`, `expect` or `panic!` outside tests, and no `unsafe` but one call (CR4).
- The plain way first: no macros of our own, no trait or generic type before it has two real users, copy a value rather than add a lifetime (CR5).
- A check is one file: a plain function from the model to findings, with its message and tests (CR6).
- Modules never use each other, the core never uses a module, and only `src/core/shopify` names Shopify's crates (AR1, AR2). To reach outside a folder, import one full path per line, such as `use crate::core::report;`, so `tests/source_rules.rs` can see it.

The lints in `Cargo.toml` and `tests/source_rules.rs` enforce part of this. An exception carries its reason: `#[allow(..., reason = "...")]`.

**Every review includes a reading part (CR7).** For each new or much-changed file, the reviewer writes in two sentences what it does, from the code alone, and names anything that had to be read twice. Those places are findings, fixed before the merge.

Helper scripts are Python 3 with the standard library only, typed, one file each. Shopify's crates are pinned to exact versions and updated by hand on their own branch.

## Git
- `main` is the integration branch. Work happens on `feature/`, `fix/`, `chore/` or `docs/` branches.
- Commit subjects are plain sentences in sentence case, without plan IDs or attribution lines. Commits are signed.
- Merge with `--no-ff`, once the checks and the review pass. Then push `main` and the branch, no need to ask.
- The remote belongs to `cforrester1988`. `.agents/local.md` says how to use that account.

## Ask the user first
Publishing a package, reserving a name, and anything on a store.

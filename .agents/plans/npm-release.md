# npm packages and the first public release (roadmap 14)

Status: ready
Repository: themegate · Branch: `chore/npm-release` from `main`
Verified against: npm's documentation on trusted and staged publishing, and how Biome and oxlint package their programs, 2026-12-23
Specs: overview.md, findings.md
Integrate: automatically for the branch, once the checks and review pass. Each public step below waits for the user's yes.

## Goal
A theme developer runs `npm install --save-dev themegate` and has a working `gate` command, on Linux or macOS, even where install scripts are blocked. The release can be repeated from CI, without a long-lived token anywhere.

## Requirements
- R1 Packages: `themegate`, a small wrapper with the commands `gate` and `themegate`, and one package per system: Linux x64 and arm64 (static), macOS x64 and arm64. The wrapper asks for them as optional dependencies. No package has an install script. The wrapper also holds `themegate/test`, the JavaScript file for tests in Vitest (D40), once [theme-tests](theme-tests.md) is done.
- R2 On a system without a package, Windows included, the command says that it isn't supported yet and suggests WSL, with code 2.
- R3 The wrapper passes on arguments, output, exit code and Ctrl+C unchanged.
- R4 Contents: each package holds both licences and the third-party notices, says where the source of exactly that version is, because the AGPL asks for it (D7), and each system package the program and the Liquid engine's three files in `liquid-engine/` beside it: `ruby.cwasm`, `library` and `made-by`.
- R5 Workflow: a version tag builds all four, tests each on its own system, and stops before publishing until a person approves.
- R6 Versions: the wrapper and the system packages always have the same version, and the wrapper asks for exactly that one.
- R7 Documentation: what it does, how to install it, its checks, its JSON format, the baseline, what it can't see, a changelog, and how to report a wrong finding. It says that it isn't affiliated with Shopify.
- R8 Version 0.1.0, with a short statement of what may still change before 1.0: findings may change in any version, the JSON format only as FN15 says.
- R9 The engine is compiled for a baseline processor of each system (`wasmtime compile --target`), not for the one of the machine that builds it. Otherwise it wouldn't load on an older computer.

## Acceptance criteria
- [ ] A1 Installed without scripts (R1): `npm ci --ignore-scripts` from the packed files, then `npx gate --version`, on all four systems, on Debian and on Alpine. If `themegate/test` is in it, a Vitest test that renders a snippet passes from the packed files too. Shown by: the CI jobs.
- [ ] A2 Wrapper (R2, R3): codes 0, 1 and 2, output into a pipe, Ctrl+C, and a faked unsupported system. Shown by: tests.
- [ ] A3 Same program (R1): the packaged one gives the recorded findings on Horizon and Dawn, and stays within the speed limits. Compare the static build's speed with an ordinary one, since its memory handling can be slower. Shown by: CI and timed runs.
- [ ] A4 Notices (R4): every dependency's licence is in the notices, including the separate notices inside the `theme-check` crate, which its own licence field doesn't mention. So are those of the engine: the `liquid` gem (MIT), Ruby and its library (BSD-2-Clause or Ruby's licence), and the `NOTICE` of the npm package `@ruby/3.3-wasm-wasi` 2.10.1, which lists what is built into Ruby, such as OpenSSL and zlib. Shown by: the generated file, and the check that fails when one is missing.
- [ ] A5 Dry run (R5, R6): the whole workflow runs for a test version and publishes nothing. Shown by: the run's link.
- [ ] A6 Nothing private (R7): the private-word search passes over every commit, branch, tag, issue and CI log, and over the packed files. Shown by: its output, just before the first package is published.
- [ ] A7 A stranger's first try (R7): someone following only the README, on a clean machine, gets findings on Horizon. Shown by: a fresh container, with each unclear point fixed.
- [ ] A8 Released: `npx themegate check` works from the registry, and the package page shows where it was built. Shown by: running it, after the user's approvals.
- [ ] A9 Version promise (R8): the README and changelog say what may change before 1.0. Shown by: reading them on the package page.
- [ ] A10 Engine on other computers (R4, R9): on all four systems, the installed package renders a snippet, on x64 also with a processor of the baseline only, such as `qemu-x86_64 -cpu` with that one. Shown by: the CI jobs.

## Out of scope
- Windows, crates.io, Homebrew, signed downloads for macOS and Windows, a website, and an editor extension.
- Announcing it. After the release, the user shows it to about five theme developers.

## Decisions
D2, D4, D7, D16, D17, D18 from the decisions log.
- P1 The packaging script is our own, not `dist`'s npm installer, because of D17. For four systems it's short.
- P2 System packages are named `@themegate/<system>-<processor>`, which needs a free npm organisation called `themegate`.
- P3 Linux builds are static, so one package works on both ordinary distributions and Alpine.

## Open decisions
None.

## Boundaries
These are the user's to do or approve, one by one, in this order:
1. The trial's outcome allows a release ([theme-trial](theme-trial.md)).
2. A trademark search for "themegate" in the Canadian, US and EU registers. Only the web was searched.
3. Create the npm organisation, with two-factor sign-in on the account.
4. Done: the GitHub repository is public since 2026-12-24.
5. Publish each package name once by hand, as an empty 0.0.1 so that 0.1.0 is free for the workflow, because npm only links a package that exists to a CI workflow. Then link each one to the workflow.
6. Approve the release in npm: system packages first, the wrapper last.

Never handle the user's npm password, codes or tokens. No long-lived token is stored in GitHub.

## Checks
- The project's check command, the reference-theme test and the parity script pass on the release commit.
- The release workflow's dry run passes.

## Steps
1. Build and test the four programs and their engine files in CI (R1, R4, R9, A3, A4, A10).
2. The packages and the wrapper, tried from local files (R1 to R3, R6, A1, A2).
3. The workflow with its approval step, as a dry run (R5, A5).
4. The documentation, tried by a newcomer (R7, R8, A7, A9). Merge the branch here.
5. The public steps, with the user (A6, A8).

## Progress
Not started.

## Review
Not reviewed.

## References
- https://docs.npmjs.com/trusted-publishers and https://docs.npmjs.com/staged-publishing/. Read them again when starting: these rules changed several times in 2026.
- A new link between a package and a workflow has to be used within two days, so do steps 5 and 6 of the Boundaries on the same day.

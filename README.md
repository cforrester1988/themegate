# Themegate

A command-line toolkit for people who build Shopify themes and apps. It runs Shopify's own theme checks quickly and adds [checks they miss](docs/checks.md), such as a setting that the Liquid reads but no schema defines.

Early days, with four commands so far. `gate check` in a theme's folder reports what `shopify theme check` does, and more, also [as JSON or as annotations on GitHub](docs/output.md). In an app's folder it checks the [theme app extensions](docs/output.md#an-app). `gate render` renders a theme's pages with an invented shop and [finds what prints an error](docs/render.md), in the whole theme or only in what uses the files you changed. `gate baseline` [accepts the findings an older theme has today](docs/baseline.md), so only new ones are shown. `gate definitions` collects a store's [metafield and metaobject definitions](docs/definitions.md) in one file for later checks. The [roadmap](.agents/plans/roadmap.md) says what comes next.

To build it, install [rustup](https://rustup.rs) and run `cargo build`. To check a change, also install [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and run `python3 scripts/check.py`.

Themegate is an independent project. It isn't affiliated with, or endorsed by, Shopify.

## Licences

Copyright (C) 2026 Christopher Forrester

The code is under the [GNU Affero General Public License, version 3](LICENSE) (`AGPL-3.0-only`). Whoever passes on a changed version, or lets people use one over a network, has to offer them its source under the same licence.

The documentation, which is every Markdown file here, is under [Creative Commons Attribution-ShareAlike 4.0](LICENSE-docs) (`CC-BY-SA-4.0`).

Code that comes from other projects keeps its own licence, listed in [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).

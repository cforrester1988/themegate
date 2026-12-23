# Research

Gathered 2026-12-23. The conclusions are in [../plan.md](../plan.md) and the plans in [../.agents/plans/](../.agents/plans/roadmap.md). Each entry gives its source, date and evidence; "inferred" and "snippet only" mark the weaker ones.

| File | What it covers |
| --- | --- |
| [corpus/types.md](corpus/types.md) | The probe behind the first module: settings and properties that don't exist |
| [corpus/engine.md](corpus/engine.md) | Liquid engines and parsers, scored on Shopify's own suite |
| [corpus/pages.md](corpus/pages.md) | What whole pages need: files, filters, objects, documentation, and what an edit touches |
| [corpus/official.md](corpus/official.md) | Shopify's direction, reference checks, licences and terms |
| [corpus/github-issues.md](corpus/github-issues.md) | 7,317 issues and discussions, grouped by complaint |
| [corpus/discussions.md](corpus/discussions.md) | Forums, Q&A sites and blogs |
| [corpus/tools.md](corpus/tools.md) | Third-party tools, alive and dead |
| [corpus/toolchains.md](corpus/toolchains.md) | How other languages and template engines got good tooling |
| [corpus/rust-modules.md](corpus/rust-modules.md) | What Shopify publishes in Rust, and which tools to call, copy or leave |
| [corpus/rust.md](corpus/rust.md) | Language choice, libraries and packaging |
| [corpus/crate-internals.md](corpus/crate-internals.md) | What `theme-check` 0.2.0 does inside: network, config, failures, types |
| [corpus/platform.md](corpus/platform.md) | Setting names, Liquid blocks, Canvas, apps, and which files Shopify ignores |
| [corpus/release.md](corpus/release.md) | Names, licence, npm, baselines and output formats |
| [agent-infrastructure.md](agent-infrastructure.md) | Summary for the separate agent project |

`scratch/issues/` keeps the raw GitHub data (30 MB). `prototype/` holds the throwaway scripts behind the measurements. They point at checkouts that have been deleted. The commits are Horizon `4a79bff`, Dawn `ff017e5`, theme-liquid-docs `f158488` and Liquid 5.14.1.

## Not covered
Reddit refused access, and X, Discord, podcasts and talks weren't searched. Of Shopify's Editions, only Fall 2026 was skimmed. Tools' own claims about accuracy and speed weren't tested, `lsf-liquid` and `lq` included.

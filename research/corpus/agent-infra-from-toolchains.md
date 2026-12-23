# Agent-infra findings from toolchain research (separate project)

### djLint ships agent plugins that feed findings on edited templates to coding agents
- source: https://github.com/djlint/djLint (README), https://github.com/djlint/agent-plugins
- date: plugins repo 2026-11-28; accessed 2026-12-23
- who: maintainer
- kind: tool
- evidence: "AI coding agents get its findings on the templates they edit"

### liquid-spec is built to drive an agent: generated AGENTS.md, next-best failing spec, --json
- source: https://github.com/Shopify/liquid-spec
- date: pushed 2026-12-21
- who: official
- kind: tool
- evidence: "guide a human or coding agent from an empty project to a production-ready Liquid implementation"

### Astral ships agent skills for working on Ruff/ty
- source: https://github.com/astral-sh/ruff/blob/main/CONTRIBUTING.md
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: "Claude Code users may be prompted to install the `ty-skills@ruff-agent-skills` local plugin."

### Machine-readable diagnostics precedent: NDJSON one record per diagnostic
- source: https://github.com/sveltejs/language-tools/blob/master/packages/svelte-check/README.md
- date: accessed 2026-12-23
- who: official
- kind: tool
- evidence: "one newline-delimited JSON record per diagnostic"

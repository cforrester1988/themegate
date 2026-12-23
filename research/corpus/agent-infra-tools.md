# Agent infrastructure for Shopify themes (separate project)

Stars and npm weekly downloads as of 2026-12-23. Official items are included because third-party work has to fit around them.

## LSP for agents

### Shopify liquid-skills: liquid-lsp Claude Code plugin
- source: https://github.com/Shopify/liquid-skills
- date: last commit 2026-03-18
- who: official
- kind: source-code
- evidence: plugins/liquid-lsp/.lsp.json: command "shopify", args ["theme","language-server"], for .liquid and .json
- weight: 39 stars; no license file detected
- note: LSP for agents already exists officially; needs the Shopify CLI on PATH.

### Liquid Language Server packages
- source: https://www.npmjs.com/package/@shopify/theme-language-server-node
- date: 3.1.1, 2026-12-14
- who: official
- kind: tool
- evidence: theme-tools README
- weight: 30.8k downloads/week; MIT
- note: Reuse rather than rebuild. Third-party LSPs (liquid-language-server beta 2023, Insites fork 2026-10) are dead or platform-specific.

## Agent skills and plugins

### Shopify liquid-skills: three theme skills (Liquid themes, a11y, standards)
- source: https://github.com/Shopify/liquid-skills/tree/main/plugins/liquid-skills
- date: 2026-03-18
- who: official
- kind: source-code
- evidence: tree: skills liquid-theme-a11y, liquid-theme-standards, shopify-liquid-themes with references
- weight: 39 stars
- note: Guidance only; no render or test execution seen in the tree.

### Shopify AI Toolkit: docs search and Liquid validation for agents
- source: https://shopify.dev/docs/apps/build/ai-toolkit
- date: accessed 2026-12-23
- who: official
- kind: statement
- evidence: "validate GraphQL queries, Liquid templates, and Shopify Extensions against Shopify schemas"
- weight: 677 stars; @shopify/ai-toolkit ~1.9k downloads/week; MIT
- note: Static validation; the page mentions hooks only for telemetry, no LSP. No render-and-assert step.

### Shopify agent-skills (generated, validate.js per surface)
- source: https://github.com/Shopify/agent-skills
- date: pushed 2026-06-17
- who: official
- kind: tool
- evidence: "scripts/validate.js - validates generated code against the API's schema"
- weight: 118 stars
- note: Pattern to copy: skill ships its own validator script.

### Community Shopify skill packs
- source: https://github.com/dragnoir/Shopify-agent-skills
- date: 2026-02 to 12
- who: developer
- kind: tool
- evidence: gh search: dragnoir (50 stars), lvsao/shopify-skill-hub (13), a few with <6
- weight: low
- note: Mostly prose; none seen with theme execution (descriptions only, not read).

### climaybe bundles rules, skills and subagents for themes
- source: https://www.npmjs.com/package/climaybe
- date: 2026-12-13
- who: vendor
- kind: tool
- evidence: README: "Electric Maybe's bundled rules, skills, and subagents"
- weight: ~800-1500 downloads/week; MIT
- note: Distribution of agent config through the CI CLI.

## MCP servers

### @shopify/dev-mcp: validate_theme runs Theme Check for agents
- source: https://www.npmjs.com/package/@shopify/dev-mcp
- date: 1.19.8, 2026-12-17
- who: official
- kind: tool
- evidence: search summary: validate_theme runs Theme Check on theme directories when LIQUID=true (snippet only)
- weight: 90.9k downloads/week
- note: Covers static checks; anything new should complement, not wrap, it.

### Third-party theme MCP servers are tiny
- source: https://github.com/GOFORWRD/shopify-theme-mcp
- date: 2025-05 to 2026-09
- who: developer
- kind: tool
- evidence: gh search: hiapetrov, Rishad05, GOFORWRD/shopify-theme-mcp all 0 stars; npm shopify-theme-mcp 28 downloads/week
- weight: 0 stars
- note: File-editing wrappers around the CLI; no traction.

## Agent-run validation

### local-storefront docs/agents.md: agent contract for validate, check --fix, render --strict
- source: https://github.com/0xtlt/local-storefront/blob/main/docs/agents.md
- date: 2026-12-22
- who: developer
- kind: source-code
- evidence: "Every command is non-interactive and exits with a code a script can test"; llms.txt in repo root
- weight: 10 stars; 602 downloads/week; MIT
- note: Strongest example: JSON diagnostics with hints, exit codes, explicit rules for what an agent may not rewrite.

### shopify-offline-preview: JSON render output designed for coding agents
- source: https://github.com/verticalbarHQ/shopify-offline-preview/blob/main/SPEC.md
- date: 2026-11-11
- who: vendor
- kind: source-code
- evidence: "Cannot do an interactive Shopify login or run theme dev"; output {html, tree, diagnostics, dataUsed, route}
- weight: 97 downloads/week
- note: dataUsed + tree is a good feedback shape for agents.

### Hooks: no theme-specific agent hooks found
- source: https://shopify.dev/docs/apps/build/ai-toolkit
- date: accessed 2026-12-23
- who: developer
- kind: statement
- evidence: searches found only telemetry hooks in the official plugin
- weight: -
- note: Possible gap (search-limited): post-edit hook running theme check plus snippet tests.

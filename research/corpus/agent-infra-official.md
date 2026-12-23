# Agent infrastructure (official), for a separate project

Accessed 2026-12-23.

### Theme-root AGENTS.md and DESIGN.md are supported theme files
- source: https://shopify.dev/docs/storefronts/themes/agentic-workflows
- date: CLI 4.8.4+; Fall '26
- who: official
- kind: tool
- evidence: "Every theme supports both files"; 50 KB each; synced by CLI, GitHub integration, Admin API
- note: read by Sidekick in Canvas and local agents.

### Shopify AI Toolkit: plugin for Claude Code, Codex, Cursor and others; skills consolidated
- source: https://github.com/Shopify/Shopify-AI-Toolkit
- date: pushed 2026-12-17
- who: official
- kind: tool
- evidence: former per-area skills (shopify-liquid etc.) now sit in deprecated/
- weight: 677 stars
- note: open issue #11: liquid validator fails because package-lock resolves to a private registry; community 38075 says 2.0.0 still ships without dependencies.

### Dev MCP validates Liquid and searches docs
- source: https://shopify.dev/changelog/dev-mcp-now-supports-liquid
- date: 2025-10-01
- who: official
- kind: tool

### liquid-spec is written for agent-driven implementation; liquid and theme-tools carry agent guides
- source: Shopify/liquid-spec README; Shopify/liquid AGENTS.md; theme-tools docs/review-guidelines.md
- date: 2026-12
- who: official
- kind: tool
- evidence: `liquid-spec init` "generates disposable adapter shims plus an AGENTS.md"

### Shopify's Rust rewrite used spec-driven agent fleets (a reusable method)
- source: https://shopify.engineering/rust
- date: 2026-12-08
- who: official
- kind: statement
- evidence: expected-failure specs as the work queue; "A marked spec that starts to pass fails the run"; message board for claiming work

### CLI is becoming agent-friendly: non-interactive flags, --json with schemas, dev store commands
- source: theme console/profile docs; https://shopify.dev/changelog/create-and-delete-dev-stores-in-shopify-cli
- date: 2026-09
- who: official
- kind: tool
- evidence: `--json-schema`, `--no-input`, `theme console --script`
- note: LSP: `shopify theme language-server` exists in CLI; a Claude LSP plugin was not checked.

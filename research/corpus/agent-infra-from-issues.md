# Agent infrastructure findings from GitHub issues (pulled 2026-12-23)

Ordered by usefulness; the first five are the best.

### Developer uses theme check as the agent feedback loop and it starts red
- source: https://github.com/Shopify/theme-tools/issues/1133
- date: 2026-02
- who: developer
- kind: complaint
- evidence: "I need a clean pass, I'm too inexperienced to make it pass myself"
- weight: 1 staff reaction; closed not planned
- note: Need: baseline so an agent sees only new offences (inferred).

### Lint pass can hide an incomplete scan
- source: https://github.com/Shopify/theme-tools/issues/1367
- date: 2026-10
- who: developer
- kind: request
- evidence: "we have **not established a completed lint scan**"
- weight: 0; OPEN
- note: Agent gates need a positive completion signal.

### Official Liquid validator script fails to load its dependencies
- source: https://github.com/Shopify/Shopify-AI-Toolkit/issues/11
- date: 2026-04
- who: developer
- kind: complaint
- evidence: "`package-lock.json` resolves those packages to Shopify's private registry"
- weight: 3 comments, more repros to 2026-10; OPEN
- note: Agent-side validation silently unavailable on some installs.

### Agent skill pushes to a live theme without per-action confirmation
- source: https://github.com/Shopify/Shopify-AI-Toolkit/issues/76
- date: 2026-11
- who: developer
- kind: complaint
- evidence: "writes to a live theme and runs a bulk store import without a per-action confirmation"
- weight: 0; OPEN
- note: Hook need: block --allow-live / --live pushes.

### Official LSP plugin attaches the theme server to every JSON file
- source: https://github.com/Shopify/liquid-skills/issues/6
- date: 2026-11
- who: developer
- kind: complaint
- evidence: "attaches `shopify theme language-server` to every `.json` file in every workspace"
- weight: 0; OPEN
- note: Fix in any own LSP config: scope to theme roots.

### Remote MCP validator always reports success
- source: https://github.com/Shopify/Shopify-AI-Toolkit/issues/74
- date: 2026-11
- who: developer
- kind: complaint
- evidence: "It always returns success and does not validate GraphQL."
- weight: 0; OPEN
- note: GraphQL not Liquid; lesson: verify validators can fail.

### Graph tooling silently drops unparseable files
- source: https://github.com/Shopify/theme-tools/issues/1290
- date: 2026-09
- who: developer
- kind: complaint
- evidence: "exit code `0`, nothing on stderr"
- weight: 0; OPEN
- note: Any dead-code agent step could delete live assets (inferred).

### Telemetry opt-out did not reach agent subshells
- source: https://github.com/Shopify/Shopify-AI-Toolkit/issues/32
- date: 2026-06
- who: developer
- kind: complaint
- evidence: "`OPT_OUT_INSTRUMENTATION` is a no-op when agent subshells don't inherit the env var"
- weight: 2 comments; fixed 2026-08 (opt-out file)
- note: Set the opt-out file when using the toolkit.

### Skill versus Dev MCP: overlap unclear
- source: https://github.com/Shopify/Shopify-AI-Toolkit/issues/14
- date: 2026-04
- who: developer
- kind: request
- evidence: "using "Shopify Dev MCP" seems to yield richer more relevant context / answers"
- weight: 1 comment; OPEN
- note: Unevaluated, small sample by the author's own account.

### go-to-definition returns null in the theme language server
- source: https://github.com/Shopify/theme-tools/issues/1139
- date: 2026-03
- who: developer
- kind: complaint
- evidence: "`textDocument/definition` currently returns `null` for common Liquid file references"
- weight: OPEN (reopened)
- note: Matters for agents using LSP navigation.

### Telemetry and release-notes questions about dev-mcp unanswered
- source: https://github.com/Shopify/Shopify-AI-Toolkit/issues/62
- date: 2026-09
- who: developer
- kind: request
- evidence: "(title) @shopify/dev-mcp: release notes, source link, and two telemetry questions"
- weight: 1 reaction; OPEN
- note: Privacy consideration before depending on dev-mcp.


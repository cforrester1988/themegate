# Agent infrastructure findings, for a separate project

What the theme-tools research turned up about coding agents working on Shopify themes. Sources and dates are in the `corpus/agent-infra-*.md` files. "Reported" means a user's report nobody here reproduced.

## Problems that bite an agent today
1. **A clean lint may not mean a finished lint.** Theme Check can swallow a check that crashed and still return no findings (reported, theme-tools issue 1367). An agent needs a positive "completed" signal, and validators should be shown to fail before they're trusted.
2. **Theme Check starts with warnings on an untouched Horizon.** An agent told to "get it clean" edits things it shouldn't (issue 1133, closed as not planned). It needs a baseline, so that it sees only what it added.
3. **`theme dev --theme-editor-sync` can delete JSON files changed by another program,** a coding agent included (reported January 2026, confirmed by others in the thread).
4. **`theme dev` can stop to ask a question,** which blocks an agent or CI (reported May 2026).
5. **Shopify's own agent validator for Liquid fails on a fresh install** because a dependency points at a private registry (AI Toolkit issue 11, open).
6. **The official language-server plugin attaches to every `.json` file in every workspace** (liquid-skills issue 6, open). Limit it to theme folders.
7. **One official skill writes to a live theme without asking each time** (AI Toolkit issue 76, open). A hook that blocks live pushes covers it.
8. **Running several store logins at once can sign the user out** (reported October 2026). Run those commands one at a time.

## Worth using
- Theme-root `AGENTS.md` and `DESIGN.md` are official theme files, up to 50 KB each, and Shopify's own assistant reads them too.
- The Shopify CLI has `--no-input`, `--json-schema` and `theme console --script`, which answers "what does this filter really print?" on a real store.
- `local-storefront`'s agent guide is the best model found for a command-line tool: JSON findings with hints, exit codes, and rules on what an agent mustn't rewrite.
- `liquid-spec` picks the next failing case to work on. Shopify's renderer rewrite used the same idea: cases marked as expected failures form the work queue, and one that starts passing fails the run until it's unmarked.

## Gaps
- **Speed of the check an agent runs after its work.** `shopify theme check` in an agent's Stop hook takes about 10 s and 630 MB or more each time. The same findings took 0.74 s through Shopify's Rust library, fast enough to run after every edit.
- No agent hook specific to themes was found: something that runs the checks on the file just edited and returns only new findings.
- The checker planned here would feed that hook. Its JSON output, its "completed" exit code and its baseline are designed so it can.

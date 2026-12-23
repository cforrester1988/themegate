# Definition sources (roadmap 18)

Status: ready
Repository: themegate · Branch: `feature/definition-sources` from `main`
Verified against: Shopify CLI 5.2.1's help for `store execute` and `theme metafields pull`, and the Admin API 2026-10 documentation, 2026-12-23. No store was contacted
Specs: overview.md (Principles), architecture.md (Dependencies), checks.md (DF1 to DF6)
Integrate: automatically, once the checks and review pass

## Goal
The checks on metafields and metaobjects are only as good as the definitions they compare with. Shopify's own file covers one store, leaves out metaobjects and is ignored by Git. This gives a project one committed file with both kinds, gathered from live stores and from apps through Shopify's CLI. It fails if a check run ever needs a store, or if a partial fetch passes for a complete one.

## Requirements
- R1 One format: a versioned JSON file holds metafield definitions per kind of owner and metaobject definitions with their fields. Each has its type and the rules the checks use: allowed choices, the metaobject type a reference points to, and list limits. Entries are sorted, so a refresh gives a readable diff.
- R2 From a store: `gate definitions pull --store <domain>` starts Shopify's CLI (`shopify store execute`), reads every page of results, and writes the file. The CLI holds the login. Gate never sees a token, never asks for mutations, and never opens a connection itself.
- R3 From files: `gate definitions import <file>` reads a saved result of the same query, or `.shopify/metafields.json`. `gate definitions query` prints the query, for people who run it another way.
- R4 From apps: an app writes the same format from its own code, because definitions an app creates through the API are in no file Shopify knows about. The format is documented for that.
- R5 Several sources: `definitions` in `.theme-check.yml` is one path or a list. The same definition in two files is fine; two different types for one name is a problem that names both files, and that name is unknown.
- R6 What a file covers: each file says which owner kinds and whether metaobjects were read in full. A kind that wasn't read is unknown, and an empty kind that was read is really empty.
- R7 Reduced files: the format can say that a file holds only the names some code reads, so a missing name is reported as "not in the file, refresh it". Making such a file comes with [definition-changes](definition-changes.md), which knows what the code reads.
- R8 Never half a file: a failed page, a missing permission, a wrong store or the CLI not being installed leaves the old file as it was, exits with code 2, and says what to run.

## Acceptance criteria
- [ ] A1 Round trip (R1, R3): the saved query result and Shopify's metafield file each import to the expected file, twice with no diff. Shown by: tests.
- [ ] A2 Pull (R2, R8): with a stand-in `shopify` program, two pages are joined, and a failure on page two, a missing scope, broken JSON and no program each leave the old file untouched. Shown by: tests.
- [ ] A3 A real store (R2): the pull matches the definitions the store's admin shows, for one owner kind and one metaobject. Shown by: a run on a store the user names, logged locally.
- [ ] A4 Several sources (R4, R5): agreeing, conflicting and missing files. Shown by: tests.
- [ ] A5 Coverage (R6, R7): unread, empty and reduced are three different answers. Shown by: tests.
- [ ] A6 No store in a check (R2): `gate check` never starts another program. Shown by: a source test that allows starting programs only in this module.

## Out of scope
- Creating or changing definitions, and reading any metafield's value.
- Logging in: the message gives the `shopify store auth` command with its scopes.
- Finding definitions in an app's code.

## Decisions
D4, D12, D25, D28 to D30 from the decisions log.

## Open decisions
None.

## Boundaries
A3 contacts a store, so it needs the user's yes for that store (D4). A pulled file from a private store is never committed here.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Try the query on a real store once A3 is allowed: scopes, page size and what Shopify's CLI prints on failure (R2, R8). Until then, build on the documented shape and keep A3 open.
2. The format, import and the model that reads it (R1, R3 to R7, A1, A4, A5).
3. Pull (R2, R8, A2, A3, A6).

## Progress
Not started.

## Review
Not reviewed.

## References
- `metaobjectDefinitions` needs `read_metaobject_definitions` and is paginated. The scopes for each metafield owner have to be confirmed in step 1.
- `shopify app import-custom-data-definitions` works only on development stores and writes app TOML, so it isn't used.

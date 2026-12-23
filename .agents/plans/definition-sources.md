# Definition sources (roadmap 18)

Status: ready
Repository: themegate · Branch: `feature/definition-sources` from `main`
Verified against: `shopify store execute --help` in CLI 5.2.1, and the Admin API 2026-10 documentation, 2026-12-23. No store was contacted
Specs: overview.md (Principles), architecture.md (Dependencies), checks.md (DF1 to DF6)
Integrate: automatically, once the checks and review pass

## Goal
The checks on metafields and metaobjects are only as good as the definitions they compare with. Shopify's own file covers one store, leaves out metaobjects and is ignored by Git. This gives a project one committed file with both kinds, made from what Shopify's CLI saved and what apps write out. It fails if gate ever needs a store, or if a partial result passes for a complete one. The user asked for it, to check code against the definitions of apps and live stores. None of the 92 defects recorded for the private theme was a misspelled or changed definition, so this guards against a risk rather than a known run of mistakes.

## Requirements
- R1 One format: a versioned JSON file holds metafield definitions per kind of owner and metaobject definitions with their fields. Each has its type and the rules the checks use: allowed choices, the metaobject type a reference points to, and list limits. Entries are sorted, so a refresh gives a readable diff.
- R2 The query: a read-only GraphQL file for both kinds of definition ships with the program, and `gate definitions query` prints it. The user saves the result with Shopify's CLI, `shopify store execute --query-file <query> --output-file <result> --json`. Gate never starts the CLI and never contacts a store.
- R3 Import: `gate definitions import <file>...` turns saved results of that query, or `.shopify/metafields.json`, into the project's file. Several saved pages import as one set. If more pages exist than were given, it says which command gets the next one.
- R4 From apps: an app writes the same format from its own code, because definitions an app creates through the API are in no file Shopify knows about. The format is documented for that.
- R5 Several sources: `definitions` in `.theme-check.yml` is one path or a list. The same definition in two files is fine; two different types for one name is a problem that names both files, and that name is unknown.
- R6 What a file covers: each file says which owner kinds and whether metaobjects were read in full. Without a file, metaobjects are unknown. A kind that wasn't read is unknown, and an empty kind that was read is really empty.
- R7 Reduced files: the format can say that a file holds only the names some code reads, so a missing name is reported as "not in the file, refresh it". Making such a file comes with [definition-changes](definition-changes.md), which knows what the code reads.
- R8 Never half a file: a missing page, an error in the saved result, a file of another shape or broken JSON leaves the old file as it was, exits with code 2, and says what to run.

## Acceptance criteria
- [ ] A1 Round trip (R1, R3): the saved query result and Shopify's metafield file each import to the expected file, twice with no diff. Shown by: tests.
- [ ] A2 Failed imports (R3, R8): a missing second page, a permission error in the result, another shape and broken JSON each leave the old file untouched. Shown by: tests.
- [ ] A3 A real result (R2): a result the user saved imports, and matches the definitions the store's admin shows for one owner kind and one metaobject. Shown by: a run logged locally.
- [ ] A4 Several sources (R4, R5): agreeing, conflicting and missing files. Shown by: tests.
- [ ] A5 Coverage (R6, R7): unread, empty and reduced are three different answers. Shown by: tests.
- [ ] A6 No store (R2): nothing in our own source starts another program or opens a connection. Shown by: a source test.

## Out of scope
- Creating or changing definitions, and reading any metafield's value.
- Fetching: the documentation gives the commands to log in and to save a result.
- Finding definitions in an app's code.

## Decisions
D4, D12, D25, D28 to D30 from the decisions log.

## Open decisions
None.

## Boundaries
Step 1 and A3 need a saved result, so they wait for the user, who runs the command or says yes to that one run (D4). Until then the test data is written by hand from Shopify's documentation. A result from a private store is never committed here.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. Check the query and the saved result once the user has made one: access scopes, page size, query cost, output format and what a failure looks like (R2, A3). All of these are unverified. This step can come last, because the rest is built on the documented shape.
2. The format and the model that reads it (R1, R4 to R7, A1, A4, A5).
3. The query and import (R2, R3, R8, A1, A2, A6).

## Progress
Not started.

## Review
Not reviewed.

## References
- `metaobjectDefinitions` needs `read_metaobject_definitions` and is paginated. The scopes for each metafield owner have to be confirmed in step 1.
- `shopify app import-custom-data-definitions` works only on development stores and writes app TOML, so it isn't used.

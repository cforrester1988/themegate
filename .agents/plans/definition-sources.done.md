# Definition sources (roadmap 18)

Status: done, merged in 1e830c6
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
- R4 From apps: an app writes the same format from its own code, because definitions an app creates through the API are in no file Shopify knows about. It lists only its own namespaces as read in full, because it can't know what else a store has. The format is documented for that.
- R5 Several sources: the block `Definitions: { files: [...] }` in `.theme-check.yml` lists the project's files for every check that uses them. It has to be a block: Shopify's CLI stops with an error on a name it doesn't know that holds a plain value or a list. The same definition in two files is fine; two different types for one name is a problem that names both files, and that name is unknown.
- R6 What a file covers: each file says which owner kinds and whether metaobjects were read in full. Without a file, metaobjects are unknown. A kind that wasn't read is unknown, and an empty kind that was read is really empty. A file can also cover single namespaces, and a metaobject type that's in a file has all of its fields there. Shopify can hide a definition that another app owns, so a missing name in a namespace or metaobject type that starts with `app--` is unknown, unless a file covers that namespace or holds that type.
- R7 Reduced files: the format can say that a file holds only the names some code reads, so a missing name is reported as "not in the file, refresh it". Making such a file comes with [definition-changes](definition-changes.md), which knows what the code reads.
- R9 Where it lives: the reader and the model are in the core, because every check on definitions uses them. The definitions module holds only the commands.
- R8 Never half a file: a missing page, an error in the saved result, a file of another shape or broken JSON leaves the old file as it was, exits with code 2, and says what to run.

## Acceptance criteria
- [x] A1 Round trip (R1, R3): the saved query result and Shopify's metafield file each import to the expected file, twice with no diff. Shown by: tests.
- [x] A2 Failed imports (R3, R8): a missing second page, a permission error in the result, another shape and broken JSON each leave the old file untouched. Shown by: tests.
- [x] A3 A real result (R2), after the merge: a result the user saved imports, and matches the definitions the store's admin shows for one owner kind and one metaobject. Shown by: a run logged locally.
- [x] A4 Several sources (R4, R5): agreeing, conflicting and missing files. Shown by: tests.
- [x] A5 Coverage (R6, R7): unread, empty and reduced are three different answers, and an app's file says nothing about names outside its own namespaces. Shown by: tests.
- [ ] A7 Shopify's CLI (R5), moved to [metafield-definitions](metafield-definitions.done.md) as its A10: `shopify theme check` still runs on a theme with the block, with the same findings as without it. Shown by: one run of the CLI.
- [x] A8 Layout (R9): no module uses another. Shown by: the source rules test, and the review.
- [x] A6 No store (R2): nothing in our own source starts another program or opens a connection. Shown by: a source test.

## Out of scope
- Creating or changing definitions, and reading any metafield's value.
- Fetching: the documentation gives the commands to log in and to save a result.
- Finding definitions in an app's code.

## Decisions
D4, D12, D25, D28 to D30 from the decisions log.

## Open decisions
None.

## Boundaries
The user runs every command that reads a store (D4, D29). The test data is written by hand from Shopify's documentation. A result from a private store is never committed here.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. The format, and the reader and model in the core (R1, R4 to R7, R9, A1, A4, A5, A8). The config block needs the config reader from [undefined-settings](undefined-settings.done.md). If this branch merges first, the block and A7 go to [metafield-definitions](metafield-definitions.done.md).
2. The query and import (R2, R3, R8, A1, A2, A6).
3. After the merge, once the user has saved a result: check access scopes, page size, query cost, output format and what a failure looks like, whether the list queries leave out definitions that other apps own, and whether Shopify gives a repeated page the same cursors, which joining the pages relies on (R2, R3, R6, A3). What came out is under Progress.

## Progress
Steps 1 and 2 are built. The format is documented in `docs/definitions.md`.

- Shown by tests: A1, A2, A4, A5 and A6. A8 by the source rules test and the review.
- The `Definitions` block and A7 went to metafield-definitions.
- Known without a store: the query is valid against the public Admin API 2026-10 schema on shopify.dev. The installed CLI is 5.2.4, not 5.2.1. Its `--json-schema` gives `{data, extensions}`, and its code writes the output file only when the query succeeded. An error is printed as `{error: {message, details}}`. Import refuses that form and GraphQL's own `errors`.
- Step 3, on 2026-12-24, with two pages that the user saved from a development store with CLI 5.2.9:
  - The saved file has the documented form, and both pages import in either order to the same file. Every definition, field, choice, target and list limit in it equals the saved result, compared by a separate script.
  - With the first page alone, the import wrote nothing and printed the command for the second, which worked as printed.
  - The definition that both pages share had the same cursor and content in both, 17 hours apart, and `hasPreviousPage` was right after a cursor. Joining the pages relies on both.
  - A page cost 267 points before it ran and 94 and 78 after, of 2,000.
  - The login could read every kind, so what a missing scope looks like hasn't been seen.
  - A3: the user compared it with the store's admin. The lists for variants and collections and one metaobject with its choices are the same, and so is the number of definitions for products.
  - The list queries leave out what another app owns. The admin's overview counts one definition more for variants and one more for collections than its own lists and the result have. The store's own app has exactly one on each, in its `app--` namespace with admin access `MERCHANT_READ`, which Shopify describes as "No other apps have access". So DF3 is right to call a missing `app--` name unknown. That these are the two is concluded from the numbers: the overview doesn't name them.
- Open: the scopes each kind needs at the least.
- New dependency: `serde` with its derive feature (MIT or Apache-2.0), beside the `serde_json` the architecture names (same licences).

Choices the plan left open:
- `read.namespaces` was added after the first build. Without it, an app's file had to claim that it knew every product metafield, so a merchant's own would have been reported as mistakes (R4, R6).
- The next page is asked for from the last definition but one, so two pages share one definition. Shopify's answer doesn't say which page came before, and without the overlap a missing middle page would go unnoticed.
- Every saved page has to fit in the chain or be an exact copy of one that does. A new first page with one old second page can still pass, so the documentation says to delete old results.
- A key missing from an `app--` namespace is unknown even when other keys of that namespace were read, because an app sets the access for each definition.
- The file is `.themegate-definitions.json` unless `--output` names another.
- The query reads the 12 kinds of owner in Shopify's own file, so customers count as not read. A kind the login can't read can be removed from the query.
- A Shopify metafields file with only empty lists is refused, because it would replace a good file with one that knows nothing.
- When two files agree on a type but not on a rule, such as the choices, that rule is unknown and nothing is reported. A name missing from a full file and from a reduced one is "not in the reduced file".
- A reference to a metaobject definition that wasn't in the result has no known target.
- An unknown field or kind of owner in a definitions file is an error, so an app's spelling mistake shows.

## Review
Reviewed twice, the second time up to `54e66d0`. Everything found is fixed.

- An old result beside a new one hid new definitions: fixed.
- Definitions that other apps hide were reported as missing: fixed. Step 3 showed that the list queries leave them out.
- Missing tests for a full and a reduced file together, the query's page and rule fields, a failed write and an unreadable rule: added.
- Messages that didn't say what to do next: fixed.
- Documentation on replacing the file, required fields and an app's namespaces: added.
- An empty type name was accepted: now refused. An unknown one stays accepted, and the documentation says so.
- Names and functions that were hard to read: fixed.
- Pages saved with two page sizes were said to come from different times: the message and the documentation now name both.
- Left out on purpose: forcing the file to disk, repeated JSON keys, and a `listMin` above `listMax`.

## References
- `metaobjectDefinitions` needs `read_metaobject_definitions` and is paginated. The scopes for each metafield owner are still unconfirmed.
- `shopify app import-custom-data-definitions` works only on development stores and writes app TOML, so it isn't used.

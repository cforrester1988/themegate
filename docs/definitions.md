# Definitions of metafields and metaobjects

Checks on metafields and metaobjects compare a theme's code with the definitions in a store. Gate reads those from files in the project and never contacts a store, so a check gives the same result on every machine and in CI.

**Importing hasn't been tried on a real saved result yet.** It was built from Shopify's documentation and tested with examples written by hand. The permissions, the page size and the exact form of the saved file may turn out different. No check uses the definitions yet either.

## From a store

1. Save the query to a file:

   ```bash
   gate definitions query > definitions.graphql
   ```

2. Log in with [Shopify's CLI](https://shopify.dev/docs/api/shopify-cli). Shopify documents `read_metaobject_definitions` for metaobjects. The other scopes here are the likely ones for each kind of owner:

   ```bash
   shopify store auth --store <store>.myshopify.com --scopes read_metaobject_definitions,read_products,read_content,read_orders,read_locations,read_companies,read_markets
   ```

3. Run the query and save the result:

   ```bash
   shopify store execute --store <store>.myshopify.com --query-file definitions.graphql --output-file definitions-1.json --json
   ```

4. Import it:

   ```bash
   gate definitions import definitions-1.json
   ```

This writes `.themegate-definitions.json`, which is meant to be committed. `--output <file>` picks another name. The file shows the names, choices and structure of your store's custom data, but no values. The saved results can be deleted.

- **More pages.** The query reads 25 definitions of each kind at a time. If the store has more, the import writes nothing and prints the command for the next page. Import all the pages together, in any order: `gate definitions import definitions-1.json definitions-2.json`.
- **Page size.** Add `--variables '{"pageSize": 100}'` in step 3 for fewer pages, or a lower number if Shopify says the query costs too much. The largest is 250.
- **No permission for a kind.** Remove its line and its variable from the query. The file then says that the kind wasn't read, and checks leave it alone.
- **When something fails,** the old definitions file stays as it was and the exit code is 2.

## From Shopify's metafields file

`gate definitions import .shopify/metafields.json` imports what `shopify theme metafields pull` wrote. That file has no metaobjects, choices or reference targets. An empty kind in it counts as not read, because Shopify's CLI also writes an empty list when it couldn't fetch one.

## From an app

Definitions that an app creates through the Admin API aren't in any file Shopify knows about. The app can write them in this format from its own code:

```json
{
  "version": 1,
  "source": "example-app",
  "reduced": false,
  "read": { "metafields": [], "namespaces": ["example-app"], "metaobjects": false },
  "metafields": {
    "product": {
      "example-app": {
        "badge": { "type": "single_line_text_field", "choices": ["new", "sale"] },
        "writer": { "type": "metaobject_reference", "metaobjects": ["author"] }
      }
    }
  },
  "metaobjects": {
    "author": {
      "name": { "type": "single_line_text_field" },
      "photos": { "type": "list.file_reference", "listMin": 1, "listMax": 5 }
    }
  }
}
```

| Field | Holds |
| --- | --- |
| `version` | `1` |
| `source` | The store or app the definitions come from, or `null` |
| `reduced` | `true` if the file holds only the names some code reads. A missing name then means that the file may be old, not that the definition doesn't exist |
| `read` | What the file knows in full, so that a missing name is a mistake: `metafields` lists kinds of owner, `namespaces` lists metafield namespaces, for every kind of owner, and `metaobjects` says whether all types are here. Anything else that's missing is unknown |
| `metafields` | Kind of owner, then namespace, then key |
| `metaobjects` | Metaobject type, then field. A type that's here has all of its fields |

An app lists only its own namespaces under `read`. It doesn't know what else a store has, and listing `product` there would make every other product metafield look like a mistake.

A definition has a `type`, by the name Shopify's Admin API gives it, and any of these rules:

| Rule | Holds |
| --- | --- |
| `choices` | The values it allows |
| `metaobjects` | The types of metaobject a reference can point to |
| `listMin`, `listMax` | How many items a list can have |

Leave out a rule that doesn't apply or isn't known. The kinds of owner have the names Shopify's CLI uses, such as `product`, `variant` and `company_location`. Any other field or kind is an error, so a spelling mistake doesn't go unnoticed.

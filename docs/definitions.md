# Definitions of metafields and metaobjects

Checks on metafields and metaobjects compare a theme's code with the definitions in a store. Gate reads those from files in the project and never contacts a store, so a check gives the same result on every machine and in CI.

Importing has been tried on the definitions of one real store, saved as two pages with Shopify's CLI 5.2.9. It isn't known yet which scopes a login needs at the least.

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

This writes `.themegate-definitions.json`, which is meant to be committed. `--output <file>` picks another name. The file shows the names, choices and structure of your store's custom data, but no values. Every import replaces the whole file, so give a second store its own `--output`.

**Delete the saved results before you refresh.** A page left over from last time can look like the next page of a new result, and gate can't always tell. It refuses the import when it can.

- **More pages.** The query reads 25 definitions of each kind at a time. If the store has more, the import writes nothing and prints the command for the next page. Import all the pages together, in any order: `gate definitions import definitions-1.json definitions-2.json`.
- **Page size.** Add `--variables '{"pageSize": 100}'` in step 3 for fewer pages, or a lower number if Shopify says the query costs too much. The largest is 250. At 25, Shopify counted a page as 267 points before it ran, of the 2,000 that this store allowed at once. Use the same `pageSize` for every page: pages of different sizes don't fit together, and the import refuses them.
- **No permission for a kind.** Remove its line and its variable from the query. The file then says that the kind wasn't read, and checks leave it alone.
- **When something fails,** the old definitions file stays as it was and the exit code is 2.

## From Shopify's metafields file

`gate definitions import .shopify/metafields.json --output shopify-definitions.json` imports what `shopify theme metafields pull` wrote. Without `--output` it would replace what you imported from a store. That file has no metaobjects, choices or reference targets. An empty kind in it counts as not read, because Shopify's CLI also writes an empty list when it couldn't fetch one.

## Which files the checks read

Name them in the theme's `.theme-check.yml`. The paths start from the folder that this file is in:

```yaml
Definitions:
  files:
    - .themegate-definitions.json
    - example-app-definitions.json
```

Several files are read as one. When two of them give a metafield or a field of a metaobject different types, that one isn't checked, and the run ends with code 2 and names both files. When only the choices differ, or only one of them has choices, comparisons with that metafield aren't checked against any, and the end of the output counts them as unchecked. So don't list `.shopify/metafields.json`, which never has choices, beside a file from the same store.

Without this block, gate reads `.shopify/metafields.json` if it's there. Shopify's CLI tells Git to ignore that folder, so CI and other people don't have the file. For the same result everywhere, import it as above, commit the new file and name it here. `.shopify/metafields.json` itself can be listed too, beside files from other stores.

The files are only read when a check needs them: `UndefinedMetafield`, `UndefinedMetaobject`, `MetafieldValue`, `UnknownProperty` or `UnknownObjectProperty`. When one is missing or broken, the run then ends with code 2. [checks.md](checks.md) says what these checks do.

## Definitions that apps own

An app can keep its definitions from being read by other logins, and Shopify then answers as if they don't exist. In the store's admin, the overview of custom data can count them although the list behind it doesn't show them. So a missing metafield in a namespace that starts with `app--`, or a missing metaobject type that starts with it, is unknown and not a mistake. There are two exceptions: a namespace that a file lists under `read.namespaces`, and a field of a metaobject type that is in a file.

Shopify's own types of metaobject, `product_review` and those that start with `shopify--`, are unknown in the same way when they aren't in a file. A store can use them without having their definitions.

## From an app

Definitions that an app creates through the Admin API aren't in any file Shopify knows about. The app can write them in this format from its own code:

```json
{
  "version": 1,
  "source": "example-app",
  "reduced": false,
  "read": { "metafields": [], "namespaces": ["app--123456--shoes"], "metaobjects": false },
  "metafields": {
    "product": {
      "app--123456--shoes": {
        "badge": { "type": "single_line_text_field", "choices": ["new", "sale"] },
        "writer": { "type": "metaobject_reference", "metaobjects": ["app--123456--author"] }
      }
    }
  },
  "metaobjects": {
    "app--123456--author": {
      "name": { "type": "single_line_text_field" },
      "photos": { "type": "list.file_reference", "listMin": 1, "listMax": 5 }
    }
  }
}
```

Write namespaces and metaobject types in full, as Shopify's Admin API returns them: `app--<app id>--<name>`, or `app--<app id>` for a namespace without a name. The short form `$app` is taken literally here, so it never matches anything.

Every field in this table is required, except `source` and the `namespaces` in `read`.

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
| `choices` | The values it allows. Shopify has this rule [only for `single_line_text_field`](https://shopify.dev/docs/apps/build/metafields/list-of-validation-options), alone or in a list, so gate only uses it for texts |
| `metaobjects` | The types of metaobject a reference can point to |
| `listMin`, `listMax` | How many items a list can have |

Leave out a rule that doesn't apply or isn't known. The kinds of owner have the names Shopify's CLI uses, such as `product`, `variant` and `company_location`. Any other field or kind of owner is an error, and so is an empty `type`. A type that gate doesn't know is accepted and treated as unknown, because Shopify adds new ones, so a spelling mistake in a type isn't reported.

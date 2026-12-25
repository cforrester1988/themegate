# Rendering a theme

`gate render` renders the pages of a theme on your computer and reports what would print an error there, with the file and the line. It uses the settings and blocks that the theme's templates have, and a small invented shop with products, collections and a menu. Nothing is sent to Shopify, and it needs no store, no login and no test files.

It finds mistakes that show only once the code runs with real settings: a division by a setting that is 0, a filter that gets a text where it needs a picture, or a translation key that is put together from a variable. `gate check` reads the code without running it, and finds others. [What it finds](output.md#a-render) has the list, and every field of the JSON.

## After an edit

Name the files that you changed, and only what uses them is rendered:

```console
$ gate render snippets/column-width.liquid
snippets/column-width.liquid:1:1: error[LiquidError]: Liquid error: divided by 0
  |
1 | <style>.grid { --width: {{ 100 | divided_by: columns }}%; }</style>
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: seen in templates/collection.json (main)

Rendered 1 template, 0 layouts, 1 section and 0 unused sections: 1 error, 0 warnings, 0 infos
Known values: 4 of 4 outputs (100%)
gate finds some mistakes. Only Shopify's preview shows whether a page is right
```

| File | What is rendered |
| --- | --- |
| A section, block, snippet, layout or Liquid template | Everything that has it on a page, also through other snippets and blocks |
| A JSON template or section group | Its sections |
| An asset | The sections and layouts that print it with `inline_asset_content`, and those that put the name of such an asset together, because it can be any. A stylesheet or script that a page only links to isn't used in this sense |
| Anything in `config`, `locales` or `tests/store` | The whole theme |

A path can be absolute, or start from the folder you're in. When nothing uses a file, the result says so and the exit code is 0, because a new snippet is often written before its first use. The same goes for a file that a page uses, but behind a condition that isn't met. A file that doesn't exist ends the run with code 2, so leave out those you deleted. Name the files that used them instead.

## The whole theme

In the theme's folder, without a file:

```console
$ gate render
Rendered 2 templates, 1 layout, 2 sections and 0 unused sections: 0 errors, 0 warnings, 0 infos
Known values: 6 of 6 outputs (100%)
gate finds some mistakes. Only Shopify's preview shows whether a page is right
```

**A clean run means that gate found no mistake, not that the pages are right.** It knows what Shopify documents, and marks everything else as unknown instead of guessing. The summary counts those values and says what caused them. An app's block, for example, is always unknown. It also says how many files didn't run at all, which `--format json` lists as `notRun`: a snippet behind a condition that isn't met, for example, or a section for a holiday that's turned off.

So a clean run shows that:

- no known value leads to an error that Shopify would print, on the pages that were rendered
- all templates, sections and settings that it needed could be read

It doesn't show how a page looks, whether its texts and links are right, whether a script works, or what happens with your shop's own products. For that there's [Shopify's preview](https://shopify.dev/docs/api/shopify-cli/theme/theme-dev).

## Pages that are easy to forget

Themes often break on the page that nobody opened while they were made. So gate also renders some pages in other states than the usual one:

| Page | Also with | In the sample store |
| --- | --- | --- |
| Product | a sold-out product | `cotton-scarf` |
| | a product with a single variant | `clay-mug` |
| | a product without a picture | `paper-notebook` |
| Collection | no products | `coming-soon` |
| Cart | nothing in it | the usual cart without its lines |
| Search | no results | `no-results` |
| | before anything was searched | `not-performed` |

For each of these, gate renders again whatever can be different then, in the template, the layout and its sections: code that reads the product, the collection, the cart, the search or the page's address, and sections behind a condition that may be met only then. The rest is the same as usual. The collection of the usual collection page has a product in each state: sold out, with one variant, on sale, without a picture, with a video, without a description, and with a long name that has an accent, quotes and an `&`.

A finding names the state that it needs, as in `seen in templates/product.json (main) with a sold-out product`. One that the usual page shows as well is told once, without the others.

## Languages

A run uses the language of the theme's default file, such as `en.default.json`. `gate render --language fr` renders the theme in another one that it has a file for, and finds the texts that are missing in that file. A region such as `fr-CA` uses `fr.json` as well. Shopify doesn't document what a shop shows in place of such a text, so gate prints it as unknown. To render several languages in every run, list them in the theme's own data, with `"primary": true` for the shop's main one. That one is rendered in all states, and the others only in the usual one:

```json
{
  "globals": {
    "shop": {
      "published_locales": [
        { "iso_code": "en", "primary": true, "root_url": "/" },
        { "iso_code": "fr" }
      ]
    }
  }
}
```

Each language but the main one is rendered as in a shop that has only that language. So a menu of languages and addresses such as `/fr/cart` aren't tried there. Every further language takes nearly as long as the first one, so a run with two takes almost twice the time.

## Data of your own

JSON files directly in `tests/store`, in the theme's folder, change the invented shop. Shopify ignores that folder. This one changes a property of a product, adds a product that is a copy of another with changes, and puts both in the usual collection:

```json
{
  "product": {
    "linen-shirt": { "title": "Heavy linen shirt for the garden" },
    "gift-box": { "$handle": "clay-mug", "title": "Gift box", "price": 12000 }
  },
  "collection": {
    "all-products": {
      "products": [{ "$handle": "linen-shirt" }, { "$handle": "gift-box" }]
    }
  }
}
```

- Objects stand under their kind and handle, with the properties of [Shopify's objects](https://shopify.dev/docs/api/liquid/objects). `globals` has the variables that are the same on all pages, such as `shop` and `cart`.
- Of an object that gate has, only the properties that you name change, and each is replaced as a whole.
- What Shopify works out from such a value follows it, by the rules in its documentation: the gift box above costs 12000 as a variant too, the collection has 2 products, and with `"available": false` no variant can be bought. Where that leaves a choice, the value is unknown: after a new `price` for a product with four variants, nobody can tell which of them costs that. Give `variants` to say it. A property that you name yourself always stays as you wrote it.
- That covers prices, stock, options, pictures and counts. The lines of the cart keep their own titles and prices, and an amount in another currency needs `currency` in `shop`, `cart` and `localization`.
- `{ "$handle": "clay-mug" }` stands for another object. With properties beside it, it's a copy with these changes. The variants of such a copy have the addresses of the other product.
- What a new object leaves out is unknown.
- The [pages in other states](#pages-that-are-easy-to-forget) show your data too, so a new title for `cotton-scarf` is on the page with the sold-out product. When your data makes a state impossible, as when `cotton-scarf` can be bought, that page is left out and `leftOut` in `--format json` names it.
- A product page shows `linen-shirt`, and the pages of the other kinds `all-products`, the blog `journal`, its article `journal/washing-linen` and the page `about`.
- A misspelled property, a value of the wrong kind or a reference to something that isn't there ends the run with code 2, and the message has the file and the line.

## For a coding agent

These lines can go in the instructions of a project, such as `AGENTS.md`:

```text
- After editing files of the theme, run `gate render <files> --format json` with those files.
  Leave out deleted ones: a path to nothing gives code 2.
- Before handing over, run `gate check` and `gate render` for the whole theme.
- Exit code 0: nothing found. 1: `findings` lists mistakes, so fix them. 2: the run isn't
  finished and proves nothing. `problems` says why.
- Code 0 says something about a file only when it's neither in `rendered.notUsed` nor in
  `rendered.notRun`. Nothing tried the code of those.
- The first run on a computer downloads Shopify's list of filters and objects. Without a
  network it ends with code 2.
- A clean run doesn't show that a page is right. Look at the changed pages in Shopify's preview,
  or say that nobody has.
```

## Comparing two versions

With `--output`, gate also writes the HTML to a folder, one file for each section and layout. The same theme always gives the same files, so any tool that compares folders shows what an edit changed:

```console
$ gate render --output ../before
Rendered 2 templates, 1 layout, 2 sections and 0 unused sections: 0 errors, 0 warnings, 0 infos
Known values: 6 of 6 outputs (100%)
gate finds some mistakes. Only Shopify's preview shows whether a page is right
```

After a change in `snippets/column-width.liquid`:

```console
$ gate render --output ../after
Rendered 2 templates, 1 layout, 2 sections and 0 unused sections: 0 errors, 0 warnings, 0 infos
Known values: 8 of 8 outputs (100%)
gate finds some mistakes. Only Shopify's preview shows whether a page is right
```

```console
$ diff -rq ../before ../after
Files ../before/states/empty-collection/templates/collection.json/main.html and ../after/states/empty-collection/templates/collection.json/main.html differ
Files ../before/templates/collection.json/main.html and ../after/templates/collection.json/main.html differ
```

- Each template has a folder, such as `templates/collection.json`, with its sections, its layout and the sections of that layout. The layout of the usual template stands for others of the same kind. `unused` has the sections that no page has.
- `states` has the pages in other states than the usual one, such as `states/sold-out/templates/product.json`.
- `languages` has the pages in other languages than the first one, such as `languages/fr/templates/product.json`.
- A layout has a comment such as `<!-- sections/footer.liquid -->` where a section or the template belongs, because those are files of their own.
- An unknown value is written as `[unknown: ...]` with its cause.
- The folder has to be new, empty or from an earlier run. gate keeps a list of its files there, in `.gate-render`. Each run replaces them all, also when it renders only some files. If the folder has any other file, gate changes nothing and ends with code 2.
- A run that isn't finished leaves the folder as it was. When gate is stopped while it writes, the folder can have files of both runs, and the next run replaces them.

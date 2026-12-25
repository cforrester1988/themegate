# Rendering

What `gate render` and tests in Vitest (D40) share: what gets rendered, with which data, and how both treat what they can't know. [rendering-base](../rendering-base.done.md) builds the shared part, [page-rendering](../page-rendering.done.md) and [theme-tests](../theme-tests.md) use it. The counts behind it are in [research/corpus/pages.md](../../../research/corpus/pages.md).

## What a render proves

- **RN1 A first pass.** A local render can show that something is broken, never that it's right. The summary says so in one line, and Shopify's own preview keeps the last word.
- **RN2 No silent imitation.** A filter, tag or object that isn't built as Shopify documents it gives an unknown value. Nothing is approximated, and nothing is passed through unchanged.
- **RN3 Unknown values.** An unknown value prints a marker that names its cause. Anything read from it or made with it is unknown too. In a condition it counts as present and a loop over it runs once, so that the code behind it still runs. The exception is a resource setting with nothing chosen: whether that is `nil` isn't documented, and as a condition it counts as absent, because the code behind it would find no object. An error in a tag that read an unknown value isn't reported, but counted. The render lists each condition and loop that an unknown value decided. What runs behind one is a guess, so an error or a missing translation there is counted as well and not reported, unless no value could change it: a misspelled filter, and a file that is missing or can't be parsed. A name assigned behind such a condition, in any of its branches, prints its value, but a condition that reads it in the same file is undecided too. `gate render` counts unknown values; a test fails on one unless it accepts it by its exact cause (D41).
- **RN4 The share is printed.** Every run says how many of the output tags it ran had a known value, and lists what caused the rest, most frequent first. It also says how many conditions and loops an unknown value decided, because the page isn't complete with those either, even when every value is known.
- **RN5 One failure stays small.** An error in one tag is reported, and the rest of the section still renders, as it does on Shopify.

## Data

- **RN6 Typed by Shopify's list.** Every object in the data has a type from Shopify's object list plus our corrections (CK14). A property the type doesn't have is an error in the data. A property it has, but the data leaves out, is unknown. A value of another type than the list has is an error too, with the data file and line, so that the theme isn't blamed for it. For data written in a test, which has no data file, the error names the property.
  - `{ "$handle": "linen-shirt" }` refers to another object. With other properties beside it, it's a copy of that object with these changes. Where an object is defined, such a copy gets a handle, an ID and an address of its own.
  - What Shopify works out from a value that a theme's own data gives (prices, stock, options, pictures, counts) is worked out here too, where its documentation has the rule. Otherwise it's unknown, unless the data names it. The lines of the cart and currencies aren't adapted.
- **RN7 The sample store** ships with `gate`: a small invented shop written for this project, with no text or pictures from Shopify's themes or anyone's store.
- **RN8 A theme's own data** goes in `tests/store/` in the theme, in the same format, and wins over the sample store. Shopify ignores that folder. An object that the sample store has keeps the properties that the file doesn't name. Of the `globals`, a file can set those that the sample store has, but not what depends on the page. Neither an object nor a variable that every shop has can be null.
- **RN9 Stand-ins.** A setting that points to something only the real store has, such as a collection or a picture, gets the sample store's object under the real handle. The summary counts them.
- **RN10 The same everywhere.** Date, time zone, language, currency and made-up IDs are fixed. Two runs on the same files print the same bytes.
- **RN11 States.** A product page is also rendered with a sold-out product, one with one variant and one without a picture, a collection and the cart also empty, and search also without results and before a search. Rendered again is each template, layout and section whose code can read a variable that differs from the usual state, which comparing the two finds, and each section that such a file places behind a condition. A test renders a whole theme without leaving anything out and compares. A state shows the theme's own data, and is left out and named when that makes its description wrong. A finding names its state, unless the usual state shows it too.
- **RN12 Languages.** `--language` renders one language that the theme has a file for; `fr-CA` can use `fr.json`. Otherwise a run renders those in `shop.published_locales` of the theme's own data, the main one first and only that one in all states, or else the theme's default language. A second language is rendered as the only one of a shop, because Shopify doesn't say what every address is in a second one. A finding names its language, unless it's the theme's default one or the first language shows the same.

## Parts of a page

| Part | Shopify's documentation | Here |
| --- | --- | --- |
| JSON templates, section groups, `disabled`, `wrapper` | exact | rendered; a `wrapper` in a form the page doesn't show is unknown |
| Layouts and the sections they place | exact | rendered once for each kind of page and layout, with the page's own sections apart, and for each suffix when the layout reads it. A section that's hidden in the theme editor isn't on any page |
| `{% layout %}` | exact | the one whose tag ran. When an unknown value decides it, or more than one ran, the layout is left out and named |
| A section that an unknown value puts on the page | - | rendered, its errors counted and not reported |
| Wrapper around sections and blocks | element and class exact, IDs only by example | rendered, with steady IDs |
| Theme blocks, nested and static, and values passed to them | rules | rendered |
| `closest` | rules, with their order | rendered |
| Settings without a value | rules for each type | rendered |
| Settings that hold Liquid or a dynamic source | rules | rendered; a metafield turned into rich text is unknown |
| Presets | rules | the first one, only for sections that no page has. They're rendered on the page their schema names, or on the home page if a merchant can add them there. For the others everything about the page is unknown |
| `{% form %}` | exact for all types but an existing address | rendered, without errors in the form. Unknown: the address after `#` when the theme gives the form its own `id`, and what follows `product-id` in a section |
| `{% paginate %}`, `default_pagination` | rules for the first, exact for the second | rendered, first page; the links are unknown for one page, for more than four, and with `window_size`. With an unknown page size, or one that isn't from 1 to 250, the list is unknown inside the tag |
| `{% style %}` | exact | rendered |
| Translations | rules for plurals, escaping and `_html` | rendered, Shopify's own strings from its published list |
| `content_for_header`, app blocks, payment buttons | not described, or not to be relied on | unknown |
| `{% block %}`, `{% partial %}` | exact, in preview | unknown until they're released |
| Custom CSS, and files for one market (`*.context.*.json`) | file format only | left out and counted |
| `visible_if` | hides a setting in the editor | the value is kept |

## What counts as a finding

| Finding | Severity | Risk of a wrong report | Does `gate check` see it? | Plan |
| --- | --- | --- | --- | --- |
| `LiquidError`: an error Shopify would print into the page | error | low: only if our data or our filter is wrong, and both can be fixed here | syntax errors only | page-rendering |
| `SilentLiquidError`: an error that Shopify doesn't show, in a tag that prints nothing or inside a `capture` that isn't printed. The open gem decides which (`blank_tag` in its block_body.rb), and users' reports fit it | warning | low, as above. Not for `image_url` of nothing in an `assign`, which themes do on purpose | no | page-rendering |
| `MissingTranslation` | error | very low: a key is there or it isn't | yes for a key written out, no for one put together from variables | page-rendering |
| `UnknownProperty` on a section, block, text, number or list | as in checks.md | probably low: 10 right, 0 wrong and 4 doubtful on 100 themes, too few to be sure | only where the type can be followed, 63% of its reads on 76 other themes | page-rendering, only when the theme's config turns it on (D37) |
| `UnknownObjectProperty` on any other object | as in checks.md | high: Shopify's list has gaps | only where the type can be followed | page-rendering, only when the theme's config turns it on |
| Text escaped twice | warning | low | no | [rendered-html](../rendered-html.md) |
| A CSS value that came out empty | warning | middle: some are meant | undefined settings only | rendered-html |
| Tags that don't close or nest | warning | middle: unknown parts can cause it | each file by itself, not the result | rendered-html |
| The same `id` twice | warning | middle | no | rendered-html |

Not findings:

- **An output tag that printed nothing.** Most are meant: optional text, a badge that doesn't apply.
- **A name that nothing sets.** Shopify's rules report it where a file alone can show it. Elsewhere it's an optional argument.
- **Output that changed.** It's no mistake by itself. `--output` writes each section to a file, and any diff tool compares two runs.

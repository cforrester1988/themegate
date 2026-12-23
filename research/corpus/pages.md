# What it takes to render a whole theme

Gathered 2026-12-23 for the rendering plans. The counts come from a throwaway text search over the three reference themes, not from a parser, so they are close and not exact. No page was rendered.

### Which files the templates really use
- source: Horizon `4a79bff`, Dawn `ff017e5`, the private theme; its own templates, section groups and layouts, followed through blocks and `{% render %}`
- kind: measured

| | Horizon | Dawn | Private theme |
| --- | --- | --- | --- |
| Templates, JSON and Liquid | 12 and 1 | 12 and 1 | 23 and 1 |
| Sections placed in templates and groups | 23 | 21 | 56 |
| Section files used by any of them | 20 of 41 | 22 of 47 | 28 of 52 |
| Block files used | 47 of 95 | none exist | 65 of 115 |
| Snippets used | 141 of 146 | 36 of 40 | 204 of 209 |
| Block files used when unused sections are added from their first preset | 66 of 95 | | 86 of 115 |
| Liquid to parse, without schemas, CSS and JavaScript | 0.9 MB | 0.6 MB | 1.3 MB |

- note: about half of all section files are in no template. They are what a merchant can still add, so a run that only follows templates would miss them.
- note: a median section of the private theme uses 15 files, the largest 106.
- note: the earlier run of all 146 Horizon snippets, 1.0 MB of source, took 1.5 s with parsing ([engine.md](engine.md)). A whole theme in a few seconds is plausible from that, but nobody has timed it.

### What an edit touches
- source: the private theme's last 400 commits without merges, compared with its present files
- kind: measured
- evidence: 125 of them changed Liquid. 57 of those touched one of the 56 sections. 79 touched five or fewer and nothing that the layout renders by itself. 36 touched a file the layout renders.
- note: 107 of its 209 snippets are used on every page, through the layout, the header or the footer. By page, half of all snippet edits touch everything. By section they mostly touch one to five.

### Which Shopify filters the used files call
- kind: measured. The three themes use 46 of Shopify's 155 filters, and about 50 of plain Liquid's.
- The 11 filters first planned for snippet tests (`t`, `money`, `asset_url`, `image_url`, `image_tag`, `inline_asset_content`, `placeholder_svg_tag`, `stylesheet_tag`, `handleize`, `handle`, `json`) make up 86% of the uses in Horizon, 92% in Dawn and 90% in the private theme.
- Adding `font_face`, `font_modify`, `font_url`, `money_with_currency`, `money_without_currency`, `color_brightness`, `standard_event_data` and `metafield_tag` brings all three to 95%. `item_count_for_variant`, `time_tag`, the external video pair, `video_tag`, `shopify_asset_url`, `color_to_hex` and `color_contrast` bring them to 97.5%.
- Counted by section it looks different. A colour filter stands in the way of all 23 sections in Horizon and 50 of 56 in the private theme, because nearly every section calls one snippet that uses it. Then come `form` (13 of 23, 11 of 21, 21 of 56) and `paginate` (8, 6, 16).
- So one missing filter must not stop a section: with the first 11 alone, 0, 5 and 5 sections would be complete.

### Tags and objects
- kind: measured
- Tags beyond plain Liquid: `content_for` (52 uses in Horizon, 57 in the private theme, none in Dawn), `style`, `form` (seven of the 15 types), `paginate`, `sections`, `section`, `layout`. None uses `{% block %}` or `{% partial %}`.
- Objects by number of files: `settings`, `section`, `block`, `closest`, `request`, `shop`, `cart`, `localization`, `routes`, `template`, `form`, `product`, `collections`. The private theme also reads `metaobjects` and calls `.value` 321 times, against 72 in Horizon, so most of its own logic depends on custom data.
- Of the property names in Shopify's list, the three themes read 217. That is the size of a useful sample store.
- Settings that point to something in a store are few: 32 filled ones in the private theme, 15 in Horizon, 3 in Dawn.

### How well Shopify documents the parts
- source: shopify.dev, each page as Markdown; accessed 2026-12-23
- kind: statement
- With exact output: all types of [`form`](https://shopify.dev/docs/api/liquid/tags/form), 43 of the 46 filters (not `payment_terms`, `applicable_disclosures` and `login_button`), the wrapper around [sections](https://shopify.dev/docs/storefronts/themes/architecture/sections/section-schema) and [blocks](https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/schema), and the JSON template's [`wrapper`](https://shopify.dev/docs/storefronts/themes/architecture/templates/json-templates).
- With rules but little output: [`content_for` and static blocks](https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/static-blocks), [`closest`](https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/dynamic-sources), what a [setting without a value](https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings) gives for each type, [escaping in translations](https://shopify.dev/docs/storefronts/themes/architecture/locales/storefront-locale-files) and the fields of [`paginate`](https://shopify.dev/docs/api/liquid/objects/paginate).
- Not described: what `content_for_header` prints ("You shouldn't try to modify or parse" it), what app blocks print, how a metafield turns into rich text in a dynamic source, and whether a setting hidden by `visible_if` keeps its value.
- `settings_data.json` can hold the name of a preset in `current` instead of values. Dawn does.

### A way to save real store data in Liquid's own form
- source: https://shopify.dev/docs/api/shopify-cli/theme/theme-console ; accessed 2026-12-23
- kind: statement, not tried
- evidence: `--script-file`: "File containing one Liquid command per line. Evaluates the commands and exits." `--url`: "The url to be used as context". `--json`: "Output the result as JSON".
- note: Shopify's own engine would print the values, so nothing has to be translated from the Admin API's names, units and types. Limits on size and on what it may print are unknown.

### What rendering would have caught in one theme's history
- source: the 92 defects recorded for the private theme, read one by one from their descriptions
- kind: judgement. It replaces the earlier "roughly 20" by its parts.

| Kind | Defects | Who would report it |
| --- | --- | --- |
| A filter given the wrong kind of value, which prints an error on the page | 1 | page rendering |
| Text escaped twice, or not at all in an attribute | 3 | checks on the rendered HTML |
| Something disappeared from the page by accident | 1 | comparing two runs |
| Wrong logic, wording, dates or links | 12 | only a test that says what's expected |
| A name that nothing sets | 2 or 3 | Shopify's own static check in most cases |
| Layout, scripts, contrast, computed CSS, image sizes, settings | the rest | a browser, a store or a person |

- note: about half of the 12 were in sections, blocks or templates, which tests for snippets alone don't reach.
- note: the list holds only mistakes that were committed. Those fixed while writing, which quick rendering is for, were never recorded, so it can't show what this saves.

### The engine passes unknown filters through
- source: https://github.com/Shopify/liquid/blob/v5.14.1/lib/liquid/strainer_template.rb
- kind: source-code
- evidence: without `strict_filters`, `invoke` returns `args.first` for a filter it doesn't know. The value goes on unchanged and nothing is reported.

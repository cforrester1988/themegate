# Can property names be checked? A Rust probe

Run here on 2026-12-23. Source: `../prototype/property-check.rs`, 48 very dense lines on top of Shopify's `liquid-parser` and `liquid-ast` 0.2 and its `objects.json`.

It follows names through `assign`, `for`, `{% doc %}` parameters and settings, then reports a property its object doesn't have.

| Theme | Files | Named property reads | Checkable | Reported | Time | Memory |
| --- | --- | --- | --- | --- | --- | --- |
| Horizon `4a79bff` | 285 | 5,680 | 68% | 81 | 0.07 s | 8 MB |
| Dawn `ff017e5` | 90 | 6,157 | 73% | 57 | 0.05 s | 8 MB |
| A large customised theme (earlier version of the probe) | 379 | 7,635 | 60% | 133 | 0.08 s | not measured |

"Checkable" is the share of reads where a misspelling would be reported.

### Settings alone: 26 reports, 26 correct
- kind: measured. Every report was compared with the theme's schemas: none of the 26 names is defined.
- Horizon 22, Dawn 4, out of 2,958 reads of settings. Theme Check reports none of them.
- This needs one more step than reading the file: a snippet given its own `settings` argument by a caller is left alone.
- It covers global, section and block settings. In a section, a block setting passes if any of the section's own block types defines it; sections that use shared theme blocks were skipped.
- Horizon `sections/hero.liquid:486-488` prints `border`, `border_width` and `border_opacity`, which don't exist, so the CSS comes out as `--hero-border-width: px`.
- Horizon `blocks/add-to-cart.liquid:20` prints `settings.button_text_case`. The settings are named `button_text_case_primary` and `_secondary`, so the variable is always empty.
- Horizon `snippets/color-palette.liquid:221`, `snippets/meta-tags.liquid:87`, `blocks/price.liquid:17,26,30`, `blocks/sku.liquid:18,27,31`, `sections/quick-order-list.liquid:28,36` and six more lines read settings that were renamed or removed.
- Dawn `templates/gift_card.liquid:10` prints `settings.color_background` as the browser theme colour. `layout/theme.liquid:139` and `layout/password.liquid:81` print `settings.media_padding`. `sections/main-search.liquid:273` tests `product_show_vendor`.

### Object properties: useful, but not clean yet
The other 59 (Horizon) and 53 (Dawn) reports are about objects, and most are wrong for the reasons below.

### Where it was wrong, and why
- Gaps in Shopify's own object list: `line_item.index`, `variant.instructions`, `store_availability.available_without_transfer`, `search.products_count`. A real tool needs a small list of corrections.
- Its own simplifications: `form.errors`, a color's `rgb`, `article.image`'s fields and `recommendations.products` were treated as plain values.

### What it doesn't show
- An earlier, similar test on a mature theme found about 70 reports and one harmless leftover. Finished code has few live misspellings; the value is while writing, and when a setting is renamed.
- Of 92 recorded defects in that theme, static rules would clearly have caught 8 and rendering roughly 20 (judgement).

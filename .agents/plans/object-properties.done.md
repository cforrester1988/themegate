# Object properties (roadmap 8)

Status: done, merged in da8d55e. Both checks are off by default (D37)
Repository: themegate · Branch: `feature/object-properties` from `main`
Verified against: the property probe on Horizon and Dawn, 2026-12-23
Specs: checks.md (CK3, CK4, CK12 to CK15)
Integrate: automatically, once the checks and review pass

## Goal
`product.titel` is reported instead of printing nothing. The risk is noise: most of the probe's 112 reports on objects were wrong, and a check that's usually wrong gets switched off and takes the good ones with it.

## Requirements
- R1 Two checks with the same code. `UnknownProperty` reports a property that a section, a block, `forloop`, a text, a number, a boolean or a list doesn't have, apart from `size`, `first` and `last` where Liquid allows them. `UnknownObjectProperty` does it for every other Shopify object, and for a name that can hold one. No read is reported or counted by both.
- R2 Several possible types: reported only if none of them has the property.
- R3 Unknown stays quiet: anything the type model calls unknown is counted, not reported.
- R4 Hint: the closest property of the same object, one typing mistake away at most, or `.settings.x` when the schema of the section or block has that setting. In a section with several types of blocks, all of them have to have it.
- R6 Coverage is printed as CK15 says, and is in the JSON.
- R5 Both are off by default. `UnknownProperty` would have gone on if a fresh count (A8) had shown at most 1 wrong report in 20. The user decides after the trial, and Progress lists what changes then.

## Acceptance criteria
- [x] A1 Real mistakes (R1, R4): `product.titel`, `item.product.vendr` in a cart loop, and `.width` on a text are reported with a sensible hint. Shown by: tests.
- [ ] A2 Precision, the first count, before the split: on Horizon, Dawn, Skeleton and one other public theme, every report is looked up by hand in Shopify's documentation, and fewer than 1 in 20 is wrong. With fewer than 20 reports in all, none may be wrong. With none at all it stays off, because nothing was shown. Shown by: a table with every report and its verdict in Progress, without theme code.
- [x] A3 The private theme: the same count, kept in the local log. Shown by: the totals.
- [x] A4 Properties that exist but aren't in Shopify's list (R1): each one found goes in the corrections file with proof, never in an exception inside the check. Shown by: the file.
- [x] A5 Several types (R2) and unknowns (R3). Shown by: tests.
- [x] A7 Coverage (R6): the share is printed with the check on and absent with it off. Shown by: a test.
- [ ] A8 Precision of `UnknownProperty` alone (R5): a verifier who didn't build it counts its reports on public themes that neither has seen. At most 1 in 20 is wrong. There's no round after that: if it fails, both checks stay off. Shown by: the totals. **Not passed:** 10 right, 0 wrong, 4 doubtful on 100 themes, too few to show it.
- [x] A6 Speed: the overview's limits hold with the check on. Shown by: timed runs.

## Out of scope
- Metafields and metaobjects: anything under them is unknown here.
- A property that's allowed but empty on this page.

## Decisions
- P1 The 1 in 20 comes from the user's first plan. Above it, people stop reading a linter's output.
- P2 The fourth theme is a public one not made by Shopify, with a licence that allows reading and running tools on it. It's downloaded like the others and named in the overview with its commit.
- P3 Proof for a correction is Shopify's documentation, a Shopify staff reply, or Shopify's own published theme that depends on the property.

## Open decisions
None.

## Boundaries
No store is used to settle a doubtful property. If the documentation doesn't settle it, it goes in the corrections file as unknown.

## Checks
- The project's check command, the reference-theme test and the parity script pass.

## Steps
1. The check on the small themes (R1 to R4, R6, A1, A5, A7).
2. Choose and download the third and fourth theme, and look up every report (A2, A3).
3. Fix the type model or the corrections file and count again, two rounds at most (A2, A4).
4. Split the check in two after the count on unseen themes (R1, R4), and count once more (A8).
5. Turn it on, or leave it off and record why in the decisions log and the checks spec (R5, A6).

## Progress
Built as two checks, both **off by default**, and merged that way: A8 isn't passed. Anyone can turn them on in `.theme-check.yml`, as `docs/checks.md` says.

### Count on 100 unseen themes, after the split
The form of `UnknownProperty` was chosen on the 58 themes below, so those can't prove that it's precise. A verifier who didn't build it then counted at bb43e2b, on 100 other public themes chosen by a rule written down first.

| `UnknownProperty` | Right | Wrong | Doubtful |
| --- | --- | --- | --- |
| 14 reports | 10 | 0 | 4 |

None is wrong, but 14 reports are too few to show at most 1 wrong in 20: that takes about 60 without a wrong one. Only 37% of the reads could be judged at all.

The 4 doubtful ones had one cause. A snippet had `x | default: y`, no file passed `x`, and gate took it for `y` alone. It's unknown now. A second run on the nine themes with reports gives the 10 right ones and none of the 4. The other 91 weren't run again.

What would settle it is reports on real work, such as those of the [trial](theme-trial.md) with the check turned on. The user decides after the trial whether it goes on by default. That then takes:
- `is_on_by_default` in `src/check/unknown_property.rs`, and the two outputs in `tests/check_command.rs` that fail then.
- `docs/checks.md`, the sentence in `docs/output.md` that `UndefinedSetting` is the only one on, `specs/checks.md` and D37.
- `specs/rendering.md`, the table's row for `UnknownProperty`, and R7 of page-rendering.
- `roadmap.md`, row 8 and the current state.
- Here: R5, A8 and the start of Progress.

### Count on 58 unseen themes, before the split
A verifier who didn't build the check chose the themes by a rule written down first, and looked up every report.

| Read from | Right | Wrong | Doubtful |
| --- | --- | --- | --- |
| section, block, `forloop`, text, list, number | 36 | 0 | 4 |
| `form` | 0 | 97 | 4 |
| other objects | 20 | 48 | 64 |
| Total, 273 reports | 56 | 145 | 72 |

All the wrong ones came from four gaps in Shopify's list: what a localization form holds (97), `customer.new_address` (30), `shop.checkout` (17) and `shop.address.country_upper` (1). They're corrected. The first line of the table is now `UnknownProperty`, and its 4 doubtful ones, `handle` and `total_count` of a tag, are unknown.

The themes: Shopify/Timber `c51ffcc`, uicrooks/shopify-foundation-theme `4ba5244`, lucidnz/bootstrapify-1 `b36ab7f`, montalvomiguelo/hydrogen-theme `a0cf226`, james0r/slayed `c36f7b5`, Hujjat/shopify-sunrise `9cb5783`, cam/Shopify-Theme-Framework `1465e4e`, mattmurphy1228/theme-parfum-und-beauty `5392c05`, joselgomezc22/zoe-store-theme `205be01`, WilliamWallbaum/Advanced_Flex `a77cd69`, flow-nutrition/shopify-store-cz `897ceb5`, AydenMusles/rumblebros-theme `9c1cb68`, akidsbookabout/library `c4946c2`, anupama4you/zeil `e16af58`, jaredkc/shopify-starter-theme `027a868`, ColorlibHQ/Fashe `9306b1a`, jasewarner/gulp-shopify `5467a8b`, VienDinhCom/bootstrap-shopify-theme `d50e884`, polidario/Elizabeth_Clean `970ecae`, the-couch/slater-theme `d2cce8b`, russellbentulan/candle-rings-shopify-theme `dbd8812`, andommar/olila-theme `fd099e1`, mattbarb93/said-store-shopify-theme `41cde6a`, AUAUST/clients-margotleveque-shopify-theme `ab3599b`, CAWSCIT/shopify-theme `824abf9`, vishalyadav247/Ickle-Bubba-Theme `b327e3d`, lovelyblacksheep/Jewellery-store-shopify-theme `460573c`, webhouse-digital/concept-n-theme-2.0 `da997ac`, TrellisCommerce/shopify-tailwind-starter-base `74b6e6b`, aghaeian/umi-store-theme `aac91d0`, Bmoore4452/ChristCenteredCrafting `71f794e`, sohanakhatun/shopify-theme-store `7223a26`, isha-k/HyperFlow `e3aa1f4`, nnaemek2/Origan-Organic-Food-Store-Shopify-2.0-Theme `8553f54`, nnaemek2/Freshio-Organic-Food-Store-Shopify-Theme `74c365b`, Christianssantana/amgmedical-stockmart `216ac00`, CD-Marketing-and-Promotions-Dev/EVM-Rebuild `9039f9c`, Philight/xotix-designs-v2 `c888818`, hiten996/Hetal-s-Impact-Theme `69acf75`, dswalla/dswallalala `968ee73`, ChrisADrake/Star-Society-Demo `2aafecd`, GuillermoCasanova/good-times-theme `214f03c`, ZUNZET17/organik-life `344fb45`, ShopHeck/ourcoordinates `18d23c2`, Sukesh83743/Shopify-Code `d3dbfa7`, Terkom/Warehouse-2.0-Shopify-Theme `d7262f1`, skyddyyu/dwell-official-theme `501488d`, ndstryllc/iconic-techniques-shopify-theme `4113093`, elix0lab/elix-labs-shopify `b88cbd3`, G-Town/kubeko-webstore `166b377`, ibrahimahmed/ashlyn-concepts-shopify-theme `50eb606`, Harshil258/reelshop-shopify-theme `3394a92`, DegirmenciOmer/Development-Theme-Omer `ca46294`, jpulidev/Shopify-client-theme `b936d50`, joseatrejos/simple-shopify-theme `b88d4fa`, bstonedev/jewellery-theme `6bd9959`, Hymanstech/legacy_shopify_theme `7ec6d49`, supergreenlab/shop.supergreenlab.com `2c4cb9b`.

### First count, before the split
45 reports on the four public themes, none of them surely right. With the gaps corrected there were none left.

| Theme | Reports, first count | Wrong | Doubtful | Reports, second count | Reads checked, both checks |
| --- | --- | --- | --- | --- | --- |
| Horizon | 30 | 27 | 3 | 0 | 2,645 of 4,258 (62%) |
| Dawn | 15 | 10 | 5 | 0 | 3,617 of 4,748 (76%) |
| Skeleton | 0 | 0 | 0 | 0 | 140 of 147 (95%) |
| KS BootShop | 0 | 0 | 0 | 0 | 1,239 of 1,585 (78%) |
| The private theme | 34 | 28 | 6 | 0 | 3,220 of 5,946 (54%) |

`UnknownProperty` alone could check 46% of 2,976 reads on Horizon, 57% of 2,573 on Dawn, 61% of 18 on Skeleton, 68% of 1,090 on KS BootShop and 38% of 4,332 on the private theme. Its share is lower because it counts the reads from things that aren't known. `UnknownObjectProperty` is at 97 to 100%, which says little for the same reason.

Every report on the public themes. None of the properties is in Shopify's list or reference under that name.

| Property | Where | Reports | Verdict |
| --- | --- | --- | --- |
| `rgb` and `alpha` on a text | Horizon `snippets/contrast-override.liquid` 52, 74, 93, 110, 149, 152, 159, 161 to 163, 174 to 177 | 14 | wrong: declared `{string}`, but callers pass a color |
| `recommendations.performed` | Horizon `blocks/product-recommendations.liquid` 46, 74, 84, `sections/product-recommendations.liquid` 43, 75, 84; Dawn `sections/main-product.liquid` 544, `sections/related-products.liquid` 30 | 8 | wrong: both themes show nothing without it. The reference only has `performed?`. |
| `predictive_search.resources.queries` | Horizon `sections/predictive-search.liquid` 33, 41, 45, 103; Dawn `sections/predictive-search.liquid` 4, 12, 18, 29, 253, 254 | 10 | wrong: both list the suggestions with it, and the reference of the Ajax API has it |
| `shop.features` | Horizon `blocks/follow-on-shop.liquid` 1; Dawn `sections/footer.liquid` 239 | 2 | wrong: the button depends on it |
| `cart.checkout_fees_enabled` | Horizon `snippets/tax-info.liquid` 10 | 1 | wrong: it chooses between two sets of texts |
| `block.blocks` | Horizon `blocks/_carousel-content.liquid` 2 | 1 | wrong: the number of slides comes from it |
| `form.send_on` | Dawn `snippets/gift-card-recipient-form.liquid` 184 | 1 | wrong: it fills in the field again after an error |
| `section.shopify_attributes` | Horizon `sections/footer-utilities.liquid` 12, `sections/logo.liquid` 69, `sections/product-recommendations.liquid` 45 | 3 | doubtful: it may print nothing, and nobody would notice |
| `collection.results_count` and `.terms` | Dawn `sections/main-collection-product-grid.liquid` 83 and twice in 86 | 3 | doubtful: looks copied from the search page, where both exist |
| `search.all_products_count` | Dawn `sections/main-search.liquid` 191, 196 | 2 | doubtful: looks copied from the collection page |

- A1, A5: tests in `src/check/property_reads.rs`. A7: `tests/own_checks.rs`. A3: the totals above; the list is in `target/scratch/private-reports.md`.
- A2: not passed. 37 of 45 wrong in the first count, nothing to judge in the second. A test keeps the four themes at no reports. A8: not passed, see above.
- A4: `corrections.json`. A missing property without proof has a `doubtful` field and is unknown, so it isn't counted as checked. `form` is there as an object whose list isn't complete: any property that Shopify doesn't document is unknown.
- A6: with both checks on and off in turns, ten runs each, best and median: Horizon 0.75 and 0.87 s (off 0.69 and 0.73), 86 MB; Dawn 0.45 and 0.54 s (0.39 and 0.42), 76 MB; the private theme 0.89 and 0.99 s (0.73 and 0.78), 94 MB. Other work ran on the machine.
- What it found before the split: with `title`, `price`, `handle` and `featured_image` misspelled all over copies of the four themes, it reported 263 of 563, and nothing else. That shows that it works, but not how often a report on real code is right.
- Before the split, Shopify's newest object list (`40f966f`) gave no reports on the five themes either, and Shopify's CLI 5.2.4 gave the same findings for Horizon with and without an `UnknownProperty` block.

For the next check that uses types: `own_check.rs` has `uses_types` and `is_on_by_default`, `OWN_CHECKS` in `runner.rs` is the list, and `theme.types` holds every property read with its owner, answer and place.

Calls made by the implementer:
- The fourth theme is KS BootShop by KondaSoft (MIT), chosen before the check ran on it because it's a whole, maintained theme.
- Reads of settings themselves aren't counted here, since `UndefinedSetting` does. That's why the shares are lower than in type-tracking.
- A hint is at most one typing mistake away, where a swap of two letters counts as one, or `titel` wouldn't suggest `title`. Two mistakes gave `range_max` for `range_min`. The hints of `UndefinedSetting` follow the same rule. `image` still suggests `images` on a product: that's one letter, and it's a likely slip.
- A `{string}` parameter is unknown, because Horizon passes colors in them and reads their `rgb`. That costs 14 reads on Horizon, 0 on Dawn and 15 on the private theme.
- A boolean belongs to `UnknownProperty`, like a number. Reads from something unknown are counted there too, since they have to be counted somewhere and it's the check meant to be on.
- On an object, `x` is unknown where Shopify's list has `x?`, and the other way round, and so is `empty?` on any but the cart: the code behind the objects isn't public. On a text, a number, a boolean or a list `empty?` is reported, because Liquid's `variable_lookup.rb` gives `nil` there.
- In a snippet or block, a name that nothing in the file sets is unknown, and stays so through `default` and `if`, because a caller can pass it. That leaves 24 more of 10,700 reads unjudged on the four public themes, and 8 of 5,900 on the private one.
- `forloop.name` is in the corrections file: Liquid's code has it. The rest of `forloop` and all of `tablerowloop` are as in Shopify's list.
- Names that differ only in digits, such as `text_1` and `text_3`, give no hint, also in `UndefinedSetting`.
- Tags are an object `tag` of their own, without known properties: Shopify's older documentation gives them a `total_count`, so they aren't plain texts. That's proven for articles only and assumed for the others, `current_tags` included.
- The share is printed after the numbers of every check of ours, and the JSON has a new field, `checked`.
- `code_line.rs` read each file to its end for every place. That made the check cost about 0.25 s, and now it's about 0.1 s. The output is the same.
- Without Shopify's list, or with one in a form that gate doesn't know, these checks don't run and the run ends with code 2. In the second case Shopify's findings are kept.

Known limits:
- A property that Shopify's list lacks is reported in any theme that uses it. That's the main reason for keeping `UnknownObjectProperty` off.
- `collection.products.empty?` and the like are reported, and it isn't settled that this is right. Liquid answers only `size`, `first` and `last` on a plain list, but what Shopify's own list of products answers isn't public. The 100 themes have no such read, and neither has the history of Shopify's own themes.
- Only 37% of the reads that `UnknownProperty` counts on the 100 themes could be judged. No report says nothing about the rest.
- A misspelled property that is also in the corrections file as doubtful stays unseen.

## Review
The first review, of 49a2552, wasn't ready. Fixed: `product_option_value.size`, a read that can come from two kinds of settings, "a list or a list", the text hint on `{string}`, doubtful corrections that looked proven, the message for a list in another form, and four places that had to be read twice. A test for that message had passed for another reason than it claimed, and now checks the text. Not followed: the message that the list "isn't on this computer" for a list from 2022. It takes a list folder set by hand, because Shopify's library replaces an old copy, and the message gives the real error at its end.

The second review, of 030761a, was close. Fixed: a hint with a variable that isn't set, the name for what `UnknownObjectProperty` counts, `empty?` on texts and lists, `current_tags`, a `doubtful` field that nothing read, two tests that no longer noticed a changed default, hints between numbered names, and the places that had to be read twice. The last fixes came from the count on 100 themes: the doubtful reports, `forloop.name`, and a hint for a setting that only another type of block has.

## References
- `research/corpus/types.md` lists where the probe was wrong. Its own shortcuts for `form.errors`, colours, `article.image` and `recommendations.products` caused some of it, and the port shouldn't have them.

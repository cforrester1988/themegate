# Page rendering (roadmap 23)

Status: steps 1 and 2 in `main` since 2026-12-24; steps 3 and 4 are built and reviewed on `feature/whole-pages`, and the findings are fixed
Repository: themegate · Branch: `feature/page-rendering` from `main`
Verified against: `main` at `e467471`, counts on the three reference themes, and Shopify's documentation, 2026-12-23. Nothing was rendered, so the times are targets
Specs: rendering.md (RN1 to RN10), findings.md (FN27 to FN29), architecture.md (Adding a module)
Integrate: automatically, once the checks and review pass

## Goal
Someone changing a theme, or their coding agent, runs `gate render` and learns within seconds whether any page now prints an error. Today that comes out in the preview at the end, when it's slow to fix. The user asked for it, as a first pass that comes before Shopify's preview. It fails if a page looks fine because the broken part couldn't be rendered, or if it's too slow to run after each edit.

## Requirements
- R1 `gate render` renders every section of every JSON template with its real settings and blocks, and every Liquid template. Layouts and section groups are rendered once per kind of page, since headers read which page they're on. It needs no test files and no setup.
- R2 Named files: `gate render <file>...` renders only what uses those files: sections, blocks, snippets, templates and layouts by following the theme, and an asset only where it's printed inline. A file under `config/` or `locales/` renders everything.
- R3 Settings get their value as on Shopify: from the template or `settings_data.json`, whose `current` can also name a preset, then the schema's default, then the documented default for the type.
- R4 A section that no template uses is rendered once, from its schema's first preset or its defaults. That's about half of a theme's section files.
- R5 Page parts as the table in rendering.md, with stand-ins as RN9.
- R6 Each kind of template gets the matching object from the sample store: a product template a product, `list-collections` all collections, and so on. A second template of the same kind gets the same object.
- R7 Findings: `LiquidError` and `MissingTranslation`. `UnknownProperty` and `UnknownObjectProperty` are off by default (D37) and count only when the theme's config turns them on. The same place found on several pages is one finding that lists the pages.
- R8 An honest end (RN1, RN4): the summary gives the number of sections, the share of output tags with a known value, the causes of the rest and the stand-ins. An unknown value never fails a run.
- R9 `--output <folder>` writes one HTML file per section and layout. It only writes to a folder that's new, empty or its own.
- R10 A section that runs too long is stopped and named, and the run isn't finished.
- R11 JSON, exit codes and the fail level work as for `gate check`.
- R12 A page in `docs/` explains what a clean run proves, and how a coding agent uses it: the changed files after an edit, the whole theme before handing over, then Shopify's preview.

## Acceptance criteria
- [x] A1 Page parts (R1, R3, R5, R6): a small theme with nested and static blocks, `closest`, a dynamic source, a section group, a Liquid template, a form, a paginated list, a setting of each kind without a value, a `current` that names a preset a second product template and `list-collections` gives the expected HTML. Shown by: a test.
- [x] A2 Planted mistakes (R7): a filter given the wrong kind of value, a translation key put together from a variable, a division by a setting that is 0, and a broken `liquid` setting in a template are each reported with file, line and page, and one mistake seen on two pages is one finding that lists both. Shown by: tests, which also show that `gate check` finds none of the first three.
- [x] A3 Named files (R2): a snippet used by one section, one used by the layout, a locale file, an SVG and a stylesheet. An existing file that nothing uses gives code 0 and says so; one that doesn't exist gives code 2. Shown by: tests.
- [x] A4 Unused sections (R4): with a preset, without one, and with a preset that names a missing block. Shown by: tests.
- [x] A5 Unknown parts (R5, R8): an app block, `content_for_header` and a market's own section group are counted by name, and the rest of the page renders. Shown by: tests.
- [x] A6 Real themes (R1, R7, R8): Horizon, Dawn and the private theme run to the end. Every finding is looked up by hand, and fewer than 1 in 20 is wrong. Horizon's and Dawn's are recorded as test data, the private theme's in the local log. Shown by: a table of counts in Progress. Rough target for the share in R8: 90%.
- [x] A7 A real mistake from the past (R7): the one recorded defect where a filter got the wrong kind of value is reported on a copy of the commit before its fix, and not after it. Shown by: the local log.
- [x] A8 Speed: the whole private theme in 10 seconds and one edited section in 3, with the engine's start. `gate check` stays as fast as it was. Shown by: timed runs.
- [x] A9 Two runs (R9): the same bytes twice. After a change in one snippet, `diff -r` names exactly the sections that use it. A folder with other files in it is refused. Shown by: tests.
- [x] A10 Reports (R10, R11): a clean run, an error, an unknown filter, an endless loop, and a template that can't be read or names a missing section give codes 0, 1, 0, 2 and 2 and the right JSON. Shown by: tests.
- [x] A11 Documentation (R12): its examples are the program's own output. Shown by: a test.

## Out of scope
- A storefront server, a browser, JavaScript, checkout, a cart that changes.
- States such as sold out, a second language, metafields and a theme's own data: [sample-store](sample-store.md).
- Checks on the HTML itself: [rendered-html](rendered-html.md).
- A command that compares two runs, approved copies of pages, and the baseline.
- Fetching or reading data saved from a store.

## Decisions
D29, D31 to D35 from the decisions log.
- P1 Sections, not pages, are the unit. In the private theme half of all snippets are used on every page, yet of its last 125 commits with Liquid, 79 touched five sections or fewer and nothing the layout renders itself. So one edit usually means a few renders instead of 24 pages.
- P2 Rust reads the theme, fills the settings, chooses the data and decides what to render. Ruby gets the finished values and prints. Then nearly all of it is in one language, and only the printing has to match Shopify.
- P3 The times in A8. 10 seconds is what Shopify's own check takes on the same theme, and people run that at the end of a piece of work. 3 seconds is the engine's start, about 1, plus 2 for a few sections. Both are rough until step 1 has measured them.
- P4 A named file that nothing uses isn't an error: a new snippet is written before its first use.
- P5 If the 10 seconds can't be met, section groups are rendered for the home page and a product page only, before anything else is cut.
- P6 Changed output is a folder of HTML per section and an ordinary diff (R9). Approved copies in the theme's repository would turn one edit of a shared snippet into dozens of changed files, which people then approve unread. A command of our own comes only if the diff turns out awkward. Decided by the orchestrator, unattended.
- P7 Pages come before [theme-tests](theme-tests.md) (D39).

## Open decisions
None.

## Boundaries
The private theme is read by path and never changed. Its results stay in the local log, as `.agents/local.md` says. Nothing contacts a store.

## Checks
- The project's check command, the engine's scoring job and the reference-theme test pass.
- By hand: the summary of a run on Horizon, read by someone who hasn't seen the plan, who then says what a clean run proves.

## Steps
1. One JSON template with sections, blocks and settings, first on a small theme, then all of the private theme, timed (R1, R3, R10, A1, A8). If the whole theme takes over 30 seconds or one section over 10 after loading only the files that are used, stop and ask.
2. Findings, unknown parts and the summary, with `--format` and the exit codes (R7, R8, R11, A2, A5, A10). This is worth merging by itself.
3. Section groups, layouts, Liquid templates, unused sections, forms and pagination (R4 to R6, A1, A4).
4. Named files, the output folder and the documentation (R2, R9, R12, A3, A9, A11), then the real themes (A6, A7).

If it doesn't fit one session, merge after step 2 and do the rest on a second branch, `feature/whole-pages`, before [theme-tests](theme-tests.md) starts.

## Progress
All steps are built: `gate render` renders the sections of the JSON templates, Liquid templates, layouts with their section groups and static sections, and the sections that no page has. With step 4 there are named files, `--output` and [docs/render.md](../../docs/render.md). Shopify still has no local renderer of its own.

- A1: `src/core/page/tests.rs`, `src/core/page/whole_page_tests.rs`, and for forms and pagination `src/core/engine/page_tag_tests.rs`.
- A2, A5, A10: `tests/render.rs`.
- A4: `a_section_that_no_page_has_is_rendered_from_its_preset` in `whole_page_tests.rs`.
- A6: no findings and no warnings on Horizon, Dawn and the private theme, so there's nothing to look up.

| Theme | Templates | Layouts | Sections on pages | Unused sections | Output tags with a known value | Undecided conditions and loops |
| --- | --- | --- | --- | --- | --- | --- |
| Horizon | 13 | 2 | 24 | 21 | 17180 of 18929, 91% | 306 |
| Dawn | 13 | 2 | 23 | 25 | 9104 of 9779, 93% | 144 |
| The private theme | 24 | 2 | 57 | 24 | 44103 of 46876, 94% | 516 |

  An output tag of a header or a layout counts for each kind of page it was rendered on. Most of what's unknown comes from sections that only a script asks for (`predictive_search`, a product without a page), from the title, picture and address of other pages than the home page, and from properties of fonts.

The findings of the review of step 3 are fixed, each with a test but the end of a product form in a section.

- A3, A9, A11 and A6 for Horizon and Dawn: `tests/render_files.rs`, and each way to use a file in `tests/render_uses.rs`.
- A7: the recorded defect is one `LiquidError` on the copy from before its fix, and there's none after it. A filter had changed the text of a video's address, and `external_video_tag` refused it. It took a YouTube video among the sample products, and two things that gate now knows: an address with undocumented options is still an address, and an empty list contains nothing.
- A8, the whole theme: the private theme takes 8.6 seconds with four engines (median of 7 runs, best 7.3), with a few other programs running. Taking turns with it, the state before step 3 took 7.9, about its 8.5 on a quiet machine. Beside other builds it's 10 to 13 seconds. After step 4, at the lowered priority of an agent's processes and a load of 3.5 to 5, it takes 11.8 (median of 7 runs, best 10.2). The state from before step 4 took 13.1 (best 9.2) in turns with it, so step 4 doesn't slow it down.
- A8, met: measured by the tester, 5 runs at the lowered priority of an agent's processes and a load of 4.5. The whole private theme takes 8.4 seconds (median, best 7.2), one edited section 0.7 to 1.7, and the header, which is on 11 kinds of page, 2.5.

  Best and median seconds of 5 runs in turns, beside other builds, and the most memory:

  | Engines | The private theme | Horizon | Dawn | Memory, the private theme |
  | --- | --- | --- | --- | --- |
  | 1 | 21.0, 27.7 | 9.9, 12.3 | 4.2, 5.2 | 122 MB |
  | 2 | 15.7, 21.9 | 6.8, 8.3 | 2.7, 3.4 | 170 MB |
  | 4 | 10.1, 12.9 | 4.5, 7.6 | 2.1, 2.4 | 267 MB |
  | 8 | 9.3, 11.0 | 4.0, 5.4 | 2.1, 2.3 | 458 MB |

  Eight engines save about a second and need 190 MB more, so four suit a computer with 8 GB better.
- `gate check` prints the same as before on Horizon and Dawn, as text and as JSON, in about the same time.

Where Shopify's documentation is silent, the value is unknown:
- A setting whose saved value is of the wrong kind, a `select` with a value that isn't one of its options, and a saved setting that the schema doesn't have.
- A text setting without a value is an `empty` object by the documentation, so whether it equals `''` is unknown. Everything else about it is like an empty text.
- A setting saved as `null`, and a color scheme in a theme that has none.
- `section.blocks` beside static blocks, because no page says whether those are among them.
- A resource setting with nothing chosen is `blank`, prints nothing and is an empty loop. As a condition on its own it's listed as undecided and counts as missing.
- Liquid in a setting beyond a plain path, Liquid in the theme's own settings, chosen videos and metaobjects, and `settings`, `section.settings`, `closest` and a color palette by themselves.
- Fonts with more than one word in their family name and whether a font is the system's, the alpha of a color with eight digits, the hue of a gray.
- A section's `index` behind a hidden one, `page_title`, `page_description` and `canonical_url` outside of the home page, `customer` and `order`.

Decided by the user on 2026-12-24: `image_url` without a size gives the address of the whole picture. Shopify's page says that a size is required, but Dawn and Horizon leave it out for `og:image` on every page, and they work.

Calls made by the implementer:
- What no value can change is reported behind an undecided condition too: a misspelled filter, and a file that is missing or can't be parsed.
- A failure of Ruby itself in a tag that read an unknown value counts as unknown, like any other error there. Everywhere else it's a problem of the run.
- `SilentLiquidError` is a check of its own, so a theme can turn it off or make it an error alone.
- The language comes from the name of the default locale file. Of that language only the code is known, so its name is unknown.
- Objects of another kind of page, such as `product` in a cart, are nothing.
- Search results have an `object_type`, as documented, although Shopify's list doesn't name it.
- IDs are made of the names in the template, `template--1__main`, so that two runs give the same. A static block in a loop has the same ID on each turn.
- What was unknown stands in `unchecked` under `LiquidError`, like a check's own gaps.
- A schema that can't be read makes the run unfinished, also when no template uses the file.
- A block file that isn't there, custom CSS and a template's changes for one market are left out and counted by name.
- `{% render block %}` is built for app blocks, because Dawn uses it.

Calls made by the implementer in step 3:
- Work is shared out over at most four engines. Each takes renders of the file it has just rendered first, because it has parsed that already. With four engines that saved 16% of the time on the private theme and 11% on Horizon. A render that failed, or that took more than half of its steps after others in the same engine, is done again alone, so the output doesn't depend on the number of engines or on the computer's cores. An engine may use 256 MB, and 768 MB for the one that runs alone, so that all together stay at 1.5 GB. The largest themes tried need about 70 MB each.
- The engine gets the texts of the page's language only.
- A layout, its groups and its static sections are rendered once for each kind of page and layout. Of several templates of one kind, the one without a suffix stands for all, unless a tag reads the suffix. Horizon has a single `template == 'product'` in a snippet of its layout. Rendering every suffix for that cost 40% more time on the private theme (54.5 seconds of processor time and not 38, and 72,692 outputs and not 46,805), so such comparisons don't count, and `leftOut` says how many templates weren't tried. That departs from what the review asked for, which was to render them.
- The engine says which `section` and `sections` tags ran on a page. A section whose tag didn't run there isn't counted, and one that no page asks for is named as left out. If an unknown value decided that the tag ran, errors in the section are counted and not reported.
- For a Liquid template with a `layout` tag, every layout it names is rendered, and the usual one. The engine says which tag ran.
- A section that is only on a page in a hidden state counts as one that no page has, as with JSON templates, so it's rendered from its preset.
- A layout or section group that nothing asks for is named and not rendered, because it isn't on any page.
- A `section` tag inside a section is unknown, and so is one with anything after the name.
- A section that no page has is rendered on the page that its `enabled_on` names. One with a preset and without limits is rendered on the home page, because a merchant can add it there. For all others the page, its objects and its address are unknown, so a mistake that depends on them isn't reported.
- A layout, section or group that a file asks for and that isn't there makes the run unfinished, as for JSON templates.
- A form or `paginate` tag that can't be read is unknown and no finding, because the page doesn't say what's allowed there. `gate check` reports what Shopify's rules refuse.
- `standard_event_data` of anything but a product, a collection or the cart is unknown. Only a text or a number is an error.

Calls made by the implementer in step 4:
- A file is followed through the text of the theme's files, so a tag in a branch that never runs counts as a use. The engine then says whether a section is on the page.
- Liquid in settings is followed like that in files. A tag that doesn't say which file it means counts as using all that it could.
- `notRun` names the Liquid files that no render came to, because a clean run says nothing about them. It doesn't change the exit code, as with a file that nothing uses.
- Mistakes of a layout that is rendered only to ask it are reported when the wanted section turns out not to be on the page.
- A suffix that is only printed counts like one that is only compared: the page can differ, and `leftOut` says so.
- An unfinished run doesn't touch the folder of `--output`.
- `template contains 'landing'` counts as reading the suffix, because no kind of page has that name.
- A header is rendered without its layout when the layout's tag for it is outside of every condition. Otherwise the layout is rendered too, only to ask it.
- `image_url` with a video is unknown and no error. Shopify's page doesn't list videos, but Dawn does it on every product page with one.
- A run with `--output` replaces all files of the run before, also when it renders only some, so the folder never mixes two states of the theme.
- `--output` keeps a list of its files, `.gate-render`. A folder with any other file or link in it is refused before anything is rendered.

Known limits:
- The ID of a section in a group is made up like the others, `sections--1__header`.
- A theme block that is on no page and in no rendered preset isn't rendered.
- A list in a loop without `paginate` isn't cut off at 50 items. The sample store has no list that long.
- For a run with named files, `standIns` and `leftOut` still describe the whole theme.
- A video address that goes through `split`, `escape`, `strip`, `url_encode` or `capture` is unknown, so a mistake with it isn't found.
- An error in a tag that also reads an unknown value isn't reported. So a changed video address is found when it's in a variable, and not in one chain of filters with undocumented options.
- `section.blocks` counts as known when a static block is only in the Liquid and not saved in the template.
- A name that was set behind an undecided condition is followed in conditions of the same file and through `{% assign b = a %}`, not into loops, snippets or other values.
- An error in a `capture` counts as printed when an output has its exact text. After `escape` or `upcase` it stays a warning.
- A `{% if block %}` in a snippet is unknown when the section has blocks.
- The engine gives a line and no column, so a finding marks the whole line.

## Review
Steps 1 and 2: reviewed twice from the code and tried by hand, with 502 values, 83 planted mistakes and 73 correct snippets on 11 kinds of pages. The findings are fixed or listed above.

Step 3 was reviewed the same way, and its findings are fixed.

Step 4 was reviewed from the code and tried by hand, with 190 files of Horizon and Dawn named one by one and compared with a whole run. What was found, all fixed:
- Liquid in settings wasn't followed for a named file.
- A broken layout hid the section that it should have placed.
- `notUsed` was empty when a config or locale file was named too.
- The type of a static block was missed when it wasn't the first argument, or not written out.
- `..` in the name of a section led out of the output folder, and a link in place of the list was followed.
- A comparison with a word that is no kind of page didn't count as reading the suffix, and printing it was never mentioned.
- An unfinished run replaced the files of the one before.
- The sentence about an unused section group was wrong when an unused layout has it.
- Upper and lower case on macOS and Windows, and a config whose `root` is another folder. The first can't be tested on Linux.
- Six ways to use a file had no test.
- Three places had to be read twice, and `used_files.rs` had two jobs. The reading of the suffix is now `suffix_use.rs`.
- A file could be clean only because none of its code had run (`notRun`).
- The lines for coding agents didn't say what code 0 leaves open, that deleted files give code 2, and that the first run needs a network.
- An unreadable template was also called unused, long names could break the output folder, and a link to nothing had a poor message.
- The sample store had no Vimeo video.
- A snippet for the items of an empty list counted as run, because Liquid loads it anyway.
- `notRun` named the file of a section that was stopped, although it had run.
- A named section group behind a condition that isn't met was missing from `notRun`. A JSON template can't end that way: no tag decides about its sections.
- One step in `used_files.rs` didn't say why it's there.

## References
- [research/corpus/pages.md](../../research/corpus/pages.md): the counts, how well each part is documented, and the 92 defects by kind.
- Before starting, look whether Shopify has released its own local renderer.

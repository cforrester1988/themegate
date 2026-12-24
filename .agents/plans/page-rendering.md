# Page rendering (roadmap 23)

Status: steps 1 and 2 in review on `feature/page-rendering`; steps 3 and 4 follow on `feature/whole-pages`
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
- [ ] A1 Page parts (R1, R3, R5, R6): a small theme with nested and static blocks, `closest`, a dynamic source, a section group, a Liquid template, a form, a paginated list, a setting of each kind without a value, a `current` that names a preset a second product template and `list-collections` gives the expected HTML. Shown by: a test.
- [ ] A2 Planted mistakes (R7): a filter given the wrong kind of value, a translation key put together from a variable, a division by a setting that is 0, and a broken `liquid` setting in a template are each reported with file, line and page, and one mistake seen on two pages is one finding that lists both. Shown by: tests, which also show that `gate check` finds none of the first three.
- [ ] A3 Named files (R2): a snippet used by one section, one used by the layout, a locale file, an SVG and a stylesheet. An existing file that nothing uses gives code 0 and says so; one that doesn't exist gives code 2. Shown by: tests.
- [ ] A4 Unused sections (R4): with a preset, without one, and with a preset that names a missing block. Shown by: tests.
- [ ] A5 Unknown parts (R5, R8): an app block, `content_for_header` and a market's own section group are counted by name, and the rest of the page renders. Shown by: tests.
- [ ] A6 Real themes (R1, R7, R8): Horizon, Dawn and the private theme run to the end. Every finding is looked up by hand, and fewer than 1 in 20 is wrong. Horizon's and Dawn's are recorded as test data, the private theme's in the local log. Shown by: a table of counts in Progress. Rough target for the share in R8: 90%.
- [ ] A7 A real mistake from the past (R7): the one recorded defect where a filter got the wrong kind of value is reported on a copy of the commit before its fix, and not after it. Shown by: the local log.
- [ ] A8 Speed: the whole private theme in 10 seconds and one edited section in 3, with the engine's start. `gate check` stays as fast as it was. Shown by: timed runs.
- [ ] A9 Two runs (R9): the same bytes twice. After a change in one snippet, `diff -r` names exactly the sections that use it. A folder with other files in it is refused. Shown by: tests.
- [ ] A10 Reports (R10, R11): a clean run, an error, an unknown filter, an endless loop, and a template that can't be read or names a missing section give codes 0, 1, 0, 2 and 2 and the right JSON. Shown by: tests.
- [ ] A11 Documentation (R12): its examples are the program's own output. Shown by: a test.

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
Steps 1 and 2 are built: `gate render` renders every section of the JSON templates. Shopify still has no local renderer of its own.

- A1, the part for JSON templates: `src/core/page/tests.rs`. Section groups, Liquid templates, forms and pagination are step 3.
- A2, A10, and the app block and `content_for_header` of A5: `tests/render.rs`. A market's own section group is step 3.
- A6, so far: no findings and no warnings on Horizon, Dawn and the private theme.

| Theme | Sections | Templates | Output tags with a known value | Undecided conditions and loops |
| --- | --- | --- | --- | --- |
| Horizon | 19 | 12 | 3016 of 3304, 91% | 87 |
| Dawn | 18 | 12 | 1543 of 1674, 92% | 53 |
| The private theme | 52 | 23 | 14323 of 15335, 93% | 226 |

  Following names that were set behind an undecided condition adds 16, 2 and 56 of those. No error on the three themes is held back by one.

- A8, for JSON templates only: the private theme took 8.5 seconds on a quiet machine with an earlier state of the branch. The final state was only timed beside other builds: 9 to 13 seconds at best, 45 at worst. Horizon takes about 4 and Dawn 3. The slowest section alone takes 1.4 seconds with the engine's start. The 10 seconds leave no room for step 3, which adds layouts, section groups and unused sections. Sections are rendered one after the other on one core, so sharing them out over several engines is the first thing to try, before P5.

- `gate check` prints the same as before on Horizon and Dawn, as text and as JSON, in the same time.
- Most of what's unknown is the tags `form` and `paginate`, which step 3 builds, `line_item.index`, and the filter `applicable_disclosures`.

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

Known limits, for `feature/whole-pages`:
- `wrapper` and `layout` of a JSON template aren't read yet.
- `gate render` takes a theme's folder only, no files (R2), and its help says so.
- `section.blocks` counts as known when a static block is only in the Liquid and not saved in the template.
- A name that was set behind an undecided condition is followed in conditions of the same file and through `{% assign b = a %}`, not into loops, snippets or other values.
- An error in a `capture` counts as printed when an output has its exact text. After `escape` or `upcase` it stays a warning.
- `standard_event_data` in Horizon's predictive search gets an article and a page on the search template. That only matters once sections are rendered that no template uses.
- A `{% if block %}` in a snippet is unknown when the section has blocks.
- The engine gives a line and no column, so a finding marks the whole line.

## Review
Steps 1 and 2: reviewed twice from the code and tried by hand, with 502 values, 83 planted mistakes and 73 correct snippets on 11 kinds of pages. The findings are fixed or listed above. Steps 3 and 4 get their own review.

## References
- [research/corpus/pages.md](../../research/corpus/pages.md): the counts, how well each part is documented, and the 92 defects by kind.
- Before starting, look whether Shopify has released its own local renderer.

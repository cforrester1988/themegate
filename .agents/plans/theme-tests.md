# Tests for theme code with Vitest (roadmap 16)

Status: ready, starts when watch-option (27) is done
Repository: themegate · Branch: `feature/theme-tests` from `main`
Verified against: `main` at `9d129a6`, npm's and GitHub's figures of 2026-12-24, Vitest 5.1.2's documentation, and a throwaway trial on a copy of Dawn (see Trial)
Specs: rendering.md (RN3, RN6), overview.md, architecture.md (AR6, Scripts); a new `specs/tests.md` when it's merged
Integrate: automatically, once the checks and review pass

## Goal
A theme developer writes tests for Liquid in the same framework, and the same file if they like, as tests for the theme's JavaScript. A test says what a snippet, block or section gets, and what the HTML must then contain. This catches wrong logic, which `gate check` and `gate render` can't see: 12 of the 92 defects recorded for the private theme needed someone to say what was expected. It fails if a test can pass on output Shopify wouldn't produce, or if so many snippets can't be tested that nobody bothers.

## How it works
`gate` renders and Vitest does the rest (D40). There's no `gate test` command, no case files and no approval command of our own.

A test looks like this:

```js
import { expect, test } from 'vitest';
import { render, sample } from 'themegate/test';

test('a sold-out product is marked as such', async () => {
  const shirt = sample('product', 'linen-shirt', { available: false });
  const price = await render('snippets/price', {
    variables: { product: shirt },
    accept: ['money with nothing'],
  });

  expect(price.document.querySelector('.price').classList).toContain('price--sold-out');
});
```

`render()`, `sample()`, `variables`, `accept`, `html` and `document` are settled names. This product has no old price, but Dawn's snippet formats one anyway, and Shopify doesn't document what that prints. The test isn't about it, so it accepts the gap by name. The names for settings, blocks, page, language and date are the implementer's, in the words a JSON template uses where there is one.

The parts:

```
Vitest ── runs the tests, compares, watches files, reports
  └─ themegate/test ── a small JavaScript file: render() and sample()
       └─ gate ── one process per Vitest worker, one line of JSON per render
            └─ Shopify's Liquid engine, filters and sample store (built, items 15 and 24)
```

The trial below showed that this works for snippets. Why Vitest, and what it was compared with, is at the end under Comparison.

## Requirements
- R1 One engine per worker and theme: `gate` gets a command that reads the theme once and then answers renders, one JSON line each, until its input closes. It uses the engine that stays open from [watch-option](watch-option.md) (P5). It's for `themegate/test` only, so the help doesn't list it, and its format can change in any version. It ends with the process that started it.
- R2 `themegate/test` gives `render()` and `sample()`, for snippets, blocks and sections. It has type declarations and no dependencies, and doesn't import Vitest.
- R3 The theme is the folder that the tests run in, or the one in the environment variable `THEMEGATE_THEME`, which a Vitest config can set. The `gate` program is the one installed with `themegate/test`, and one of another version is refused.
- R4 Data as RN6: `sample()` takes an object from the sample store or the theme's `tests/store/` by handle and can change single properties. Data written in a test is checked too. A mistake in it names the property, as in `product.compare_at_prize`, and Vitest shows the line of the test.
- R5 A section or block can get settings and nested blocks, in the form a JSON template uses. What's left out gets the schema's default. Page parts are those of `gate render`.
- R6 `render()` fails on a Liquid error, a misspelled name and an argument that's left out, unless the snippet's `{% doc %}` marks that one as optional. Without a `{% doc %}`, a name that nothing sets fails when it's read. Each has the file and line, or the name of the argument.
- R7 `render()` also fails on an unknown value (RN3), with file, line and cause (D41). The message lists the conditions and loops it decided, because the branch that ran is a guess then. `accept` takes exact causes. An accepted value keeps its marker in the HTML, so a test that reads that place still sees the gap. A cause in `accept` that doesn't come up fails, so that old exceptions don't stay.
- R8 The result has `html`, the text as printed, and `document`, to search in. The second comes from the test environment, jsdom. Without one, reading it fails and says which line to add to the Vitest config, while `html` still works. A snippet that prints only table rows keeps them.
- R9 Date, language and currency are fixed as RN10, and a test can change them.
- R10 An edit to a Liquid, locale, settings or store data file reruns the tests in watch mode, and they see the new text.
- R11 If `gate` stops or can't start, the test fails with its message and doesn't hang. A render that never ends is stopped and named, and the next one works.
- R12 Documentation: setting up Vitest in a theme, a config to copy, a first test, approved output with `toMatchFileSnapshot`, a test of Liquid and JavaScript together, a GitHub workflow, and what a passing test doesn't prove. It says to look at approved output before committing it, whoever wrote it, and what accepting an unknown value risks.

## Acceptance criteria
- [ ] A1 First test (R1, R2, R12): in a new folder with a small theme, someone following only the documentation has a passing test, and it fails after the snippet's logic is changed. Shown by: doing it in a fresh folder.
- [ ] A2 Names (R6): a misspelling in the snippet and one in a nested snippet; a required argument and an optional one left out; a snippet without `{% doc %}`. Shown by: tests.
- [ ] A3 Unknown values (R7): an unbuilt filter, a property left out of the data, and a value that's only read in a condition each fail with their cause, the last with the condition's line. Each passes once accepted, with the marker in `html`. A second, unaccepted cause still fails, and so does an accepted one that doesn't come up. Shown by: tests.
- [ ] A4 Data (R4): the sample product with a changed price, a theme's own product, a misspelled property, a text where a number belongs, and a handle that doesn't exist. Shown by: tests.
- [ ] A5 Sections and blocks (R5): a section with two nested blocks and one setting left out, and a block on its own. Shown by: tests.
- [ ] A6 Result (R8): a snippet with only `<tr>` elements, one that prints nothing, and a run without jsdom that reads `html` and then `document`. Shown by: tests.
- [ ] A7 Languages and dates (R9): the same render in English and French, and on two dates, followed by one with the fixed ones. Shown by: a test.
- [ ] A8 Watching (R10): pass, fail and pass again as a snippet is broken and repaired, with shared and with separate workers, and once with a locale file. Shown by: a scripted run.
- [ ] A9 Failures (R3, R11): no engine files, a program of another version, a folder that isn't a theme, a theme file that can't be read, an endless loop followed by a good render, and Ctrl+C, after which no `gate` process is left. Shown by: tests.
- [ ] A10 CI (R12): with `CI` set, missing approved output fails and nothing is written. Shown by: a run.
- [ ] A11 Speed (R1): 100 renders in under a second once the engine is ready, on an idle computer, so that it can run after every edit. Ten test files in shared workers start no more engines than there are workers. Shown by: a timed run on Horizon.
- [ ] A12 Liquid and script (R8, R12): the documentation's example of both runs. Shown by: a test.
- [ ] A13 A real defect (R4 to R7): one of the private theme's 12 is caught by a test on a copy of the files before its fix, and not after. Shown by: the local log.

## Out of scope
- Browsers, layout and screenshots. Vitest can run tests in a browser through Playwright, so that can follow later without a second framework.
- Tests against a store's preview. They would show what Shopify itself prints, but need a store, a login and prepared products. Playwright is the tool for them.
- A command that writes tests, coverage of Liquid lines, and matchers of our own. First see what's awkward in use.
- Adding tests to the private theme. That's a plan in its own repository.

## Decisions
D31, D33, D35, D39, D40 and D41 from the decisions log.
- P1 jsdom and not happy-dom, because npm lists one maintainer for happy-dom and six for jsdom. jsdom 31 needs Node 22.22.2, 24.15 or 26, which the documentation has to say.
- P2 The documented config lets test files share workers (`isolate: false`). Vitest otherwise starts a worker, and so an engine, for each file. The price is that test files in a worker share what they change in JavaScript modules, so the documentation says so and shows how to keep JavaScript tests separate.
- P3 The process ends with its input, so it isn't the background process that AR6 rules out.
- P4 `themegate/test` is plain JavaScript without a build step, in the folder `npm/`, from which [npm-release](npm-release.md) makes the package. Before the release it's installed from that folder.
- P5 The causes of unknown values become something tests rely on. A changed text makes a test fail and never pass, so causes may change between versions, and the changelog names each change.
- P6 Accepting a cause covers every place in that render where it comes up, conditions included. Naming single lines would break with every edit above them.
- P7 This project's own JavaScript tests run in Vitest too, at an exact version with a lock file. They need Node on the computer and in CI. None of these packages is shipped.

## Open decisions
None.

## Boundaries
Starts once [watch-option](watch-option.md) is merged. Nothing is published, and no store is contacted. Horizon's and Dawn's tests stay in the ignored folder because of their licence; committed ones use this project's small themes. The private theme is read by path and never changed.

## Checks
- `python3 scripts/check.py`, which this branch extends to install the locked packages (`npm ci --ignore-scripts`) and run the JavaScript tests, passes locally and in CI on Linux and macOS.
- The engine's scoring job and the reference-theme test pass.

## Steps
1. The command that answers renders, with its failures (R1, R4, R6, R7, R9, R11, A2 to A4, A7, A9).
2. `themegate/test` for snippets, run from Vitest, with watching and speed (R2, R3, R8, R10, A6, A8, A10, A11).
3. Sections and blocks (R5, A5).
4. The documentation, tried by a newcomer, and the real defect (R12, A1, A12, A13).

If it doesn't fit one session, merge after step 2, which is useful for snippets by itself, and do the rest on a second branch, `feature/section-tests`.

## Trial
Done on 2026-12-24 with a copy of `gate` changed to keep its engine open, Vitest 5.1.2, jsdom 31.3.0 and a copy of Dawn. The computer was busy with other builds, so the times are upper ends.

| Question | Result |
| --- | --- |
| Can the engine stay open between tests? | Yes. 5,000 more renders left its memory at 79 MB. |
| How long does it take? | Ready in 0.9 to 2.3 s with reading the theme, 1.9 s for the private theme. A small snippet took 1 to 2 ms, Dawn's price 4 to 15 ms. |
| Does a test catch wrong logic? | Yes. `>` changed to `<` in the sale condition: "Expected the element to have class: price--on-sale". |
| And a misspelling? | Yes: "snippets/price.liquid:27 undefined property availble". |
| Does an edit rerun the test? | Yes, with `watchTriggerPatterns`, and it saw the new text with shared and separate workers. Between 2 and 5 s. |
| Do files share an engine? | With `isolate: false`: 10 files, 4 engines, 3.1 s. Without: 10 engines, 4.5 s. |
| Missing approved output in CI? | Fails, code 1. |
| Liquid and JavaScript together? | Yes. Dawn's own `global.js` ran on the rendered quantity field, and the plus button counted up by the variant's step. |

Not tried: sections and blocks, macOS, an installed package, `sample()` with changed properties (the trial wrote whole objects), and whether the output equals a real store's. rendering-base's known limits name the missing part for `sample()`: nothing can stand beside `$handle` yet. The engine also doesn't report a required argument that's left out: a snippet whose `{% doc %}` names it printed nothing for it and gave no error, which R6 changes.

The trial is in `target/scratch/vitest-probe/`, which Git ignores. It's a reference, not a start for the code.

## Comparison
No framework for testing theme Liquid is both common and maintained. Shopify's page of theme tools names a linter, a formatter and profilers, but no test runner. The ones made for Liquid are an experiment with 5 stars (`minitest_shopify_themes`), a package without a release since August 2024 and one with 24 downloads a week. What they lack is a faithful renderer, and `gate` has one. So the best general framework was chosen, with figures from npm on 2026-12-24:

| | Downloads a week | Last release | Stable releases in 12 months | For this purpose |
| --- | --- | --- | --- | --- |
| **Vitest** (MIT) | 212 million | 2026-11-25 | 27 | Can rerun a test when a `.liquid` file changes, keeps approved output as `.html` files, refuses to write them in CI. Shopify's CLI and theme tools are tested with it. |
| Playwright Test (Apache-2.0) | 134 million | 2026-12-17 | 18 | Drives a real browser. Right for layout and for the store's preview, heavy for the logic of one snippet. |
| Jest (MIT) | 62 million | 2026-09-18 | 7 at most | Would work, but offers nothing here that Vitest doesn't. |
| Node's own runner | part of Node | with Node | with Node | No install, and the private theme uses it. Its documentation describes watching test files and what they import, so not Liquid. |
| RSpec, Minitest | not compared | | | The engine is Ruby, but a theme developer would need Ruby installed and a second test setup beside the JavaScript one. |

`render()` doesn't depend on Vitest. It also ran from Node's runner in the trial, so a theme with Node tests can add Liquid tests without moving first. The documentation covers Vitest only.

The price is a JavaScript file and its tests in a Rust project, and Node packages in a theme that has tests: 113 with the assertion helpers, 75 MB. The plan before this one was a runner of our own with cases in JSON and approved HTML. It needed nothing but `gate`, but could only say that output changed, and comparing, watching and reporting would have been ours to maintain.

## Progress
Not started.

## Review
Not reviewed.

## References
- Vitest: [rerunning on other files](https://vitest.dev/config/watchtriggerpatterns), [approved files](https://vitest.dev/guide/snapshot), [approving in CI](https://vitest.dev/config/update), [shared workers](https://vitest.dev/config/isolate).
- [Shopify's theme tools](https://shopify.dev/docs/storefronts/themes/tools), and [how Shopify's CLI is tested](https://shopify.github.io/cli/cli/testing-strategy.html).
- [research/corpus/tools.md](../../research/corpus/tools.md) for the test tools made for Liquid, [research/corpus/pages.md](../../research/corpus/pages.md) for the 92 defects by kind.
- Checked on 2026-12-24: Shopify's changelog has nothing about testing or rendering themes locally.

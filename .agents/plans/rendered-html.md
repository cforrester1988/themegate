# Checks on the rendered HTML (roadmap 26)

Status: ready
Repository: themegate · Branch: `feature/rendered-html` from `main`
Verified against: the 92 recorded defects by kind, and Shopify's own checks, 2026-12-23
Specs: rendering.md (What counts as a finding), checks.md (CK3, CK4), findings.md (FN27)
Integrate: automatically, once the checks and review pass

## Goal
Some mistakes give no error, but show in the HTML: `&amp;amp;` in a heading, a CSS value that came out empty, a link inside a link. No file shows them by itself, because they come from the way files are put together. The risk is noise, since themes do some of this on purpose.

## Requirements
- R1 `EscapedTwice`: an output tag prints text that was escaped twice, such as `&amp;#39;`.
- R2 `BrokenHtml`: in a rendered section, an element that's never closed, closed twice, or put where a browser moves it, such as a form in a form or a link in a link. An attribute cut short by a quote in the data counts.
- R3 `EmptyCssValue`: in a `<style>` element or a `style` attribute, a property whose value is empty or only a unit, such as `--border-width: px`.
- R4 `RepeatedId`: the same `id` twice on one page, when a label, a link or an ARIA attribute on that page points to it.
- R5 Nothing is reported where an unknown value took part.
- R6 Each finding names the section and the page and quotes the piece of HTML. The Liquid file and line are given where one output tag is the cause.
- R7 Each check is off by default until it passes A2 by itself, and is set in `.theme-check.yml` like our others.

## Acceptance criteria
- [ ] A1 Each check (R1 to R4, R6): one mistake of each kind in small themes, and one harmless look-alike: `&amp;` in an address, an optional closing tag, a property that's empty because its setting is, and an `id` nothing points to. Shown by: tests.
- [ ] A2 Precision (R7): on Horizon, Dawn and the private theme every report is looked up by hand, and fewer than 1 in 20 is wrong or meant that way. With no reports at all, the check stays off. Shown by: a table of counts per check in Progress.
- [ ] A3 Unknown values (R5): a section with an unsupported filter in an attribute and in a style gives no finding. Shown by: a test.
- [ ] A4 Known mistakes (R1, R2): the three recorded escaping defects are found on copies of the code that had them. Shown by: the local log.
- [ ] A5 Speed: the limits of [page-rendering](page-rendering.done.md) hold. Shown by: timed runs.

## Out of scope
- Checking CSS itself, contrast, layout and scripts, which need a browser.
- Accessibility rules beyond R4.
- An element or output tag that's merely empty: most are meant to be.

## Decisions
D33, D34 from the decisions log.
- P1 The HTML is read by an existing parser that follows the rules browsers use, not by our own. `html5ever` from the Servo project (MIT or Apache-2.0) is the first to try. If it adds more than 10 seconds to a clean build or can't say where in the text an error is, look for another.
- P2 If a check fails its precision test after two rounds of corrections, it's left out, not tuned further.

## Open decisions
None.

## Boundaries
Starts only if [page-rendering](page-rendering.done.md) has passed its judgement in the roadmap's "When to stop".

## Checks
- The project's check command and the reference-theme test pass.

## Steps
1. Try the parser on Horizon's rendered sections (P1), then `BrokenHtml` (R2, R5, A3).
2. The other three (R1, R3, R4, R6, A1).
3. Look up every report, two rounds at most, and turn on what passes (R7, A2, A4, A5).

## Progress
Not started.

## Review
Not reviewed.

## References
- Shopify's `UnclosedHTMLElement` and syntax checks look at one file at a time.
- [research/corpus/pages.md](../../research/corpus/pages.md) for the defects by kind.

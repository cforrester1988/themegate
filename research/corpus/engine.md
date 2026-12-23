# Which Liquid engine to build on

Tested here on 2026-12-23. Scripts are in `../prototype/` (`conf.mjs`, `fair.mjs`, `proof.mjs`, `kit.rb`).

### Shopify's own Ruby Liquid runs inside Node, with nothing but npm
- source: https://www.npmjs.com/package/@ruby/3.3-wasm-wasi , https://github.com/Shopify/liquid (5.14.1, MIT)
- kind: source-code, measured
- evidence: `@ruby/3.3-wasm-wasi` 2.10.1 under Node 26's WASI loaded liquid 5.14.1 from its Git checkout and rendered.
- cost: ready in 0.7 to 1.2 s per process. The npm download is 11 MB. The WebAssembly file is 36 MB on disk, and the whole package about 105 MB.
- catch: Ruby 3.3's `strscan` is older than the gem asks for (3.1.1), so two small methods had to be added. The Ruby 4.0 build has the newer `strscan` but not `bigdecimal`, which Liquid needs. A custom build with both, and without the unused parts, is the clean fix (unverified).

### Score on Shopify's own suite, liquid-spec
- source: https://github.com/Shopify/liquid-spec (MIT, active; "both an acceptance suite and an implementation system")
- kind: measured. Specs from `basics`, `liquid_ruby` and `partials` with plain JSON data, strict2 mode. Specs needing Ruby objects, Shopify extensions or a different parse mode were left out, as were those that expect an error rather than output.

| Specs | Ruby Liquid in WebAssembly | LiquidJS 10.31.1 |
| --- | --- | --- |
| All 2,571 | 2,544 (98.9%) | 2,094 (81.4%) |
| 2,311 without dates, `tablerow`, `self` and very large numbers | 2,285 (98.9%) | 2,004 (86.7%) |

- The first row is unfair to LiquidJS, since the clock was fixed only for Ruby and its time zone was the machine's. The second row is the fair one.
- In the second row LiquidJS was silently wrong 256 times and threw 51 times.
- Most of the Ruby misses I read are the suite's record of Shopify's patched behaviour (an error inside an otherwise blank `if` still prints).

### LiquidJS differences a theme author would meet
- kind: measured
- `{{ 5 | divided_by: 3 }}` gives 1.67 (Shopify: 1); `{{ 0.1 | times: 3 }}` shows a rounding tail; `{% if 5 > "x" %}` is silently false (Shopify prints an error); `{% render 'item' for items %}` without `as` renders blanks; `{{ (1..5) }}` prints `12345` (Shopify: `1..5`).
- note: these are the silent mistakes a test tool exists to catch, so the engine can't be the thing that hides them.

### The gem already has the strict mode a test tool needs
- source: `liquid/lib/liquid/context.rb`, `drop.rb`
- evidence: `strict_variables` and `strict_filters` report "undefined variable x" and "undefined filter y" with a line number, and a drop can raise on an unknown property.
- measured: all 146 Horizon snippets were rendered with no data in 1.5 s, producing errors like `Liquid error (line 32): undefined filter asset_url`.
- catch: an omitted optional parameter counts as undefined, so the tool must read `{% doc %}` and give declared parameters a nil. It must do that for nested `render` calls too. My script did it only for the outer snippet.

### How many Shopify filters a useful first version needs
- kind: measured on Dawn `ff017e5` and Horizon `4a79bff` (sections, snippets, blocks)
- Horizon: 151 of 282 files use no Shopify-only filter. Adding `t`, `inline_asset_content`, `asset_url`, `image_url`, `image_tag`, `placeholder_svg_tag` and `money` covers 232 (82%). 40 distinct Shopify filters are used in all.
- Dawn: 8 of 87 files use none. The same set plus `stylesheet_tag` covers about 60 (70%). 30 distinct filters.
- Tags: `form`, `paginate`, `style`, and in Horizon `content_for` (58 files).

### Licences to respect
- Dawn and Horizon allow use only "to develop themes that integrate or interoperate with Shopify", so their code can't be bundled as sample data in a tool. Fetch it in the tool's own CI instead.
- theme-liquid-docs (objects, filters, tags as JSON) has an MIT-style licence with no such limit; liquid, liquid-spec and theme-tools are MIT.

### Two traps in the gem's strict mode, both worked around in the prototype
- source: `liquid/lib/liquid/context.rb`, `find_variable`, `new_isolated_subcontext` (5.14.1); measured
- Strict mode checks the page's own variables before the shared ones and raises too early, so `product` passed as a shared object counts as undefined.
- Strict mode is switched off inside `{% render %}`, because the inner context doesn't inherit the flag. A tool that just set `strict_variables` would miss every mistake in a nested snippet and report nothing.
- The fix was about 10 lines of Ruby: check names in all scopes, and treat `{% doc %}` parameters and names assigned anywhere in the file as known.

### End-to-end proof on a complex snippet
- A 300-line snippet rendered in under 0.1 s on the real engine with four small filters written for it (`t`, `json`, `handleize`, `money`).
- With `titel` typed for `title`, the first attempt reported nothing: the object came from a link's `object`, which Shopify's `objects.json` leaves untyped, so there was no list to check it against. Once the test data said `$type: collection`, it reported `collection has no property "titel"`. Theme Check reports nothing for the same mistake.
- Consequence for the design: test data must carry its type (`collection({...})`), and a property read on an untyped object should be reported as unchecked, never passed in silence.
- 43 of the 902 properties in `objects.json` are untyped or have several possible types.

### No existing Rust engine is close enough
- kind: measured on the same specs (2,309 of them), Rust 1.100
- `liquid` 0.26.11 (cobalt-org/liquid-rust, last crate release 2025-02, 595 stars): 1,438 right (62.3%), 204 silently wrong, 667 errors, mostly unknown filters, stricter syntax and undefined variables (it errors on those by default, which costs it some of the score unfairly).
- `liquidus` 0.1.0: a name reservation, 71 lines. Its stated idea is worth keeping: anything outside the supported subset is declined at compile time, so output is never silently wrong.
- Shopify's gem is 7,071 lines of Ruby in all, 1,122 of them the standard filters. That bounds the size of a port, and liquid-spec is written to guide one ("an executable curriculum").

### What this leaves as engine choices
| Choice | Correct today | Speed and memory | Cost |
| --- | --- | --- | --- |
| Shopify's gem in WebAssembly | 98.9% | about 0.7 s to start, 36 MB file | Little to write; can't serve an editor or a checker |
| New Rust engine, scored by liquid-spec and compared with the gem | 0% until written | starts in milliseconds | Parser and interpreter to write; one syntax tree for tests, checks and editor |
| `liquid` crate | 62.3% | fast | Its misses would have to be fixed upstream or forked |
| LiquidJS | 86.7% | fine | Wrong language for the goal; hides mistakes |

### Speed and memory, measured
- A Rust engine (`liquid` crate) loaded and ran all 2,309 specs in 0.13 s using 10 MB.
- The gem in WebAssembly under Node took 1.6 s and 287 MB to start and render two snippets.
- note: different work, so not a benchmark. It shows the scale: a Rust tool can run on every save, and the WebAssembly gem suits a reference check in CI.

### Late find: Shopify now publishes its theme parser and linter as Rust libraries
- source: https://github.com/Shopify/theme-tools/tree/main/crates ; crates.io `liquid-ast`, `liquid-parser`, `theme-check` 0.2.0
- date: first published 2026-11-11, 0.2.0 on 2026-12-01, code updated 2026-12-20
- kind: source-code, measured
- evidence: "ported from @shopify/theme-check-node"; "Checks of your own walk the AST". MIT. They run the same specs as the TypeScript version.
- measured: a 6 MB program using the library checked Horizon in 1.05 s and Dawn in 0.5 s, with 87 and 77 MB, docs download included on the first run.
- downloads are tiny (23 to 122), so almost nobody builds on them yet.
- limit: they parse and lint. They don't render, and nothing in them tracks the type of a variable; that code exists only in the TypeScript language server.
- note: a new Liquid parser isn't needed any more. The earlier table's "parser and interpreter to write" is out of date.

### Late find: a second Rust engine, `lsf-liquid`
- source: https://github.com/0xtlt/local-storefront (`crates/liquid`), crates.io `lsf-liquid` 0.5.0, MIT, 14,684 lines, no unsafe code found in it
- date: repository created 2026-10-01, crate first published 2026-12-15, 19 downloads
- evidence: author reports 4,608 of the 4,630 liquid-spec specs that apply pass (snippet of `docs/compatibility.md`, not reproduced here)
- status: the crate was built here but **not run**: scoring it on the same specs as the others was blocked by the session's permission check. Score it before depending on it.
- useful: its `Object` trait has a `lookup` that may raise an error, which is what strict test data needs. `lsf-theme` 0.4.0 holds the Shopify filters.
- risk: one author, 12 weeks, about 411,000 lines of Rust in the repository.

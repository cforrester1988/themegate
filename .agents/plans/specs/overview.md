# Overview

## What it is

Themegate is a command-line toolkit for Shopify theme and app developers who keep their code in Git, often with a coding agent. It catches mistakes that Shopify accepts in silence, such as a setting that was renamed in the schema but not in the Liquid that reads it. It is one program, `gate`, made of modules that share a core.

| Module | Command | Stage |
| --- | --- | --- |
| Check | `gate check`, `gate baseline` | 1, 2 and 4 |
| Definitions | `gate definitions` | 4 |
| Render | `gate render` | 3 |
| Test | none of its own: Vitest runs the tests and asks `gate` for the HTML | 3 |
| Rename | `gate rename setting` | 5 |

## Who it's for, in order

1. The author, on real theme work.
2. A developer or small agency with a few themes in Git.
3. A coding agent working for either, which needs a quick answer, only the findings it caused, and a clear sign that the run finished.

## Principles

- **It never guesses.** When it can't tell what a name refers to, it reports nothing for that line and counts it as unchecked. A wrong report costs more than a missed one.
- **A clean result says how much it covers.** A run that couldn't finish never looks like a pass.
- **It builds on Shopify's own tools.** Their parser, their rules, their object list, their `{% doc %}` types and their config file. No new syntax.
- **A render is a first pass.** It finds what's broken quickly, before Shopify's own preview, and never replaces it.
- **It needs no store and no login,** and it sends nothing about the user anywhere.
- **It changes files only when asked,** and shows the change first.
- **It stays small.** A module is added when real work needed it, and dropped when Shopify ships the same thing.

## What it leaves to others

Formatting, editor language servers, `theme dev`, `push` and `pull`, local storefronts, bundling, merging settings between stores, deploying, tests for Functions and UI extensions, and writing themes or apps.

## Reference themes

| Theme | Commit | Known undefined settings |
| --- | --- | --- |
| Horizon | `4a79bff` | 22 |
| Dawn | `ff017e5` | 4 |
| Skeleton | `a7a655e` | 2, not looked up |
| [KS BootShop](https://github.com/kondasoft/ks-bootshop) by KondaSoft, MIT licence | `92e9341` | 14, not looked up |
| The private theme in `.agents/local.md` | named there | named there |

The 26 known cases are described in [research/corpus/types.md](../../../research/corpus/types.md). The full list of files and lines is written down as test data by [undefined-settings](../undefined-settings.done.md).

## Speed

Measured on one 8-core machine with a throwaway probe, 2026-12-23. The last column is the limit a change may not cross without the user agreeing, because the point of the tool is that it can run after every edit.

| Theme | Shopify CLI | Probe | Limit |
| --- | --- | --- | --- |
| Horizon | not measured | 0.67 s, 87 MB | 1 s, 120 MB |
| Dawn | 4 s or more, 420 MB (TypeScript library) | 0.44 s, 76 MB | 1 s, 120 MB |
| Private theme, about 380 Liquid files | 10.3 s, 706 MB | 0.74 s, 95 MB | 1.5 s, 150 MB |

A public theme with 1,102 Liquid files, many of them written by a page builder in lines of up to 207 KB, has 13,959 findings. On 2026-12-24 `gate` took 11 s and 712 MB for it, and Shopify's CLI 5.2.4 97 s and 2.4 GB. There's no limit for such a theme, but memory may not grow with findings times the length of their lines. A test in `tests/check_command.rs` guards that.

## Risks to watch

- **Shopify ships the same thing.** On 2026-12-23 none of its 92 checks, and none of its 111 public branches, reported undefined settings in Liquid, undefined metafields or unknown properties.
- **Canvas.** Themes edited in Shopify's AI editor have no Git support, and the documentation says their files can't be downloaded. Staff call Git support "on our radar". Those themes are out of reach.
- **Liquid templates.** Shopify is previewing `{% block %}` and `{% partial %}`, which can replace JSON templates. Settings and schemas stay, so the settings check still applies, but arguments to `{% block %}` can also set a setting.

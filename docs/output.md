# Output and exit codes

`gate check` and `gate render` print for people unless `--format` says otherwise:

- `--format text`, the default: each finding with its line of code, then a summary.
- `--format json`: one JSON object for scripts and coding agents.
- `--format github`: annotations for a GitHub Actions workflow. GitHub shows them beside the code. Outside a workflow they're only hard to read.

Standard output holds the result and nothing else. Messages about the run go to standard error in every format. The JSON holds them too. So do the annotations, except for the warning that custom checks weren't run.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Finished, and nothing new at or above the fail level |
| 1 | Finished, and at least one new finding at or above the fail level |
| 2 | Not finished: something couldn't be read, or the options, the config or the baseline are wrong |

The fail level is `error`, unless `--fail-level warning` or `--fail-level info` lowers it. Code 2 wins over 1, whatever was found. Every finding is new, except those that a [baseline](baseline.md) accepts.

**Only 0 and 1 are results.** With any other code there can be more to find than what was printed. That includes codes that aren't in the table, which a system gives to a program that was stopped. Standard output can be empty then.

With [`--watch`](#with---watch), `gate check` stays open, and its exit code says nothing about the theme.

## The JSON

| Field | Holds |
| --- | --- |
| `schemaVersion` | `1`. It goes up when a field is removed or renamed or gets another meaning. New fields can come without that. |
| `toolVersion`, `themeCheckVersion` | The version of gate, and of Shopify's checks inside it |
| `finished` | Whether the run could do its job. Always `false` with code 2. |
| `problems` | Why it didn't finish: a list of `code`, `message` and `path`. The path is that of the file or folder from the theme's root, `.` for the root itself, or `null` when it isn't about one of the theme's files. |
| `shopifyChecksVerified` | Always `false`, see [below](#what-finished-doesnt-promise) |
| `customChecksSkipped` | Whether `.theme-check.yml` loads custom checks with `require`. They're JavaScript, which gate doesn't run. It's also `false` when the run stopped before it read the config, as with `wrong-options` and `no-theme`. |
| `findings` | See below |
| `unchecked` | For each check of gate's own: how many places it could decide (`checked`), how many it couldn't (`count`), how many of those for each reason (`reasons`), and code that Shopify's parser can't read and no listed finding mentions, which can be the cause (`unreadCode`). `UnknownObjectProperty` counts only reads from known objects. Reads from something that isn't known count under `UnknownProperty`, so look at both to see how much was checked. A check that's turned off or couldn't run isn't in here. |
| `unclearArguments` | Only when there are any: the places (`path`, `start` and `end`) where a file passes something to a snippet that gate can't tell the type of, and code in that snippet is unchecked because of it. They're the ones behind the reason "a file that renders this one passes something unknown". |
| `extensions` | Only for an app: the theme app extensions that were checked, as a list of `{path, filesChecked}`. The path starts from the app's folder, or is `.` when you gave the extension's own folder. With `finished: true`, an empty list means that the app has none and there was nothing to check. |
| `rendered` | Only for `gate render`, see [below](#a-render) |
| `watch` | Only with `--watch`, see [below](#with---watch) |
| `summary` | How many `errors`, `warnings` and `infos` there are, and how many files Shopify's rules read (`filesChecked`). `baselined` is how many findings were left out because the [baseline](baseline.md) accepts them; the other numbers don't count those. `staleBaseline` is how many it accepts that weren't found any more, or `null` when that isn't known, because the run isn't finished or a file can't be parsed and hides them. |

A finding has the name of the `check`, its `source` (`shopify` or `gate`), a `severity` (`error`, `warning` or `info`), a `message`, a `hint` or `null`, the `path` from the theme's root, and its `start` and `end`. Lines and columns count from 1, and columns count as VS Code does.

Its `fingerprint` stays the same when the code moves up or down in the file, and changes with the code it marks. Two findings with the same one are alike in everything but their place. `ambiguous` is `true` when the baseline accepts some findings with this fingerprint, but fewer than there are now. All of them are listed then, because nothing tells which are new.

The `code` of a problem is one of these. The texts of messages and reasons are for reading and can change.

| Code | Meaning |
| --- | --- |
| `wrong-options` | The command line has a mistake |
| `no-theme` | The folder or file isn't there. Or the folder holds no theme, no app and no theme app extension, or the file is in no theme |
| `bad-config` | `.theme-check.yml` can't be used |
| `bad-baseline` | `.themegate-baseline.json` can't be used. All findings are listed then, also those it may accept. |
| `bad-definitions` | A file with definitions of metafields and metaobjects is missing or can't be used, or two of them give one metafield or one field of a metaobject different types. Its `path` starts from the folder with `.theme-check.yml`, also when `root` in there names another one. |
| `bad-data` | Only for `gate render`: a file in `tests/store` with the theme's own data has a mistake, such as a misspelled property or an object that isn't there. The message lists them all with file and line. |
| `no-object-list` | Shopify's list of filters, objects and tags is missing or damaged. What Shopify's rules found is left out, since most of it would be wrong. When only gate can't use the list, because it has a new form, those findings are kept and the message names the checks of gate's own that didn't run. |
| `unreadable-file` | A file or folder can't be read. That can also be one of an app's TOML files, a path or pattern in `extension_directories` that no folder fits, or a link that leaves the app: an extension can be missing from the report then. When it's a Liquid file, gate's own checks don't run at all, because any file can change what the others mean. |
| `unreadable-schema` | The settings in a schema can't be read. When that's because of a syntax error that a finding reports, there's only the finding. |
| `crashed` | A check, or all of Shopify's, crashed. For `gate render`, gate or Liquid itself failed at a tag, which is rarely a mistake in the theme. |
| `broken-template` | Only for `gate render`, as the next two: a JSON template or section group can't be read or names a section that isn't there, or the layout, section or group that a file asks for isn't there. One problem lists all that's wrong in a template. |
| `render-stopped` | A section ran for too long or printed too much. The message names it. The others are still rendered. |
| `no-engine` | The Liquid engine that is installed beside gate is missing or can't be used |
| `files-keep-changing` | Only with `--watch`: for 10 seconds there was no quiet moment to check in. Nothing was checked, and gate goes on trying. |
| `bad-output` | The folder for `--output` can't be written, or has files that gate didn't make |

For an app, every `path` starts from the app's folder instead of the theme's root.

In these examples `UndefinedSetting` is the only check of gate's own that's on.

### Code 0

A clean theme. One setting is read through a name in a variable, so it's counted as unchecked.

```json
{
  "schemaVersion": 1,
  "toolVersion": "0.1.0",
  "themeCheckVersion": "0.2.0",
  "finished": true,
  "problems": [],
  "shopifyChecksVerified": false,
  "customChecksSkipped": false,
  "findings": [],
  "unchecked": {
    "UndefinedSetting": {
      "checked": 0,
      "count": 1,
      "reasons": {
        "the setting's name is only known when the page is built": 1
      },
      "unreadCode": []
    }
  },
  "summary": {
    "errors": 0,
    "warnings": 0,
    "infos": 0,
    "filesChecked": 3,
    "baselined": 0,
    "staleBaseline": 0
  }
}
```

### Code 1

```json
{
  "schemaVersion": 1,
  "toolVersion": "0.1.0",
  "themeCheckVersion": "0.2.0",
  "finished": true,
  "problems": [],
  "shopifyChecksVerified": false,
  "customChecksSkipped": false,
  "findings": [
    {
      "check": "UndefinedObject",
      "source": "shopify",
      "severity": "warning",
      "message": "Unknown object 'nothing' used.",
      "hint": null,
      "path": "templates/page.liquid",
      "start": {
        "line": 1,
        "column": 7
      },
      "end": {
        "line": 1,
        "column": 14
      },
      "fingerprint": "4b4ef36eff75fc5f",
      "ambiguous": false
    },
    {
      "check": "UndefinedSetting",
      "source": "gate",
      "severity": "error",
      "message": "The theme setting `title_siz` isn't defined in config/settings_schema.json.",
      "hint": "Did you mean `title_size`?",
      "path": "templates/page.liquid",
      "start": {
        "line": 2,
        "column": 16
      },
      "end": {
        "line": 2,
        "column": 25
      },
      "fingerprint": "a235c41738ec177c",
      "ambiguous": false
    }
  ],
  "unchecked": {
    "UndefinedSetting": {
      "checked": 1,
      "count": 0,
      "reasons": {},
      "unreadCode": []
    }
  },
  "summary": {
    "errors": 1,
    "warnings": 1,
    "infos": 0,
    "filesChecked": 4,
    "baselined": 0,
    "staleBaseline": 0
  }
}
```

### Code 2

A section with a mistake in its schema.

```json
{
  "schemaVersion": 1,
  "toolVersion": "0.1.0",
  "themeCheckVersion": "0.2.0",
  "finished": false,
  "problems": [
    {
      "code": "unreadable-schema",
      "message": "The settings in sections/price.liquid can't be read, so what uses them wasn't checked: line 1: End of file expected.",
      "path": "sections/price.liquid"
    }
  ],
  "shopifyChecksVerified": false,
  "customChecksSkipped": false,
  "findings": [
    {
      "check": "ValidSchema",
      "source": "shopify",
      "severity": "error",
      "message": "End of file expected.",
      "hint": null,
      "path": "sections/price.liquid",
      "start": {
        "line": 1,
        "column": 33
      },
      "end": {
        "line": 1,
        "column": 34
      },
      "fingerprint": "4c1fbd062a43991f",
      "ambiguous": false
    }
  ],
  "unchecked": {
    "UndefinedSetting": {
      "checked": 0,
      "count": 0,
      "reasons": {},
      "unreadCode": []
    }
  },
  "summary": {
    "errors": 1,
    "warnings": 0,
    "infos": 0,
    "filesChecked": 4,
    "baselined": 0,
    "staleBaseline": null
  }
}
```

## A render

`gate render` renders a theme's pages with their settings and blocks, and with the products and collections of a small invented shop. [Rendering a theme](render.md) says how to use it, with files and with `--output`. This part describes its results. It renders:

- the sections of each JSON template, and each Liquid template
- each layout with its section groups and other sections, once for each kind of page that uses it. It's rendered for `product.gift` as well as `product` only when its code depends on the suffix, as with `{% if template.suffix == 'gift' %}`. Where it only prints the suffix, or compares as in `template == 'product'`, `leftOut` counts the templates that weren't tried. Trying them too made a theme with 11 such templates take about 40% longer
- the pages of a product, a collection, the cart and a search in [other states](render.md#pages-that-are-easy-to-forget), such as with a sold-out product
- each section that no page has, once, with the settings and blocks of its first preset

It finds what `gate check` can't see in the files alone:

| Check | Severity | What it finds |
| --- | --- | --- |
| `LiquidError` | error | An error that Shopify would print into the page |
| `SilentLiquidError` | warning | An error that the visitor doesn't see. A failing `assign` prints nothing, and the variable stays what it was before. So does a failing `if`, `case` or `for` with nothing to print inside. An error inside a `capture` becomes a part of the variable's text, and is a `LiquidError` once that is printed. |
| `MissingTranslation` | error | A text that is missing in the language files. The language is that of the default file, such as `fr.default.json`, unless `--language` or the [theme's own data](render.md#data-of-your-own) names others. |

`UnknownProperty` and `UnknownObjectProperty` count only when `.theme-check.yml` turns them on. All five can be set up there, and silenced in a file, like the checks of `gate check`.

`{% assign image = variant.image | image_url: width: 200 %}` isn't reported when there's no picture. It's a usual way to ask for one, and leaves `image` empty.

```text
sections/grid.liquid:1:1: warning[SilentLiquidError]: Liquid error: divided by 0. Shopify shows no message here, so `share` stays what it was before.
  |
1 | {% assign share = 100 | divided_by: section.settings.columns %}
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: seen in templates/collection.json (main), templates/page.json (main)

sections/grid.liquid:2:1: error[LiquidError]: Liquid error: divided by 0
  |
2 | <p>{{ 100 | divided_by: section.settings.columns }}</p>
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: seen in templates/collection.json (main), templates/page.json (main)

Rendered 3 templates, 1 layout, 2 sections and 0 unused sections: 1 error, 1 warning, 0 infos
Known values: 5 of 10 outputs (50%)
Unknown, with the number of places in the theme:
     1  an error behind a condition or loop that an unknown value decided
     1  canonical_url of a collection page
     1  canonical_url of a page page
     1  content_for_header isn't in the data
An unknown value decides what runs in 1 place, so other code can run there on Shopify
gate finds some mistakes. Only Shopify's preview shows whether a page is right
```

**A clean run finds no mistake, but doesn't show that a page is right.** gate doesn't know everything that Shopify's servers put into a page. It marks each such value as unknown and never guesses one, and it reports no error that such a value may have caused. Unknown values don't change the exit code. How many there are is part of the result:

- `unchecked` has the entry `LiquidError`. Its `reasons` say what was unknown and in how many places of the theme.
- An error or a missing text behind a condition or loop that an unknown value decided isn't a finding, because Shopify may never get there on that page. It's among the `reasons` as `an error behind a condition or loop that an unknown value decided`, or with `a missing translation` in place of `an error`. The same goes for what follows a `break` or `continue` behind such a condition, up to the end of the loop. A misspelled filter and a file that is missing or can't be parsed are reported anyway, since no value changes that.
- An error in a section that the layout places behind such a condition isn't a finding either. It's among the `reasons` as `an error in a section that an unknown value put on the page`.
- `rendered` has the `languages` of the run, and the number of `templates`, `layouts`, `sections` and `unusedSections`. The header counts as one section, although it's rendered for each kind of page. It also says how many output tags such as `{{ title }}` ran (`outputs`), and how many of them had a known value (`knownOutputs`). One in a loop counts on each turn, and one on a page with several states in each of them.
- `undecided` is the number of conditions and loops where an unknown value decided what ran. Other code can run there on Shopify. A condition also counts when it reads a variable that was set behind another such condition in the same file.
- `standIns` is how many objects the theme's settings pick that only the real shop has, such as a collection or a picture. Each is replaced by one of the invented shop, under the real handle.
- `leftOut` names a language in the theme's data that the theme has no file for, and other parts that weren't rendered, so a mistake there isn't found: a template's or section group's changes for one market, a layout or section group that nothing asks for, a section that isn't on any page that was rendered, and the layout of a template when an unknown value chooses it.
- `notUsed` has the files you named that nothing rendered uses. For a run with files, `standIns` and `leftOut` still describe the whole theme.
- `notRun` has the Liquid files that no render came to, such as a snippet behind a condition that isn't met, or one for each item of an empty list. Nothing in them was tried, so a mistake there isn't found. With named files it lists only those of them, and also a section group that you named and that isn't on any page. One behind a condition that an unknown value decided did run, and isn't listed.

A section that no page has is rendered on the page that its `enabled_on` names, or on the home page if it can be added there. For one without a preset gate can't tell, so there everything about the page is unknown, such as `product`.

A finding has one more field, `seenIn`: the templates, with the section, where the mistake came up. For a layout and its sections it's the file and one template for each kind of page, such as `sections/header-group.json (header) on templates/index.json`. On a page in another state than usual, the state follows, as in `templates/product.json (main) with a sold-out product`, and then the language, unless it's the one that the theme is written in: `templates/index.json (main), in fr`. The same mistake on several pages is one finding, and when a usual page shows it, `seenIn` leaves out the other states and languages. It marks a whole line, because the engine doesn't know the column. A mistake in a setting has the place of the setting in the JSON file.

`filesChecked` is the number of layouts, Liquid templates and section files that were rendered.

## An app

In a folder with `shopify.app.toml` or a variant such as `shopify.app.staging.toml`, `gate check` looks for the app's theme app extensions and checks each of them. It gives one report for all, with paths from the app's folder, and one exit code. The text output names every extension it checked.

- It looks in `extensions`, or in the folders that `extension_directories` names in any of the app's TOML files, and in all folders inside them. `node_modules` and hidden folders are left out. Links inside the app are followed, except to a folder above, and an extension that's reached in two ways is checked once, under its real path. A link out of the app isn't followed. Where an extension could be behind it, the run ends with code 2.
- Only extensions of type `theme` are checked. An app without one ends with code 0 and says that there was nothing to check.
- When a TOML file can't be read or doesn't say what kind of extension it describes, the run ends with code 2 and names the file. The other extensions are still checked.
- `gate check extensions/my-extension` checks one extension. Its paths start from its own folder.
- Each extension follows the `.theme-check.yml` in its own folder, as with Shopify's CLI. Without one, Shopify's rules use their settings for theme app extensions. One in the app's folder counts only for an extension in that same folder.
- A folder that holds a theme as well as an app is checked as a theme, and so is an app's folder whose `.theme-check.yml` has a `root`. When there's an extension in that same folder, the `root` is for that one, and only it is checked. A warning on standard error says that the extensions weren't checked. The JSON doesn't, and says `finished`: the theme was asked for, and its check did finish.

## With --watch

`gate check --watch` stays open. It checks the whole theme once, and again after every save of a file that a check reads. That includes `.theme-check.yml` and what it extends or requires, the baseline, definitions files and an app's TOML files. Adding, renaming or deleting a file counts as a save. Every save gives a result, also when nothing got better or worse, and it's the same that a new `gate check` would give.

Files that are saved within a tenth of a second of each other give one result. When something is saved during a check, that check is stopped, and the next result covers both saves.

The first result is what `gate check` prints. After that come only the new findings, a line for each one that's fixed, and the total:

```text
templates/page.liquid:2:4: warning[UndefinedObject]: Unknown object 'two' used.
  |
2 | {{ two }}
  |    ^^^

Fixed: templates/page.liquid:1:4: UndefinedObject: Unknown object 'one' used.
Checked 4 files: 0 errors, 1 warning, 0 infos
```

A finding is known by its `fingerprint`, so one that only moved is neither new nor fixed, and one on a line that was edited is both. When a line with a finding is copied, the last of them counts as the new one, because nothing tells which it really is.

**What's fixed isn't always known.** A run that isn't finished can have missed a finding, and so can one with a file that can't be parsed, as when you save half a tag. No finding is called fixed then, and those that were only hidden don't come back as new ones. One that you did repair meanwhile is called fixed later, in the first result that sees everything. If you make the same mistake again before that, it's new.

Findings that you accept into the baseline meanwhile are neither new nor fixed. When the baseline can't be read, all accepted findings are listed, but none is called new or fixed.

`gate check --watch --list-all` prints every finding after each run, for an editor that empties its list when a run begins. Each run stands between the lines `Run begins` and `Run ends`. When a run is stopped by a new save, the next one goes on under the same `Run begins`. Every problem that keeps a run from finishing is a line in the form of a finding, such as `sections/price.liquid:1:1: error[unreadable-schema]: ...`. Its position is always 1:1, and the path is `.` for a problem that isn't about one file.

With `--format json` each run prints its object on one line, with one more field. `--list-all` changes nothing there. `watch` holds:

| Field | Holds |
| --- | --- |
| `changed` | The files that were saved, added, renamed or deleted since the last run that was printed. Paths start as those of the findings do, so a config above the theme's root is `../.theme-check.yml`. Files that gate reads only because of the change are in it too, such as those of a new `root`. Empty for the first run. A result with `files-keep-changing` isn't a run, so the next one names the same files again. |
| `new` | The findings that the run before didn't have, or `null` for the first run |
| `fixed` | The findings that are gone, with the place they had, or `null` for the first run and when it isn't known |

A program can wait for the line that names its file in `changed`, and has to look at `finished` first, as with a single run.

- A config that breaks, or a theme's folder that's moved away, gives an unfinished result, and the next save tries again. But when the first run can't start, as in a folder without a theme, the command ends with code 2. With JSON, that error is one line too.
- It ends with Ctrl+C, at the next result when nobody reads its output any more, and within 5 seconds of the end of the program that started it. It never ends with code 0 or 1.
- Shopify's list of filters, objects and tags is fetched once. A newer one counts when you start gate again.
- `--format github` and `--fail-level` can't be used with it. They're for single runs.
- gate looks at the files several times a second instead of waiting for the system to report changes, because Linux in WSL doesn't hear of what a Windows program saves. Where looking takes long, as on a Windows drive in WSL, a result can take several seconds longer.

## In a script

```sh
code=0
result=$(gate check --format json) || code=$?
case $code in
  0) echo "Nothing at the fail level" ;;
  1) printf '%s' "$result" | jq -r '.findings[] | "\(.path):\(.start.line): \(.message)"' ;;
  *) echo "gate didn't finish (code $code), so this says nothing about the theme" >&2 ;;
esac
exit $code
```

The first two lines also work where a failed command ends the script, as with `set -e` or in a step on GitHub. Why a run didn't finish is on standard error already, and in `problems`.

When an option is wrong, the error is JSON too, as long as `--format json` itself is right. With a value that doesn't exist, such as `--format jsn`, it's text on standard error, with code 2.

## On GitHub

```yaml
name: Check the theme
on: push
jobs:
  check:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@v7
      # Put `gate` on the PATH here.
      - uses: actions/cache@v6
        with:
          path: ~/.cache/theme-liquid-docs-nodejs
          key: shopify-list-${{ github.run_id }}
          restore-keys: shopify-list-
      - run: gate check --format github
```

The exit code decides whether the step fails. A new machine doesn't have Shopify's list of filters, objects and tags, so the first run needs a network connection and `curl`. The cache step keeps the list for the next runs, which then also work when the download fails. The list is saved under another key each time because GitHub never changes a saved cache. It only saves one when the job passes, so while gate finds errors, the list is downloaded each time. On macOS the folder is `~/Library/Caches/theme-liquid-docs-nodejs`.

- A clean run prints nothing. Findings that a [baseline](baseline.md) accepts are left out, so they take none of the places below.
- GitHub shows [at most 10 errors, 10 warnings and 10 notices](https://github.com/actions/toolkit/blob/main/docs/problem-matchers.md#limitations) of a step, and 50 annotations of a job. It drops the rest without saying so. The step's log has every message, but not the file it's about. `--format json` and `--format text` have it all.

## What finished doesn't promise

A finished run read every theme file, had Shopify's list, and ran every check of gate's own to its end. It can't promise that for Shopify's rules: when one of them fails, Shopify's library leaves it out and doesn't say so. `shopifyChecksVerified` is there for that reason.

Known limits:

- `AssetSizeCSS` and `AssetSizeJavaScript`, which are off by default, ask servers for the size of remote files. Without a network they find nothing, and the run still counts as finished.
- Shopify's library downloads its list without a time limit. A server that accepts the connection and never answers holds up the run until you stop it, so set a limit of your own in CI, such as `timeout-minutes` on GitHub.
- Shopify's list counts as whole when its files hold JSON. If they hold something else than they should, gate notices only when a check of its own that needs the list is on.
- A Liquid file saved as UTF-16 looks like plain text, so nothing is found in it.
- With `%20` or a backslash in a file's name, findings of Shopify's rules name another file.
- A folder with a name like `x.liquid` or `x.json` counts as a file that can't be read.
- A JSON file with thousands of brackets inside each other makes Shopify's library crash in a way that gate can't catch. The run ends with another code, such as 134, and prints nothing on standard output.
- `customChecksSkipped` looks only at the theme's own `.theme-check.yml`, not at the files it names under `extends`.

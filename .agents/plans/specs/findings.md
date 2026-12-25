# Findings, output and exit codes

What scripts, CI and coding agents can rely on. [shopify-checks](../shopify-checks.done.md) builds the text form, [findings-output](../findings-output.done.md) the rest and [findings-baseline](../findings-baseline.done.md) the baseline.

## A finding

- **FN1 Fields.** The check's name, whether it's Shopify's or ours, severity (error, warning or info), message, an optional hint, the file, and where it starts and ends.
- **FN2 Paths** are relative to the theme's root, with `/` between folders. For an app they start from the app's folder, and for a theme app extension given by its own path from that folder.
- **FN3 Positions** are lines and columns counted from 1. Columns count UTF-16 units, as VS Code does, so an accented letter counts as one and most emoji as two. Shopify's library counts both from 0, in UTF-16 units already, so the adapter only adds 1.
- **FN4 Order** is by file, then position, then check name. The same input always prints the same output.

## Finished or not

- **FN5 A run is finished** only if all of these hold: every one of our checks ran without failing, Shopify's object list was available and whole, every theme file we list was read, so was every TOML file that can lead to a theme app extension, every path or pattern in `extension_directories` fitted a folder, and every folder that can hold an extension could be opened, every schema our checks need could be read, and so could the baseline, unless `--no-baseline` leaves it aside.
- **FN6 A file with a syntax error** counts as read. Our checks count what they'd look at in it as unchecked. Shopify's rules report the error, unless the theme's config turns them off. Without a finding about it, `unreadCode` and the text output name the place when something was left unchecked, and a schema in the file that can't be read is a problem as FN5 says. With one, the finding is enough, unless the baseline accepts it: then `unreadCode` names the place again.
- **FN7 What can't be promised.** Shopify's library hides failures inside its own rules. The JSON says so in a field, and the documentation says so in one sentence. No output may claim that Shopify's rules all finished. One known case: the two rules for the size of remote files find nothing without a network.
- **FN8 Unchecked** is a count per check of the places our check met and couldn't decide, with the reasons.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Finished, and nothing new at or above the fail level |
| 1 | Finished, and at least one new finding at or above the fail level |
| 2 | Not finished, wrong options, or an unreadable config or baseline |

- **FN9** Code 2 wins over 1. The findings that were made are still printed, except Shopify's when its object list was missing, since most would be wrong.
- **FN10** The fail level is `error` unless `--fail-level warning` or `--fail-level info` says otherwise.

## Formats

- **FN11 Text** is the default: file and position, severity and check, message, the line of code with the place marked, the hint, then a summary line. Colour only when printing to a terminal, and never when `NO_COLOR` is set.
- **FN12 JSON** (`--format json`) prints one object and nothing else on standard output, also for errors with code 2.
- **FN13 GitHub** (`--format github`) prints workflow annotations, with the characters GitHub gives a meaning to escaped. A file's path is absolute there, because GitHub looks for it from the repository's root and not from the theme's.
- **FN14** Messages for people, such as progress or warnings about the run, go to standard error in every format.

## JSON, version 1

| Field | Holds |
| --- | --- |
| `schemaVersion` | `1` |
| `toolVersion`, `themeCheckVersion` | This program's version and the pinned crate's |
| `finished` | FN5, true or false |
| `problems` | Why it didn't finish, as a list of `{code, message, path}`. The path starts at the theme's root, is `.` for the root itself, and `null` when it's about no file. A file is named in one problem only. The codes are in `docs/output.md`. |
| `shopifyChecksVerified` | Always `false` for now (FN7) |
| `customChecksSkipped` | Whether the theme's config loads custom JavaScript checks, which gate doesn't run. `false` too when the run stopped before the config was read. |
| `findings` | `{check, source, severity, message, hint, path, start: {line, column}, end: {line, column}, fingerprint, ambiguous}` |
| `unchecked` | Per check: `{checked, count, reasons, unreadCode}`. `checked` is how many places the check could decide and `count` how many it couldn't. `reasons` holds counts by reason, and `unreadCode` the places of code that can be the cause and that no finding mentions. A check that didn't run is left out. |
| `unclearArguments` | Only when there are any: `{path, start, end}` of each argument for a snippet whose type isn't known and that left something unchecked (CK18) |
| `extensions` | Only for an app: `{path, filesChecked}` for each theme app extension that was checked. Empty when there was nothing to check. |
| `watch` | Only with `--watch`: `{changed, new, fixed}` (FN33) |
| `summary` | `{errors, warnings, infos, filesChecked, baselined, staleBaseline}`; the first three count new findings only. The last two count findings, not entries, and `staleBaseline` is `null` when it isn't known (FN21) |

- **FN15** Adding a field keeps the version. Removing one, renaming one or changing what it means raises it.
- **FN16** `fingerprint` is a hash of what FN18 matches on, without the count. It stays the same when the code moves.

## Baseline

- **FN17 File.** `.themegate-baseline.json` in the folder that is checked, beside `.theme-check.yml`, meant to be committed. That's the theme's root, unless the config's `root` points to another folder, which a build may make again each time. An app has one, in the app's folder, and none for a single extension. Sorted, one entry per line, so Git merges it well.
- **FN18 Match.** The check, the path, the message, and a hash of all the marked lines, with the spaces at both ends of each removed and empty lines left out, plus how many times that combination occurs. The message is there because one line can hold two different mistakes. All the lines count because many mistakes start alike: every `<img` in Dawn is alone on its line.
  - When no marked line holds a word, as for the `{` of an object, the lines after it count too, until two with a word are in.
  - Rules that mark code which isn't the mistake go by check, path and message only, because the message names what's missing or there's one finding in a file: `AppBlockMissingSchema`, `LiquidComplexity`, `MatchingTranslations`, `MaxFileSize`, `OrphanedSnippet` and `RequiredLayoutThemeObject`.
  - The line number in the message of `LiquidComplexity` is left out.
- **FN19 Moving code** up or down in a file matches still. Editing one of the marked lines or renaming the file brings the finding back, and so does an update of Shopify's crates that rewords the message or marks other code, or a change of the measurement in a message, such as a file's size.
- **FN20 Too many alike.** When a combination occurs more often than was accepted, all of that group is printed and marked ambiguous, because there's no telling which one is new.
- **FN21 Accepted findings that aren't there any more** are counted in the summary and never fail the run. When fewer of a combination are left than were accepted, the difference counts. It isn't known in an unfinished run, or while a checked file or a schema in it can't be parsed: such a file hides findings in itself and in files that use it.
- **FN22 Adding is explicit.** Checking never writes the file. `gate baseline write` drops entries that no longer match, and refuses to accept new findings unless told to.
- **FN30 Never accepted:** a finding about the place where Shopify's parser stopped, in a Liquid file, a JSON file or a schema. No rule looks at the rest of that file, so accepting it would hide new mistakes. While there is such a file, whether or not a rule reports it, `gate baseline write` keeps everything that was accepted before.

## Rendering

Built by [page-rendering](../page-rendering.done.md); [rendering.md](rendering.md) says what counts as a finding.

- **FN27 A rendered finding** has the fields of FN1 and points to the Liquid file, or to the template when the mistake is in a setting. The engine knows only the line, so the whole line is marked. An error that Shopify doesn't show, as in an `assign`, is a `SilentLiquidError` and a warning. A theme block that can't be parsed has the mistake itself, not the file that asks for its blocks. `seenIn` lists the template, section, language and state of each place it was found, and for a layout or a section in it one template for each kind of page.
- **FN28 Finished** for `gate render` means that every template, layout and section asked for was rendered to its end or stopped by a reported error, and that every schema, template and data file it needed could be read. A section stopped by a limit isn't finished, and neither is one where gate's own code failed: that's a problem with the code `crashed`, never a finding. A Liquid file that no render came to is named in `notRun`, and doesn't make the run unfinished.
- **FN29 Unknown values** are counted under `unchecked` by cause, and never change the exit code. They stand under `LiquidError`, because an error in a tag with such a value isn't reported. Neither is one behind a condition or loop that such a value decided, which has a reason of its own there, or in a section that the layout places behind one. `rendered` holds `{templates, layouts, sections, unusedSections, outputs, knownOutputs, undecided, standIns, leftOut, notUsed, notRun}`.

## Staying open

Built by [watch-option](../watch-option.md) for `gate check`; `gate render` follows.

- **FN31 The same as a fresh run.** With `--watch` every result has the findings, problems and counts that a new run on the same files would give. The one exception is Shopify's object list, which stays as it is once asking for it has worked. Every save of a file that a run reads gives a result.
- **FN32 One result for what belongs together.** Files saved within 100 ms of each other give one run. A run that a newer save has overtaken gives none. After 10 seconds without a quiet moment there's one unfinished result with the problem `files-keep-changing`.
- **FN33 New and fixed** go by the fingerprint and how often it occurs, against a list of known findings. What's fixed is `null` in a run that isn't finished or has a file that can't be parsed (as in FN21). The list then gains the new ones. A finding that is missing in such a run is marked as gone when its file changed and could be read, or when the last run had it and nothing that hides findings, such as a broken file, has changed, come or gone since: it's new if it comes back, and fixed if it's still missing after the next run that saw everything. One that is missing for any other reason stays known. A run that saw everything replaces the list. A finding that the baseline accepts by now leaves the list without a word. While the baseline can't be read, nothing is new or fixed and the list stays as it is. `changed` names the files since the last run that was printed, and also those that a run reads only since then, as when a config names another one.
- **FN34 Forms.** Text prints the first run as without `--watch`, then only new, fixed and the total. `--list-all` prints every finding, and every problem in the form of a finding, between the lines `Run begins` and `Run ends`. JSON is one object per line, also for an error at the start. The two lines change only with a note in the changelog.
- **FN35 The end.** It ends by the signal of Ctrl+C or with code 2, never with 0 or 1: when the first run isn't possible, when a result can't be printed, and within 5 seconds of the end of the program that started it.

## Configuration

- **FN23** The theme's `.theme-check.yml` decides Shopify's rules exactly as it does for Shopify's CLI.
- **FN24** Our checks read a block under their own name in the root file: `enabled`, `severity` and `ignore`. Blocks for our checks in a file named by `extends` aren't read, and the documentation says so.
- **FN25** The file's `ignore` list and `root` apply to our checks as well.
- **FN26** Theme Check's own comments (`{% # theme-check-disable UndefinedSetting %}`) silence our checks in Liquid files.

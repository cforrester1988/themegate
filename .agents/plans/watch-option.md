# Checking on every save (roadmap 27)

Status: in progress, step 1 is in `main` since 2026-12-25 (2349356), step 2 is next
Repository: themegate · Branch: `feature/watch-option` from `main`
Verified against: `main` at `c04614c` and `feature/whole-pages` at `d308ba1`, with the times under Measured, 2026-12-24
Specs: findings.md (FN5, FN11, FN12, FN21, FN28, and new ones for a run that stays open), architecture.md (AR6), overview.md
Integrate: automatically, once the checks and review pass

## Goal
`gate check --watch` and `gate render --watch` stay open and check again after every save, so that someone editing a theme, or their coding agent, learns of a mistake about a second after making it. Today they have to think of running `gate`, and mostly do so at the end. It fails if it ever says something else than a fresh run would, if it stays silent where someone expects an answer, or if it's so heavy that people close it.

## How it works
Both commands do the same thing around a run:

```
look at the files ── something changed ── wait until it's quiet ── run ── look again
        ▲                                                                    │
        │                                       changed during the run: drop it, start over
        └────────────── print what's new, what's fixed, the total ◄── unchanged
```

A look asks for each file's size and time and doesn't open it. It covers what a run reads, so a file that no run reads causes none.

`gate check --watch` then starts an ordinary `gate check` of the whole theme as a program of its own and reads its report (P2). `gate render --watch` renders everything once at the start and keeps the result of each part of a page. After a save it renders only the parts that the change can reach, puts the results in place of the old ones and reports on all of them. The Liquid engine for the next run is started beforehand, while nothing happens (P3).

## Requirements
- R1 Stays open: both commands take `--watch`. The first run covers the whole theme. After that every save of a file that a run reads gives a result, also when nothing got better or worse, because an agent may be waiting for it. Files that are added, renamed or deleted count as saved.
- R2 The same as a fresh run: `findings`, `problems` and the counts equal those of a new `gate check` or `gate render` on the same files. What a run reads includes `.theme-check.yml` and the files it extends, the baseline, definitions files, an app's TOML files, locales and settings. The one exception is Shopify's object list: it's asked for at each run until that has worked once, and then stays as it is.
- R3 What gets rendered: the parts whose own data changed, and those that use a changed file, by the rule for named files in [page-rendering](page-rendering.done.md) (R2). The theme is followed as it was before the change and as it is after, because a snippet that was deleted is no longer found in what uses it. A change in what all parts share, such as a setting or a locale, renders everything.
- R4 Together: files saved within 100 ms of each other give one run. A run that a newer save has overtaken gives no result. A check is stopped. A render takes no further parts, and the one in progress is finished and thrown away, because the engine can't be interrupted. The next result names the files of both. When files keep changing for 10 seconds, it prints one unfinished result with the problem `files-keep-changing` and goes on trying.
- R5 For people: the first run prints what the command prints without `--watch`. Later ones print the new findings with their code, one line for each fixed one, and the total. If nothing changed, only the total.
- R6 `--list-all`, only with `--watch`, prints every finding after each run instead. An editor's task needs that, because it empties its list of problems when a run begins. A run that couldn't finish prints each of its problems as a line in the form of a finding, or the editor's empty list would look clean.
- R7 For programs: with `--format json` each run prints its object from `docs/output.md` on one line, at once. A field `watch` is added, with `changed` (the files since the last printed run), `new` and `fixed` (findings). On the first run `changed` is an empty list, and the other two are `null`. An error that ends the command at the start is one line too.
- R8 New and fixed go by the fingerprint and how often it occurs, compared with a list of known findings that is kept from run to run. What's fixed isn't always known, as FN21 says: not in an unfinished run, and not while a file or schema can't be parsed, as when someone saves half a tag, although that run counts as finished. `fixed` is `null` then, and the list gains the new findings. One that is missing in such a run is marked as gone when its file changed and could be read, or when the last run had it and nothing that hides findings, such as a broken file, has changed, come or gone since. It's new if it comes back, and fixed if it's still missing after the next run that saw everything. One that is missing for any other reason stays known, so findings that were only hidden don't come back as new. A run that saw everything replaces the list. Findings that the baseline accepts by now leave it without a word, and while the baseline can't be read, nothing is new or fixed and the list stays as it is.
- R9 An honest end: a run that couldn't finish has `finished: false` and says why, and the next save tries again. That also goes for a config that broke meanwhile. What makes no run possible at the start, such as a folder without a theme or a missing engine, ends the command with code 2.
- R10 It goes when it should: with Ctrl+C, at the next result when nobody reads its output any more, and within 5 seconds of the end of the program that started it, however that ended. A check that it started ends with its own run at the latest. The command never ends with code 0 or 1, because those stand for a finished run.
- R11 Works everywhere `gate` does, including a theme on the Windows drive in WSL (`/mnt/c`) that a Windows program edits, a network drive and a container.
- R12 `--watch` with named files, `--output`, `--format github` or `--fail-level` is refused as `wrong-options`. The last only changes the exit code, which has no meaning here.
- R13 Documentation: a page in `docs/` with both ways of use. Staying open: a terminal, a task for VS Code that fills its list of problems, and an agent that reads the lines as they come. Single runs: a hook for a coding agent that can't keep a program open, with `gate render` for the files it edited and `gate check` for the whole theme, which takes no files and answers in about a second. It says when to use which, and that a theme on the Windows drive is much slower.

## Acceptance criteria
- [ ] A1 The same as a fresh run (R1 to R3): a script makes at least 100 edits to a small theme and to Horizon, of every kind of file in R2, and also adds, renames and deletes files, breaks and repairs them. The file of a snippet in use is deleted too. After each, the result equals that of a fresh run. The edits include a snippet that was missing, a block that a schema adds, and a layout that begins to use a section. Shown by: a test on the small theme, and the script's log for Horizon.
- [ ] A2 Saves (R1, R4): five files saved at once give one result that names all five; a save during a run gives one result that names both files; a save without a change gives one too; a file written every 50 ms for 12 seconds gives the unfinished result and then a finished one. Editors that write a new file and rename it, and those that empty the file first, both work. Shown by: tests.
- [ ] A3 New and fixed (R5, R8): a mistake made, moved to another line, repeated, and repaired; a tag left open in a file with three findings while a mistake is made in another file, and then closed, which gives one new finding and no fixed one. Shown by: tests of the text and the JSON.
- [ ] A4 Never clean by mistake (R9): a config, template and file that can't be read, a check that crashes, a section that never ends, and the theme's folder moved away and back. Each gives `finished: false`, and a finished result after the repair. Shown by: tests.
- [ ] A5 Ends (R10): Ctrl+C, a reader that closes the pipe, and `kill -9` for the shell that started it, each while idle and during a run. For the pipe, a save follows. No `gate` process is left after 5 seconds. Shown by: a test.
- [ ] A6 Times from the save to the printed result, on an idle computer, each the median of 10 edits. Shown by: a timed run, recorded in Progress.

  | Edit | `gate render` | `gate check` |
  | --- | --- | --- |
  | A snippet that one section uses, on Dawn, Horizon and the private theme | 1 s, and at most 3 s for the slowest section, as in a single run | the time of one run, plus 0.4 s: about 1.2 s on the private theme |
  | A snippet that most sections use | 4 s on Horizon, 10 s on the private theme | the same |
- [ ] A7 Idle (R11): on the private theme under 2% of one core, or it looks less often, and under 30 MB for `check` and 150 MB for `render`. While rendering, no more memory than `gate render`. After 500 saves the memory is the same as after 10. Shown by: a measured run.
- [ ] A8 Windows drive (R11): a file on `/mnt/c` changed by a Windows program is noticed. Shown by: a run by hand in WSL.
- [ ] A9 Documentation (R6, R7, R13): the task and the hook are copied from the page into a fresh project. The task fills VS Code's list of problems, empties it after the repair, and shows an unfinished run as a problem. The hook hands a finding to the agent, and also an unfinished run. The printed examples are the program's own output. Shown by: a test for the output, a check of the task's patterns against real output, and one try by hand of each.

## Out of scope
- An editor extension, a language server, and text that isn't saved yet.
- One command that checks and renders. Two terminals or two tasks do that.
- Rendering in order of importance, or printing part of a result before the run is done.
- Rerunning tests: Vitest watches files itself ([theme-tests](theme-tests.md)).

## Decisions
D31, D33, D34 and D43 from the decisions log.
- P1 Looking at the files five times a second instead of the `notify` library (D43). A look at 565 files took 5 ms. When a look is slow, the pause after it is as long as the look was.
- P2 Each check is a program of its own, a command that the help doesn't list and that returns the whole report, with the lines of code and the files that can't be parsed, which the public JSON leaves out. The reason is that Shopify's library reads and checks the whole theme in one call that can't be interrupted. As a program, a run that was overtaken can simply be stopped, its memory is given back, and it's the same as a fresh run without further proof. Keeping the files in memory would save about 30 ms of 800. The library does have an inner function that takes texts and can be interrupted, but it's marked as not for others' use. The price is that a check misses the wish for under a second by a little on large themes, because it's always the whole theme.
- P3 The engine gets a new start for each run, made ready beforehand. That hides the third of a second that Ruby needs, and nothing of an old file can stay behind, so there's no question of how long an engine may live. The other way, one engine that keeps the theme and is told what changed, would also save loading the theme into the engine, 0.1 to 0.5 s, and up to 0.3 s of parsing for most sections. But everything that Ruby has worked out from a file would have to be forgotten at the right moment. It's the way to go if a figure for `gate render` in A6 is missed, and then only for changed Liquid text.
- P4 One engine is kept ready. The others, up to `gate render`'s number, start only when there are enough parts for them. Four at rest would hold 300 MB.
- P5 The part built once: an engine that is started by itself, gets the theme when there is one, and then takes renders as they come until it's closed. It belongs to `src/core/engine` and knows nothing of watching. [theme-tests](theme-tests.md) uses it for its one engine per worker.
- P6 It comes before theme-tests. It helps from the first day without anyone writing a test, and it needs that engine in its harder form, with several side by side and runs that are dropped, so tests then find it finished.
- P7 A finding on a line that was edited counts as fixed and new, as with the baseline (FN19).
- P8 Shopify's list isn't asked for at every save, because the library otherwise asks GitHub for its version each time, which takes 0.1 to 0.3 s and tells GitHub when someone works. How is the implementer's choice. One way was tried: with `SHOPIFY_TLD_ROOT` pointing to a folder that doesn't exist, the library uses its saved copy and the result is the same.
- P9 With `--list-all` a run has a line when it begins and one when it ends, which an editor's task looks for. The begin line of an overtaken run is closed by the next result. Both are part of the documented output and change only with a note in the changelog.

## Open decisions
None.

## Boundaries
Starts once [page-rendering](page-rendering.done.md) is merged. The private theme is never edited: the timed edits happen in a copy of its theme folders under `target/`, deleted afterwards. No new dependency. `gate check` and `gate render` without `--watch` keep their output and their speed.

## Checks
- `python3 scripts/check.py` passes locally and in CI on Linux and macOS.
- The engine's scoring job, the reference-theme test and `python3 scripts/parity.py` on the three themes pass.
- By hand: A8, and the two examples of A9.

## Steps
1. `gate check --watch`: looking at files, waiting, dropping, new and fixed, all outputs, and how it ends (R1, R2, R4 to R12, A1 to A5, A7). This is worth merging by itself.
2. The engine that stays open (P5), and `gate render` on top of it without any difference in output or speed.
3. `gate render --watch`, first timed on one section and on a shared snippet (R3, A1, A6, A7). If a figure for `gate render` in A6 is missed, go the other way in P3 before anything else is built on it.
4. Documentation, tried in an editor and with an agent (R13, A8, A9).

If it doesn't fit one session, merge after step 1 and do the rest on a second branch, `feature/render-on-save`.

## Measured
On 2026-12-24 with a throwaway copy of `gate` from `d308ba1`, while other builds kept the computer busy (load 8 to 12 on 8 cores), so the times are upper ends.

| What | Result |
| --- | --- |
| One look at all files, in Python | Horizon 509 files and the private theme 565: 5 ms. Dawn 389: 7 ms |
| The same for Dawn on `/mnt/c` in WSL | 1.3 to 1.9 s |
| Does Linux hear of a save on `/mnt/c`? | Yes when a Linux program saves, no when a Windows program does. A look sees both. |
| Whole `gate check`, best of several | Dawn 0.6 s, Horizon 0.9 s, private theme 0.8 s. Nearly all of it in Shopify's library, 0.1 to 0.3 s of it asking for the list's version. Reading the files takes 0.03 s. |
| `gate render`: reading the theme and planning the pages | 0.07 to 0.2 s |
| Starting an engine with the theme | 0.45 to 0.9 s, of which Ruby itself 0.34 s |
| One section in a new engine, 16 tried on two themes | most 0.03 to 0.4 s, three from 0.9 to 1.7 s. One of these is rendered for 10 kinds of page |
| The same in an engine that had rendered it before | most 2 to 80 ms, the slowest 1.3 s |
| Everything, 4 engines, without the start | Horizon 2 s, private theme 8 s. A second round in the same engines wasn't faster, so there the time goes into rendering and not into parsing |
| Memory | One engine with the theme: 105 MB for the whole program. Four: 310 MB |
| An engine that goes on for long | 3,480 renders of Dawn in one took its memory from 61 to 69 MB |

How far an edit reaches, counted from the code:

| | Sections | Snippets | used by no section | by one | by 2 to 5 | by over half |
| --- | --- | --- | --- | --- | --- | --- |
| Horizon | 41 | 146 | 14 | 16 | 29 | 87 |
| Dawn | 47 | 40 | 2 | 6 | 25 | 0 |
| Private theme | 52 | 209 | 17 | 29 | 40 | 42 |

On Horizon most edits of a snippet therefore mean a run of about 2 seconds. The count takes every theme block as used wherever a section allows any, so it's an upper end too.

Not measured: an idle computer, macOS, how much memory an engine takes that waits without a theme, and a network drive.

## Progress
Step 1, `gate check --watch`, is built, and what two reviews found is fixed. Next is step 2.

Shown for step 1:
- A1: `tests/watch/same_as_fresh.rs` makes over 100 edits to small themes and an app. A script made 160 random ones of 22 kinds to a copy of Horizon and compared each result with a fresh run: none differed. 6 of the edits gave no result, each to a file that the config didn't name just then, and a fresh run hadn't changed either. After the review, 168 more edits in five rounds, with new kinds for `require`, linked folders, hidden files, Shopify's definitions file and the baseline: none differed, and each result that came named the edited file.
- A2 to A5: tests in `tests/watch/`. "A section that never ends" in A4 belongs to `gate render`, so to step 3.
- A7 for `check`, at nice 10 while other work ran: 1.5% of one core on the private theme (load 4). 10 MB while idle, 12 MB after 10 saves, 13 MB after 100 and after 500.
- From the save to the result, the median of 10 saves of one snippet: 1.0 to 1.1 s on the private theme, 1.0 s on Horizon (load 2 to 5). A6 needs an idle computer and is measured in step 3.
- A7 again after the review, on the private theme: a look that also follows links took 2.3% of one core. Keeping what was seen without an order and resting for up to half a second brought that to 1.5% (load 2), with 10 MB.
- Looking for files that can't be parsed adds 0.05 to 0.1 s to a check.

Choices:
- A look takes 4 ms, which was 2.2% of a core at five looks a second. gate now rests 70 times as long as a look took, between 0.2 and 0.5 s, so it looks two or three times a second.
- A look also compares the time of the last change of anything about a file (ctime). Only that tells of new permissions and of a file moved over another with the same size and time.
- The result for files that keep changing doesn't use up `changed`: the next finished one names those files too. It comes once, until there's a result.
- `changed` also names files that gate reads only since that save, because they can have been saved together with it. Naming one too many is better than leaving a program waiting for one. A folder is named only when no file in it is.
- A problem without a file has the path `.` with `--list-all`. Whether VS Code shows that is for step 4.
- When only some of several like findings are new, the last ones count as new.
- `--list-all` with `--format json` changes nothing, because JSON always has every finding.
- A check that the system stops, as one with a stack overflow, also ends the command when it's the first one.
- `tests/source_rules.rs` lets one file start gate itself, for P2, and architecture.md has that as AR9.

Known limits:
- A `curl` of Shopify's library that hangs outlives the check that started it when that is stopped, because only gate's own program is. This is from reading the code and wasn't tried.
- A hidden file in `assets` that isn't CSS or JavaScript isn't looked at, because editors keep unsaved text in such files. A theme that names one with `asset_url` gets no result when it comes or goes.
- On a disk that keeps times only to the second, as some USB sticks do, a second save within the same second that leaves the size as it was goes unnoticed.

## Review
The plan was read once by someone who hadn't written it, and their points are worked in.

Step 1 was reviewed at `6486d98` by reading. Each point was reproduced with a test first and then fixed, unless it says otherwise.

Silent where a fresh run reports:
- A file that the config needs under `require` was deleted or came back. No third key in the config names a file.
- A save in `templates/customers` or `templates/metaobject` when `templates` is a link. Looking now takes its folders from the list that the checks use, and follows every link in them.
- Found while fixing these two: `.shopify/metafields.json` when the config doesn't name it, a file under `extends` with a `:` in its name, a link in `node_modules` that is made to lead elsewhere, a snippet or asset in a folder inside a linked one, hidden Liquid files, which Shopify's rules count as users of a snippet, and a folder `blocks` without files.
- While a file couldn't be parsed, a mistake that was removed and made again wasn't new (R8).
- A second look at the fixes found two more. A mistake that another file causes, as when a snippet is deleted, restored and deleted again, wasn't new while some file was broken. And of two links to one folder, only one was looked at.

Wrong or missing in a result:
- Of two equal mistakes, one that was repaired while a file was broken was never called fixed.
- Findings that were accepted into the baseline were called fixed, and those listed because the baseline was half saved were called new.
- `changed` left out files that gate reads only since the same save, such as those of a new extension, and gave the path of the config from the wrong folder after a change of `root`.
- With `--list-all`, the result for files that keep changing had `Run ends` without `Run begins`.
- An app that lost its last extension showed `Checked 0 files: 0 errors` and not that there was nothing to check.
- A warning that went and came back wasn't shown again.

In the code and tests:
- `tests/source_rules.rs` didn't notice `Command::new` with another program's name.
- A test could fail when the computer stalled between two of its saves.
- Three places had to be read twice: a question that also changed something, and two comments that were missing.

Kept: the test for the end waits up to 30 seconds and not 5, because a busy computer needs that. `curl` is under the known limits.

## References
- [notify](https://docs.rs/notify/latest/notify/#known-problems) names the same limits: no events from Windows programs in WSL and from network drives. [The WSL issue](https://github.com/microsoft/WSL/issues/4739).
- VS Code: [tasks that stay open](https://code.visualstudio.com/docs/debugtest/tasks#_background-watching-tasks). Its patterns read one finding per line, which the first line of `gate`'s text output already is.
- Claude Code: [hooks](https://code.claude.com/docs/en/hooks). After an edit only code 2 hands a message to the agent, and it has to be on standard error, so a hook must turn `gate`'s code 1 into 2. Its [Monitor tool](https://code.claude.com/docs/en/tools-reference) gives an agent each line of a program that stays open, which suits R7. A filter that passes on only new, fixed and unfinished keeps those lines short.

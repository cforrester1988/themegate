# Starting with an existing theme

A theme that has been around for a while has findings nobody is going to fix today. Accept them once, and `gate check` shows only what's new:

```sh
gate baseline write
gate check
```

The first command writes `.themegate-baseline.json` in the folder you check, beside `.theme-check.yml`. Commit it, so everyone and CI accept the same findings. Shopify's CLI doesn't upload it with the theme. From then on `gate check` leaves out what the file accepts, and its exit code counts only new findings. The end of the output says how many were left out:

```
Checked 412 files: 0 errors, 0 warnings, 0 infos
Baseline: 52 accepted findings left out
```

`gate check --no-baseline` shows everything.

## When a finding comes back

A finding is accepted by its file, its check, its message and the line of code it points to, not by its line number. So:

- Code can move up or down in its file, and be indented differently.
- Changing the line itself brings the finding back, and so does renaming the file. Look at it again, then fix or accept it.
- Some messages hold a measurement, such as the number of settings in a schema or the size of a file. When that changes, the finding comes back too.
- An update of gate can bring findings back, when Shopify has reworded a message.

If a line with an accepted finding is copied within its file, there are two findings and nothing tells which is the new one. Then both are shown and marked as ambiguous. The other way around, when you delete such a line and add an identical one elsewhere in the file, gate can't see a difference.

## Keeping it up to date

When an accepted finding is fixed, `gate check` counts it as not found any more. That never fails a run. Run `gate baseline write` again to take it out of the file, or the same mistake on the same line would still be accepted later.

`gate baseline write` never adds a finding to a file that's already there. When there are new ones, it changes nothing, lists them and ends with code 1. To accept them as well:

```sh
gate baseline write --accept-new
```

It ends with code 2 and changes nothing when the check couldn't finish, because the findings it missed would turn up as new ones later.

**A file that can't be parsed is never accepted.** After such a mistake Shopify's rules don't look at the rest of the file, so accepting it would hide whatever goes wrong there. `gate check` goes on showing it, and `gate baseline write` names it. Fix the file, or put it under `ignore` in `.theme-check.yml` to leave it unchecked on purpose. What was accepted in the file before it broke stays accepted.

## With a coding agent

Tell the agent to run `gate check --format json` after its changes, and that every finding it shows is its own to fix. Don't let it run `gate baseline write --accept-new`, or delete the baseline and write a new one: that would accept its own mistakes. Whether to accept a finding is your decision, and it shows up in the commit as a new line in the file.

The `fingerprint` of a finding in the JSON stays the same when the code moves, so a script can compare two runs with it. It has the same limits as above.

## Merging

Each finding is one line in the file, sorted by path, so two branches that accept findings in different files mostly merge by themselves. If Git reports a conflict, which happens when both add a line at the same spot, keep the lines of both sides and check that every line but the last ends with a comma. The same line twice counts once. A file that isn't valid afterwards ends every check with code 2, so it's never taken for an empty one.

//! What `gate check --watch` prints after a save, and when.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::common::small_themes::{folder, theme};
use crate::common::{command_for, gate_check, run};
use crate::watching::{
    SlowList, Watching, changed, delete, fresh_result, save, watch_command, without_watch,
};
use serde_json::{Value, json};

const JSON: [&str; 2] = ["--format", "json"];
const PAGE: &str = "templates/page.liquid";
const HALF: &str = "templates/half.liquid";

/// The messages of the new or fixed findings, or nothing when they aren't known.
fn messages(result: &Value, which: &str) -> Option<Vec<String>> {
    let findings = result["watch"][which].as_array()?.iter();
    let messages = findings.map(|finding| finding["message"].as_str().unwrap().to_string());
    Some(messages.collect())
}

fn unknown_object(name: &str) -> String {
    format!("Unknown object '{name}' used.")
}

/// A save during a run, or five at once, would give a second result if they weren't taken
/// together. The save after it shows that there was none.
fn expect_only_this(watching: &Watching, theme: &Path, files: &[&str]) {
    assert_eq!(changed(&watching.next_result()), files);
    save(theme, "snippets/last.liquid", "");
    assert_eq!(changed(&watching.next_result()), ["snippets/last.liquid"]);
}

#[test]
fn files_saved_together_give_one_result() {
    let theme = theme("watch-five", &[]);
    let watching = Watching::start("watch-five", &theme, &JSON);
    let first = watching.next_result();
    let nothing_yet = json!({ "changed": [], "new": null, "fixed": null });
    assert_eq!(first["watch"], nothing_yet);

    let files = ["a", "b", "c", "d", "e"].map(|name| format!("snippets/{name}.liquid"));
    // Written before, because a slow disk could make it take longer than gate waits.
    for file in &files {
        save(&theme, &format!("{file}.new"), "saved");
    }
    for file in &files {
        fs::rename(theme.join(format!("{file}.new")), theme.join(file)).unwrap();
    }
    expect_only_this(&watching, &theme, &files.each_ref().map(String::as_str));
}

#[test]
fn a_save_during_a_check_gives_one_result_for_both() {
    let theme = theme("watch-during", &[]);
    let list = SlowList::new("watch-during", &theme);
    let watching = Watching::start_command(list.command("watch-during", &theme, &JSON));
    watching.next_result();

    list.hold_checks();
    save(&theme, "snippets/first.liquid", "");
    let held = list.wait_for_check();
    save(&theme, "snippets/second.liquid", "");
    list.let_checks_go();
    drop(held);
    let both = ["snippets/first.liquid", "snippets/second.liquid"];
    expect_only_this(&watching, &theme, &both);
}

#[test]
fn every_way_to_save_gives_a_result() {
    let theme = theme("watch-ways", &[(PAGE, "{{ nothing }}")]);
    // It isn't read, so it gives no result.
    save(&theme, "notes.md", "");
    let watching = Watching::start("watch-ways", &theme, &JSON);
    watching.next_result();

    save(&theme, "notes.md", "saved");
    save(&theme, PAGE, "{{ nothing }}");
    let same = watching.next_result();
    assert_eq!(changed(&same), [PAGE]);
    assert_eq!(messages(&same, "new"), Some(vec![]));
    assert_eq!(messages(&same, "fixed"), Some(vec![]));

    // The new file is as large and as old as the one before.
    let written = fs::metadata(theme.join(PAGE)).unwrap().modified().unwrap();
    save(&theme, "new-page", "{{ anything}}");
    let new_file = fs::File::open(theme.join("new-page")).unwrap();
    new_file.set_modified(written).unwrap();
    fs::rename(theme.join("new-page"), theme.join(PAGE)).unwrap();
    let renamed = watching.next_result();
    assert_eq!(changed(&renamed), [PAGE]);
    let new = Some(vec![unknown_object("anything")]);
    assert_eq!(messages(&renamed, "new"), new);

    let mut file = fs::File::create(theme.join(PAGE)).unwrap();
    thread::sleep(Duration::from_millis(50));
    file.write_all(b"{{ something }}").unwrap();
    drop(file);
    let mut result = watching.next_result();
    // On a busy computer, writing can take so long that there's a result for the empty file.
    if messages(&result, "new") == Some(vec![]) {
        result = watching.next_result();
    }
    let new = Some(vec![unknown_object("something")]);
    assert_eq!(messages(&result, "new"), new);
}

#[test]
fn files_that_keep_changing_give_an_unfinished_result_and_then_a_finished_one() {
    let theme = theme("watch-busy", &[]);
    let watching = Watching::start("watch-busy", &theme, &JSON);
    watching.next_result();

    // Until the result is there and not only for 12 seconds, because on a busy computer this
    // loop can stop for long enough to be a quiet moment.
    let start = Instant::now();
    let mut unfinished = None;
    while unfinished.is_none() || start.elapsed() < Duration::from_secs(12) {
        save(&theme, PAGE, "{{ nothing }}");
        thread::sleep(Duration::from_millis(50));
        let result = watching.result_until_now();
        unfinished = unfinished.or(result.filter(|result| result["finished"] == false));
        assert!(start.elapsed() < Duration::from_secs(90));
    }

    let unfinished = unfinished.unwrap();
    assert_eq!(unfinished["problems"][0]["code"], "files-keep-changing");
    assert_eq!(changed(&unfinished), [PAGE]);
    assert_eq!(messages(&unfinished, "new"), Some(vec![]));
    assert_eq!(messages(&unfinished, "fixed"), None);
    let finished = watching.next_result();
    assert_eq!(changed(&finished), [PAGE]);
    assert_eq!(without_watch(&finished), fresh_result("watch-busy", &theme));
}

/// Here there's time to begin a check after each save, but not to finish it.
#[test]
fn checks_that_are_never_done_in_time_say_so_once() {
    let theme = theme("watch-late", &[]);
    let list = SlowList::new("watch-late", &theme);
    let watching = Watching::start_command(list.command("watch-late", &theme, &JSON));
    watching.next_result();

    list.hold_checks();
    let start = Instant::now();
    let mut results = Vec::new();
    while results.is_empty() || start.elapsed() < Duration::from_secs(13) {
        save(&theme, PAGE, "{{ nothing }}");
        thread::sleep(Duration::from_millis(400));
        results.extend(watching.result_until_now());
        assert!(start.elapsed() < Duration::from_secs(90));
    }
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["problems"][0]["code"], "files-keep-changing");

    let held = list.wait_for_check();
    list.let_checks_go();
    drop(held);
    let finished = watching.next_result();
    assert_eq!(finished["finished"], true);
    assert_eq!(changed(&finished), [PAGE]);
}

#[test]
fn a_mistake_is_new_once_and_then_fixed() {
    let theme = theme("watch-new", &[(PAGE, "<p></p>\n")]);
    let watching = Watching::start("watch-new", &theme, &JSON);
    watching.next_result();
    let mistake = || vec![unknown_object("nothing")];

    for (page, new, fixed) in [
        ("<p>{{ nothing }}</p>\n", mistake(), vec![]),
        ("\n\n<p>{{ nothing }}</p>\n", vec![], vec![]),
        (
            "<p>{{ nothing }}</p>\n<p>{{ nothing }}</p>\n",
            mistake(),
            vec![],
        ),
        ("<p>{{ nothing }}</p>\n", vec![], mistake()),
        // The line is edited, so it isn't the same mistake any more.
        ("<b>{{ nothing }}</b>\n", mistake(), mistake()),
        ("<p></p>\n", vec![], mistake()),
    ] {
        save(&theme, PAGE, page);
        let result = watching.next_result();
        assert_eq!(messages(&result, "new"), Some(new), "{page}");
        assert_eq!(messages(&result, "fixed"), Some(fixed), "{page}");
    }
}

const THREE_MISTAKES: &str = "{{ one }}\n{{ two }}\n{{ three }}\n";

/// Half a tag hides the other findings of its file. They were never fixed, so they aren't new
/// when they show up again. The config turns off the rules that report the tag.
#[test]
fn findings_that_were_only_hidden_are_neither_new_nor_fixed() {
    let config = "LiquidHTMLSyntaxError:\n  enabled: false\n";
    for (name, config) in [("reported", "{}\n"), ("silent", config)] {
        let name = format!("watch-hidden-{name}");
        let files = [(".theme-check.yml", config), (PAGE, THREE_MISTAKES)];
        let theme = theme(&name, &files);
        let watching = Watching::start(&name, &theme, &JSON);
        assert_eq!(watching.next_result()["summary"]["warnings"], 3);

        save(&theme, PAGE, &format!("{THREE_MISTAKES}{{% if "));
        let half = watching.next_result();
        assert_eq!(half["summary"]["warnings"], 0);
        assert_eq!(half["finished"], true);
        assert_eq!(messages(&half, "fixed"), None);

        save(&theme, "templates/cart.liquid", "{{ four }}");
        let other = watching.next_result();
        let new = Some(vec![unknown_object("four")]);
        assert_eq!(messages(&other, "new"), new);
        assert_eq!(messages(&other, "fixed"), None);

        save(&theme, PAGE, THREE_MISTAKES);
        let whole = watching.next_result();
        assert_eq!(whole["summary"]["warnings"], 4);
        assert_eq!(messages(&whole, "new"), Some(vec![]));
        let fixed = messages(&whole, "fixed").unwrap();
        // The half tag itself is fixed, where it was reported.
        assert!(fixed.iter().all(|message| !message.contains("Unknown")));
    }
}

/// The half tag stays, so what's fixed isn't known. But the page can be read, and there the
/// mistake is really gone.
#[test]
fn a_mistake_made_again_beside_a_half_tag_is_new_again() {
    let theme = theme("watch-again", &[(PAGE, "{{ one }}\n{{ two }}\n")]);
    let watching = Watching::start("watch-again", &theme, &JSON);
    watching.next_result();
    let one = || Some(vec![unknown_object("one")]);

    for (file, text, new, fixed) in [
        (HALF, "{% if ", None, None),
        (PAGE, "{{ two }}\n", Some(vec![]), None),
        (PAGE, "{{ one }}\n{{ two }}\n", one(), None),
        (PAGE, "{{ two }}\n", Some(vec![]), None),
        // Nothing can be checked here, so this says nothing about the page.
        (".theme-check.yml", "ignore: [\n", Some(vec![]), None),
        (PAGE, "{{ two }}\n{{ three }}\n", Some(vec![]), None),
        (
            ".theme-check.yml",
            "{}\n",
            Some(vec![unknown_object("three")]),
            None,
        ),
        (HALF, "", Some(vec![]), one()),
    ] {
        save(&theme, file, text);
        let result = watching.next_result();
        if new.is_some() {
            assert_eq!(messages(&result, "new"), new, "{file}: {text}");
        }
        let fixed_now = messages(&result, "fixed").map(|mut fixed| {
            fixed.retain(|message| message.starts_with("Unknown object"));
            fixed
        });
        assert_eq!(fixed_now, fixed, "{file}: {text}");
    }
}

/// The section isn't saved, but the half tag was there before too, so it hides nothing more.
#[test]
fn a_file_deleted_again_beside_a_half_tag_is_a_new_mistake_again() {
    const SNIPPET: &str = "snippets/price.liquid";
    let section = "{% render 'price' %}{{ one }}";
    let files = [
        (HALF, "{% if "),
        (SNIPPET, "a"),
        ("sections/a.liquid", section),
    ];
    let theme = theme("watch-deleted-again", &files);
    let watching = Watching::start("watch-deleted-again", &theme, &JSON);
    watching.next_result();
    let missing = || Some(vec!["'snippets/price.liquid' does not exist".to_string()]);
    delete(&theme, SNIPPET);
    assert_eq!(messages(&watching.next_result(), "new"), missing());
    save(&theme, SNIPPET, "a");
    assert_eq!(messages(&watching.next_result(), "new"), Some(vec![]));
    delete(&theme, SNIPPET);
    assert_eq!(messages(&watching.next_result(), "new"), missing());

    // Another half tag hides what's in the section, also in the runs after that.
    save(&theme, "sections/a.liquid", &format!("{section}{{% if "));
    watching.next_result();
    save(&theme, SNIPPET, "a");
    watching.next_result();
    delete(&theme, SNIPPET);
    watching.next_result();
    save(&theme, "sections/a.liquid", section);
    assert_eq!(messages(&watching.next_result(), "new"), Some(vec![]));
}

#[test]
fn one_of_two_alike_is_fixed_once_the_half_tag_is_gone() {
    let files = [(HALF, "{% if "), (PAGE, "{{ one }}\n{{ one }}\n")];
    let theme = theme("watch-twins", &files);
    let watching = Watching::start("watch-twins", &theme, &JSON);
    watching.next_result();
    for (file, text) in [(PAGE, "{{ one }}\n"), ("templates/cart.liquid", "a")] {
        save(&theme, file, text);
        assert_eq!(messages(&watching.next_result(), "fixed"), None);
    }
    save(&theme, HALF, "");
    let fixed = messages(&watching.next_result(), "fixed").unwrap();
    assert!(fixed.contains(&unknown_object("one")), "{fixed:?}");
}

#[test]
fn accepted_findings_leave_without_a_word() {
    const BASELINE: &str = ".themegate-baseline.json";
    let theme = theme("watch-accept", &[(PAGE, "{{ one }}\n")]);
    let mut accept = command_for("watch-accept", &["baseline", "write"], &theme);
    assert_eq!(run(&mut accept).code, Some(0));
    let accepted = fs::read_to_string(theme.join(BASELINE)).unwrap();
    delete(&theme, BASELINE);
    let watching = Watching::start("watch-accept", &theme, &JSON);
    assert_eq!(watching.next_result()["summary"]["warnings"], 1);

    save(&theme, BASELINE, &accepted);
    let result = watching.next_result();
    assert_eq!(result["summary"]["baselined"], 1);
    assert_eq!(messages(&result, "fixed"), Some(vec![]));

    // Half of it lists the accepted finding again, but that's neither new nor fixed later.
    save(&theme, PAGE, "{{ one }}\n{{ two }}\n");
    let new = Some(vec![unknown_object("two")]);
    assert_eq!(messages(&watching.next_result(), "new"), new);
    save(&theme, BASELINE, &accepted[..accepted.len() / 2]);
    let half = watching.next_result();
    assert_eq!(half["problems"][0]["code"], "bad-baseline");
    assert_eq!(half["summary"]["warnings"], 2);
    assert_eq!(messages(&half, "new"), Some(vec![]));
    assert_eq!(messages(&half, "fixed"), None);
    save(&theme, BASELINE, &accepted);
    let whole = watching.next_result();
    assert_eq!(messages(&whole, "new"), Some(vec![]));
    assert_eq!(messages(&whole, "fixed"), Some(vec![]));
}

/// The first file leads gate to the second, so it's read from now on too.
#[test]
fn a_file_that_comes_with_the_one_that_leads_to_it_is_named() {
    let files = [("shopify.app.toml", ""), ("extensions/a.txt", "")];
    let app = folder("watch-extension", &files);
    let watching = Watching::start("watch-extension", &app, &JSON);
    watching.next_result();

    let new = folder("watch-extension-new", &[]);
    fs::write(new.join("shopify.extension.toml"), "type = \"theme\"\n").unwrap();
    fs::create_dir(new.join("blocks")).unwrap();
    fs::write(new.join("blocks/star.liquid"), "{{ nothing }}").unwrap();
    fs::rename(new, app.join("extensions/new")).unwrap();
    let result = watching.next_result();
    assert_eq!(result["summary"]["warnings"], 1);
    let files = changed(&result);
    for file in ["shopify.extension.toml", "blocks/star.liquid"] {
        let file = format!("extensions/new/{file}");
        assert!(files.contains(&file.as_str()), "{file}: {files:?}");
    }
}

/// The paths are those of the findings in the same result.
#[test]
fn a_new_root_counts_for_the_names_too() {
    let theme = theme("watch-root", &[]);
    let watching = Watching::start("watch-root", &theme, &JSON);
    watching.next_result();
    save(&theme, ".theme-check.yml", "root: ./dist\n");
    let result = watching.next_result();
    assert_eq!(changed(&result), ["../.theme-check.yml"]);
}

#[test]
fn an_app_without_its_last_extension_has_nothing_to_check() {
    let files = [
        ("shopify.app.toml", ""),
        ("extensions/a/shopify.extension.toml", "type = \"theme\"\n"),
        ("extensions/a/blocks/star.liquid", "a"),
    ];
    let app = folder("watch-last", &files);
    let watching = Watching::start("watch-last", &app, &[]);
    watching.lines_until("Checked");
    delete(&app, "extensions/a");
    let lines = watching.lines_until("Checked");
    let nothing = "Nothing to check: this app has no theme app extension.";
    assert_eq!(lines[lines.len() - 2], nothing);
}

/// The example under "With --watch".
fn documented_text() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/output.md");
    let text = fs::read_to_string(file).unwrap();
    let (_, section) = text.split_once("\n## With --watch\n").unwrap();
    let (_, example) = section.split_once("```text\n").unwrap();
    example.split_once("\n```").unwrap().0.to_string()
}

#[test]
fn people_see_what_is_new_what_is_fixed_and_the_total() {
    let theme = theme("watch-text", &[(PAGE, "{{ one }}\n")]);
    let first = gate_check("watch-text", &theme, &[]).stdout;
    let watching = Watching::start("watch-text", &theme, &[]);
    // As without --watch, down to the last line.
    for line in first.lines() {
        assert_eq!(watching.next_line(), line);
    }

    save(&theme, PAGE, "\n{{ two }}\n");
    assert_eq!(
        watching.lines_until("Checked").join("\n"),
        documented_text()
    );

    save(&theme, PAGE, "\n{{ two }}\n");
    let total = "Checked 4 files: 0 errors, 1 warning, 0 infos";
    assert_eq!(watching.next_line(), total);
}

#[test]
fn an_editor_gets_every_finding_and_problem_between_two_lines() {
    let theme = theme("watch-all", &[(PAGE, "{{ one }}\n")]);
    let watching = Watching::start("watch-all", &theme, &["--list-all"]);
    let finding = "templates/page.liquid:1:4: warning[UndefinedObject]: Unknown object 'one' used.";
    for _ in 0..2 {
        let lines = watching.lines_until("Run ends");
        assert_eq!(lines[0], "Run begins");
        assert_eq!(lines[1], finding);
        let total = "Checked 4 files: 0 errors, 1 warning, 0 infos";
        assert_eq!(lines[lines.len() - 2], total);
        save(&theme, PAGE, "{{ one }}\n");
    }
    // For the save at the end of the loop.
    watching.lines_until("Run ends");

    save(&theme, ".theme-check.yml", "ignore: [\n");
    let lines = watching.lines_until("Run ends");
    assert!(
        lines[1].starts_with(".:1:1: error[bad-config]: The config "),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 4, "{lines:?}");
    let not_finished = "This run isn't finished, so there can be more to find.";
    assert_eq!(lines[2], not_finished);
}

#[test]
fn every_end_for_an_editor_has_a_beginning() {
    let theme = theme("watch-pairs", &[]);
    let watching = Watching::start("watch-pairs", &theme, &["--list-all"]);
    watching.lines_until("Run ends");

    let start = Instant::now();
    let mut lines = Vec::new();
    while !lines
        .iter()
        .any(|line: &String| line.contains("files-keep-changing"))
    {
        save(&theme, PAGE, "a");
        thread::sleep(Duration::from_millis(50));
        lines.extend(watching.line_until_now());
        assert!(start.elapsed() < Duration::from_secs(90));
    }
    lines.extend(watching.lines_until("Run ends"));
    lines.extend(watching.lines_until("Run ends"));
    let marks: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("Run "))
        .collect();
    for pair in marks.chunks(2) {
        assert_eq!(pair, ["Run begins", "Run ends"], "{lines:?}");
    }
}

#[test]
fn a_warning_that_comes_back_is_shown_again() {
    const CONFIG: &str = ".theme-check.yml";
    let theme = theme("watch-warning", &[(CONFIG, "require: ./a.js\n")]);
    let messages = theme.with_extension("messages");
    let mut command = watch_command("watch-warning", &theme, &JSON);
    command.stderr(fs::File::create(&messages).unwrap());
    let watching = Watching::start_command(command);
    watching.next_result();
    // Not after each save, but once it was gone.
    for (config, times) in [
        ("require: ./b.js\n", 1),
        ("{}\n", 1),
        ("require: ./a.js\n", 2),
    ] {
        save(&theme, CONFIG, config);
        watching.next_result();
        let messages = fs::read_to_string(&messages).unwrap();
        let warning = "loads custom checks with `require`";
        assert_eq!(messages.matches(warning).count(), times, "{config}");
    }
}

/// Breaks the theme in one way and repairs it. Both have to give what a fresh run gives.
fn break_and_repair(name: &str, code: &str, break_it: fn(&Path), repair_it: fn(&Path)) {
    let files = [
        ("sections/a.liquid", "{{ one }}"),
        ("templates/a.json", "{}"),
    ];
    let theme = theme(name, &files);
    let watching = Watching::start(name, &theme, &JSON);
    let whole = without_watch(&watching.next_result());
    assert_eq!(whole["finished"], true);

    break_it(&theme);
    let broken = watching.next_result();
    assert_eq!(broken["finished"], false, "{name}");
    assert_eq!(broken["problems"][0]["code"], code, "{name}");
    assert_eq!(messages(&broken, "fixed"), None, "{name}");
    // A check that is stopped by the system prints nothing, so there's nothing to compare.
    if code != "crashed" {
        assert_eq!(without_watch(&broken), fresh_result(name, &theme), "{name}");
    }

    repair_it(&theme);
    let repaired = watching.next_result();
    assert_eq!(without_watch(&repaired), whole, "{name}");
    assert_eq!(messages(&repaired, "new"), Some(vec![]), "{name}");
}

#[test]
fn a_run_that_could_not_finish_never_looks_clean() {
    const CONFIG: &str = ".theme-check.yml";
    const TEMPLATE: &str = "templates/a.json";
    break_and_repair(
        "watch-config",
        "bad-config",
        |theme| save(theme, CONFIG, "ignore: [\n"),
        |theme| delete(theme, CONFIG),
    );
    break_and_repair(
        "watch-crash",
        "crashed",
        |theme| save(theme, TEMPLATE, &"[".repeat(1_000_000)),
        |theme| save(theme, TEMPLATE, "{}"),
    );
    break_and_repair(
        "watch-schema",
        "unreadable-schema",
        |theme| save(theme, "sections/b.liquid", "{% schema %}{,{% endschema %}"),
        |theme| delete(theme, "sections/b.liquid"),
    );
    break_and_repair(
        "watch-moved",
        "no-theme",
        |theme| fs::rename(theme, theme.with_extension("away")).unwrap(),
        |theme| fs::rename(theme.with_extension("away"), theme).unwrap(),
    );
}

#[test]
fn a_locked_file_or_folder_gives_an_unfinished_result() {
    use std::os::unix::fs::PermissionsExt;
    const LOCKED: u32 = 0o000;
    fn set_mode(theme: &Path, path: &str, mode: u32) {
        fs::set_permissions(theme.join(path), fs::Permissions::from_mode(mode)).unwrap();
    }
    let trial = theme("watch-locked-trial", &[]);
    set_mode(&trial, "layout/theme.liquid", LOCKED);
    if fs::read(trial.join("layout/theme.liquid")).is_ok() {
        // Root may read everything.
        return;
    }
    break_and_repair(
        "watch-locked-file",
        "unreadable-file",
        |theme| set_mode(theme, "templates/a.json", LOCKED),
        |theme| set_mode(theme, "templates/a.json", 0o644),
    );
    break_and_repair(
        "watch-locked-folder",
        "unreadable-file",
        |theme| set_mode(theme, "sections", LOCKED),
        |theme| set_mode(theme, "sections", 0o755),
    );
}

#[test]
fn what_makes_no_run_possible_at_the_start_ends_it_with_2() {
    let clean = theme("watch-start", &[]);
    let no_theme = folder("watch-start-empty", &[]);
    for (theme, options, code) in [
        (&no_theme, vec!["--format", "json"], "no-theme"),
        (&clean, vec!["--format=json", "--wrong"], "wrong-options"),
        (
            &clean,
            vec!["--format", "json", "--fail-level", "error"],
            "wrong-options",
        ),
    ] {
        let mut command = command_for("watch-start", &["check", "--watch"], theme);
        let run = run(command.args(options));
        assert_eq!(run.code, Some(2), "{code}");
        assert_eq!(run.stdout.lines().count(), 1, "{}", run.stdout);
        let result: Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(result["problems"][0]["code"], code);
        let message = result["problems"][0]["message"].as_str().unwrap();
        assert!(run.stderr.contains(message), "{}", run.stderr);
    }

    let mut command = command_for("watch-start", &["check", "--watch"], &clean);
    let github = run(command.args(["--format", "github"]));
    assert!(github.stderr.contains("can't be used with --format github"));
    assert_eq!(github.code, Some(2));
    let list_all = gate_check("watch-start", &clean, &["--list-all"]);
    assert!(list_all.stderr.contains("--watch"), "{}", list_all.stderr);
    assert_eq!(list_all.code, Some(2));
}

/// Shopify is asked for its list once. A check that asked again would wait forever here.
#[test]
fn the_object_list_is_asked_for_until_that_has_worked() {
    let theme = theme("watch-list", &[(PAGE, "{{ one }}")]);
    let list = SlowList::new("watch-list", &theme);
    let watching = Watching::start_command(list.command("watch-list", &theme, &JSON));
    watching.next_result();

    // The first check took its saved copy, so this one asks again.
    let whole_list = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let latest = whole_list.join("theme-liquid-docs/data/latest.json");
    fs::copy(latest, list.first_file()).unwrap();
    save(&theme, PAGE, "{{ two }}");
    watching.next_result();

    list.let_checks_go();
    list.hold_checks();
    save(&theme, PAGE, "{{ three }}");
    let result = watching.next_result();
    assert_eq!(result["finished"], true);
    assert_eq!(result["summary"]["warnings"], 1);
}

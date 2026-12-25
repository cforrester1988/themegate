//! `gate check --watch` goes when it should and leaves no program behind.

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::common::small_themes::theme;
use crate::watching::SlowList;

const PAGE: &str = "templates/page.liquid";
/// The documentation promises 5 seconds, but not on a computer that is busy with other tests.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

struct Started {
    program: Child,
    output: BufReader<ChildStdout>,
    /// While it's there, the check waits.
    held: Option<fs::File>,
}

/// Starts gate with a check that waits, or lets it finish its first one and wait for a save.
fn start(name: &str, theme: &Path, is_idle: bool, wrap: fn(Command) -> Command) -> Started {
    let list = SlowList::new(name, theme);
    if !is_idle {
        list.hold_checks();
    }
    let mut command = wrap(list.command(name, theme, &["--format", "json"]));
    let mut program = command.stdout(Stdio::piped()).spawn().unwrap();
    let mut output = BufReader::new(program.stdout.take().unwrap());
    let mut held = None;
    if is_idle {
        output.read_line(&mut String::new()).unwrap();
    } else {
        held = Some(list.wait_for_check());
        list.let_checks_go();
    }
    assert!(!programs_on(theme).is_empty());
    Started {
        program,
        output,
        held,
    }
}

/// The programs that work on the theme, by what `ps` says about them.
fn programs_on(theme: &Path) -> Vec<String> {
    let output = Command::new("ps")
        .args(["-A", "-ww", "-o", "stat=,args="])
        .output()
        .unwrap();
    let output = String::from_utf8_lossy(&output.stdout).into_owned();
    let theme = theme.to_str().unwrap();
    let programs = output.lines().map(str::trim);
    // A program that has ended stays in the list as a `Z` until its parent has asked.
    let programs = programs.filter(|line| line.contains(theme) && !line.starts_with('Z'));
    programs.map(str::to_string).collect()
}

fn expect_no_program_on(theme: &Path) {
    let start = Instant::now();
    while !programs_on(theme).is_empty() {
        let left = programs_on(theme);
        assert!(start.elapsed() < LONGEST_WAIT, "still there: {left:?}");
        thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn ctrl_c_ends_it() {
    for is_idle in [true, false] {
        let theme = theme("ctrl-c", &[]);
        let mut started = start("ctrl-c", &theme, is_idle, |mut command| {
            // A terminal sends the signal to the whole group.
            command.process_group(0);
            command
        });
        let group = started.program.id();
        let sent = Command::new("sh")
            .args(["-c", &format!("kill -INT -{group}")])
            .status()
            .unwrap();
        assert!(sent.success());

        let status = started.program.wait().unwrap();
        assert_eq!(status.signal(), Some(2));
        expect_no_program_on(&theme);
    }
}

#[test]
fn a_reader_that_goes_ends_it_with_the_next_result() {
    for is_idle in [true, false] {
        let theme = theme("gone-reader", &[]);
        let mut started = start("gone-reader", &theme, is_idle, |command| command);
        drop(started.output);
        fs::write(theme.join(PAGE), "saved").unwrap();
        drop(started.held);

        let status = started.program.wait().unwrap();
        // Not 0 or 1, which stand for a finished run.
        assert_eq!(status.code(), Some(2));
        expect_no_program_on(&theme);
    }
}

#[test]
fn it_ends_when_the_shell_that_started_it_is_killed() {
    for is_idle in [true, false] {
        let theme = theme("killed-shell", &[]);
        let mut started = start("killed-shell", &theme, is_idle, |command| {
            let mut shell = Command::new("sh");
            // With a command after it, the shell doesn't become gate but stays its parent.
            shell.args(["-c", "\"$0\" \"$@\"; echo ended"]);
            shell.arg(command.get_program()).args(command.get_args());
            for (name, value) in command.get_envs() {
                shell.env(name, value.unwrap());
            }
            shell
        });
        started.program.kill().unwrap();
        started.program.wait().unwrap();

        // Neither a save nor a reader that goes tells gate about it.
        expect_no_program_on(&theme);
        drop(started.output);
        drop(started.held);
    }
}

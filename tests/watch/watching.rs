//! Starts `gate check --watch` for a test, reads what it prints, and always stops it.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::common::small_themes;
use crate::common::{command_for, gate_check};

/// Far more than it takes, because other tests run at the same time.
const LONGEST_WAIT: Duration = Duration::from_secs(90);

pub struct Watching {
    pub program: Child,
    lines: Receiver<String>,
}

impl Watching {
    pub fn start(name: &str, theme: &Path, options: &[&str]) -> Watching {
        Watching::start_command(watch_command(name, theme, options))
    }

    pub fn start_command(mut command: Command) -> Watching {
        let mut program = command.stdout(Stdio::piped()).spawn().unwrap();
        let lines = read_lines(program.stdout.take().unwrap());
        Watching { program, lines }
    }

    pub fn next_line(&self) -> String {
        self.lines
            .recv_timeout(LONGEST_WAIT)
            .expect("gate printed nothing")
    }

    /// The lines up to the one that begins so, without the line breaks.
    pub fn lines_until(&self, start: &str) -> Vec<String> {
        let mut lines = vec![self.next_line()];
        while !lines[lines.len() - 1].starts_with(start) {
            lines.push(self.next_line());
        }
        lines
    }

    pub fn next_result(&self) -> Value {
        serde_json::from_str(&self.next_line()).unwrap()
    }

    /// Doesn't wait for one.
    pub fn result_until_now(&self) -> Option<Value> {
        let line = self.line_until_now()?;
        Some(serde_json::from_str(&line).unwrap())
    }

    /// Doesn't wait for one either.
    pub fn line_until_now(&self) -> Option<String> {
        self.lines.try_recv().ok()
    }
}

impl Drop for Watching {
    fn drop(&mut self) {
        // It may have ended already.
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

pub fn watch_command(name: &str, theme: &Path, options: &[&str]) -> Command {
    let mut command = command_for(name, &["check", "--watch"], theme);
    command.args(options);
    command
}

/// Saves in one step, with any new folders. `fs::write` empties the file first, and when the disk
/// is slow just then, gate rightly has a result for the empty file.
pub fn save(theme: &Path, path: &str, text: &str) {
    let file = theme.join(path);
    let mut new = file.as_path();
    while !new.parent().unwrap().exists() {
        new = new.parent().unwrap();
    }
    let prepared = empty_place_beside(theme);
    let inside = file.strip_prefix(new.parent().unwrap()).unwrap();
    fs::create_dir_all(prepared.join(inside).parent().unwrap()).unwrap();
    fs::write(prepared.join(inside), text).unwrap();
    fs::rename(prepared.join(new.file_name().unwrap()), new).unwrap();
}

/// Also in one step, for a file or a whole folder.
pub fn delete(theme: &Path, path: &str) {
    let gone = empty_place_beside(theme).join("gone");
    fs::rename(theme.join(path), gone).unwrap();
}

/// A folder on the same disk that gate doesn't look at.
fn empty_place_beside(theme: &Path) -> PathBuf {
    let place = theme.with_extension("beside");
    if place.exists() {
        fs::remove_dir_all(&place).unwrap();
    }
    fs::create_dir(&place).unwrap();
    place
}

/// The lines as they come. The thread ends with the program.
fn read_lines(output: ChildStdout) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    receiver
}

/// The result without what only `--watch` adds.
pub fn without_watch(result: &Value) -> Value {
    let mut result = result.clone();
    result.as_object_mut().unwrap().remove("watch").unwrap();
    result
}

pub fn fresh_result(name: &str, theme: &Path) -> Value {
    let run = gate_check(name, theme, &["--format", "json"]);
    serde_json::from_str(&run.stdout).unwrap_or_else(|_| panic!("{}", run.stderr))
}

/// What a result says about the files, such as `["snippets/a.liquid"]`.
pub fn changed(result: &Value) -> Vec<&str> {
    let files = result["watch"]["changed"].as_array().unwrap();
    files.iter().map(|file| file.as_str().unwrap()).collect()
}

/// An object list that a check can be made to wait for, so that a test knows when a check has
/// begun and that it isn't done yet.
pub struct SlowList {
    folder: PathBuf,
}

impl SlowList {
    /// There's nothing in the list at first, so a check takes the copy that an earlier one has
    /// saved, and the next check asks again.
    pub fn new(name: &str, theme: &Path) -> SlowList {
        gate_check(name, theme, &[]);
        let folder = small_themes::folder(&format!("{name}-slow-list"), &[]);
        fs::create_dir(folder.join("data")).unwrap();
        SlowList { folder }
    }

    pub fn command(&self, name: &str, theme: &Path, options: &[&str]) -> Command {
        let mut command = watch_command(name, theme, options);
        command.env("SHOPIFY_TLD_ROOT", &self.folder);
        command
    }

    /// From now on, checks wait at the first file that they read of the list.
    pub fn hold_checks(&self) {
        let made = Command::new("mkfifo")
            .arg(self.first_file())
            .status()
            .unwrap();
        assert!(made.success());
    }

    /// Comes back once a check waits. That check goes on when the file is dropped.
    pub fn wait_for_check(&self) -> fs::File {
        fs::OpenOptions::new()
            .write(true)
            .open(self.first_file())
            .unwrap()
    }

    /// Later checks don't wait any more.
    pub fn let_checks_go(&self) {
        fs::remove_file(self.first_file()).unwrap();
    }

    /// The one that says which list is the newest.
    pub fn first_file(&self) -> PathBuf {
        self.folder.join("data/latest.json")
    }
}

//! Runs `gate check` for the tests without touching the object list that
//! Shopify's tools share on this machine.

#[allow(dead_code, reason = "not every file of tests writes files")]
pub mod read_only;
#[allow(dead_code, reason = "not every file of tests makes themes")]
pub mod small_themes;

use std::fs;
use std::path::Path;
use std::process::Command;

pub struct CheckRun {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// `name` has to be different for every test, because tests run at the same time
/// and Shopify's library writes the object list to the home folder.
#[allow(dead_code, reason = "not every file of tests checks a theme")]
pub fn gate_check(name: &str, theme: &Path, options: &[&str]) -> CheckRun {
    run(command(name, theme).args(options))
}

pub fn run(command: &mut Command) -> CheckRun {
    let output = command.output().unwrap();
    CheckRun {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// The code and the JSON of `gate render`.
#[allow(dead_code, reason = "not every file of tests renders a theme")]
pub fn render_report(
    name: &str,
    path: &Path,
    options: &[&str],
) -> (Option<i32>, serde_json::Value) {
    let mut command = command_for(name, &["render", "--format", "json"], path);
    let CheckRun {
        code,
        stdout,
        stderr,
    } = run(command.args(options));
    let report = serde_json::from_str(&stdout);
    (code, report.unwrap_or_else(|_| panic!("{stdout}{stderr}")))
}

/// `gate check` ready to start, for a test that needs more than its output.
#[allow(dead_code, reason = "not every file of tests checks a theme")]
pub fn command(name: &str, theme: &Path) -> Command {
    command_for(name, &["check"], theme)
}

/// The same for another command that checks the theme.
pub fn command_for(name: &str, words: &[&str], theme: &Path) -> Command {
    let object_list = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference-themes");
    let object_list = object_list.join("theme-liquid-docs");
    assert!(
        object_list.is_dir(),
        "Run python3 scripts/reference_themes.py first, the tests use what it downloads"
    );
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("homes")
        .join(name);
    fs::create_dir_all(&home).unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_gate"));
    command
        .args(words)
        .arg(theme)
        .env("SHOPIFY_TLD_ROOT", object_list)
        // macOS keeps the list under HOME and ignores the second one.
        .env("HOME", &home)
        .env("XDG_CACHE_HOME", home.join("cache"));
    command
}

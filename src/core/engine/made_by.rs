//! Checks that the engine's files are complete and belong to this gate, before they're
//! loaded. A file from another version could work and give slightly other results.

use std::collections::BTreeMap;
use std::env::consts::{ARCH, OS};
use std::fs;
use std::path::Path;

use serde::Deserialize;

/// scripts/liquid_engine.py has to name the same versions, and Cargo.toml that of wasmtime.
const RUBY: &str = "3.3.3";
const LIQUID: &str = "5.14.1";
const WASMTIME: &str = "52.0.1";

/// What the script notes in the file `made-by`.
#[derive(Deserialize)]
struct MadeBy {
    ruby: String,
    liquid: String,
    wasmtime: String,
    /// The processor and the system, such as `x86_64-linux`.
    system: String,
    files: BTreeMap<String, MadeFile>,
}

/// The file has a checksum too. Comparing 55 MB would take time at every start, so that
/// is left to the script, and to npm for an installed package.
#[derive(Deserialize)]
struct MadeFile {
    size: u64,
}

/// The error is the reason why the files can't be used.
pub fn check(folder: &Path) -> Result<(), String> {
    let text = fs::read_to_string(folder.join("made-by"))
        .map_err(|error| format!("its file made-by can't be read: {error}"))?;
    let made_by: MadeBy = serde_json::from_str(&text)
        .map_err(|error| format!("its file made-by is damaged or too old: {error}"))?;

    for (name, found, needed) in [
        ("Ruby", &made_by.ruby, RUBY),
        ("Liquid", &made_by.liquid, LIQUID),
        ("wasmtime", &made_by.wasmtime, WASMTIME),
    ] {
        if found != needed {
            return Err(format!(
                "it was made with {name} {found}, and this gate needs {needed}."
            ));
        }
    }
    let system = format!("{ARCH}-{OS}");
    if made_by.system != system {
        return Err(format!(
            "it was made for {}, and this gate runs on {system}.",
            made_by.system
        ));
    }
    for (name, made) in &made_by.files {
        let found = fs::metadata(folder.join(name))
            .map_err(|error| format!("its file {name} can't be read: {error}"))?;
        if found.len() != made.size {
            return Err(format!(
                "its file {name} is damaged. It has {} bytes instead of {}.",
                found.len(),
                made.size
            ));
        }
    }
    Ok(())
}

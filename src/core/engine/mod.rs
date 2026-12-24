//! Renders Liquid with Shopify's own Ruby engine.
//!
//! Ruby is a WebAssembly program that runs inside gate. It gets its work as lines
//! of JSON on standard input, answers on standard output, and ends. It has no files
//! and no network. The Ruby side is in the folder `ruby`.

mod compiled_ruby;
mod made_by;
mod run;
pub mod store;
mod system_calls;

#[cfg(test)]
mod shopify_specs;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unknown_tests;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::core::error::Error;
use compiled_ruby::CompiledRuby;
use run::Ending;
use store::Store;

/// gate's own Ruby files. `loader.rb` isn't among them, because it loads them.
const RUBY_FILES: [(&str, &str); 13] = [
    ("main.rb", include_str!("ruby/main.rb")),
    ("attached_files.rb", include_str!("ruby/attached_files.rb")),
    ("early_exits.rb", include_str!("ruby/early_exits.rb")),
    ("filter_calls.rb", include_str!("ruby/filter_calls.rb")),
    ("names.rb", include_str!("ruby/names.rb")),
    ("parse_context.rb", include_str!("ruby/parse_context.rb")),
    ("render_context.rb", include_str!("ruby/render_context.rb")),
    ("shopify_liquid.rb", include_str!("ruby/shopify_liquid.rb")),
    ("templates.rb", include_str!("ruby/templates.rb")),
    ("theme_data.rb", include_str!("ruby/theme_data.rb")),
    ("unknown.rb", include_str!("ruby/unknown.rb")),
    (
        "unknown_in_tags.rb",
        include_str!("ruby/unknown_in_tags.rb"),
    ),
    ("unknown_tags.rb", include_str!("ruby/unknown_tags.rb")),
];

pub struct Engine {
    ruby: CompiledRuby,
    /// Shopify's gem and Ruby's own library, as scripts/liquid_engine.py wrote them.
    library: Vec<u8>,
}

/// What all renders of a run have in common.
#[derive(Serialize)]
pub struct Shared {
    /// The text of the theme's Liquid files by path.
    pub files: BTreeMap<String, String>,
    pub data: Store,
    /// The names of all filters that Shopify has. One that isn't built here gives an
    /// unknown value, and any other name is a mistake.
    pub shopify_filters: Vec<String>,
}

/// One file to render, with its data.
#[derive(Serialize)]
pub struct Render {
    /// The file's path in the theme without `.liquid`, such as `sections/header`.
    pub name: String,
    /// What every file can read, such as `product`, beside the globals of the store.
    pub globals: Map<String, Value>,
    /// What only this file can read, and not the snippets it renders.
    pub variables: Map<String, Value>,
    /// Report variables and properties that don't exist.
    pub strict_names: bool,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct Rendered {
    pub text: String,
    pub errors: Vec<LiquidError>,
    /// Where the text may differ from Shopify's, each place and cause once. Whatever
    /// depends on such a value isn't listed again.
    pub unknown_values: Vec<UnknownValue>,
}

/// A value that gate can't know. It counts as present in a condition, and a comparison
/// with it as true.
#[derive(Debug, Deserialize, PartialEq)]
pub struct UnknownValue {
    /// The file where it came up, named as in `Render`.
    pub name: String,
    pub line: Option<usize>,
    /// Such as `the filter payment_button`. The same cause has the same text everywhere.
    pub cause: String,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct LiquidError {
    /// The file with the mistake, named as in `Render`. It can be a snippet.
    pub name: String,
    pub line: Option<usize>,
    pub message: String,
}

/// A line that Ruby answers with.
#[derive(Deserialize)]
#[serde(untagged)]
enum Answer {
    Rendered(Rendered),
    Failed { failed: String },
}

impl Engine {
    /// `folder` is the one that `installed_folder` gives, except in tests.
    pub fn load(folder: &Path) -> Result<Engine, Error> {
        made_by::check(folder).map_err(|reason| cannot_load(folder, &reason))?;
        let library = fs::read(folder.join("library")).map_err(|error| {
            cannot_load(folder, &format!("its file library can't be read: {error}"))
        })?;
        let ruby = CompiledRuby::load(&folder.join("ruby.cwasm")).map_err(|error| {
            let reason =
                format!("this computer's processor can't run it, or it's damaged. {error:#}");
            cannot_load(folder, &reason)
        })?;
        Ok(Engine { ruby, library })
    }

    /// Renders everything with one start of Ruby. The results come in the order of
    /// `renders`.
    ///
    /// The outer error means that nothing could be rendered. An inner one is about
    /// that render only, such as an endless loop.
    pub fn render_all(
        &self,
        shared: &Shared,
        renders: &[Render],
    ) -> Result<Vec<Result<Rendered, Error>>, Error> {
        let mut results = Vec::new();
        while results.len() < renders.len() {
            let (answers, ending) = self.answers(shared, &renders[results.len()..])?;
            results.extend(answers);
            // Ruby ends with the render it was stopped in, and the rest gets a new start.
            let stopped = !matches!(ending, Ending::NeedsFreshStart);
            if stopped && results.len() < renders.len() {
                let name = &renders[results.len()].name;
                let message = format!("{name} couldn't be rendered: {ending}");
                results.push(Err(Error::new(message)));
            }
        }
        Ok(results)
    }

    /// Starts Ruby once. There are fewer answers than renders when it was stopped.
    fn answers(
        &self,
        shared: &Shared,
        renders: &[Render],
    ) -> Result<(Vec<Result<Rendered, Error>>, Ending), Error> {
        let mut input = json_line(shared)?;
        for render in renders {
            input.extend(json_line(render)?);
        }
        let run = self.ruby.run(&self.library, &RUBY_FILES, &input)?;

        // Each line ends with a line break, so what follows the last one is unfinished.
        let mut lines: Vec<&str> = run.output.split('\n').collect();
        lines.pop();
        // The first line says that the engine is ready, and each other one is an answer.
        let Some((_ready, answer_lines)) = lines.split_first() else {
            let message = format!("The Liquid engine couldn't start: {}", run.ending);
            return Err(Error::new(message));
        };
        let mut answers = Vec::new();
        for (line, render) in answer_lines.iter().zip(renders) {
            answers.push(read_answer(line, &render.name)?);
        }
        Ok((answers, run.ending))
    }
}

/// Where the engine's files are: beside the program, or for a debug build in the
/// repository, where scripts/liquid_engine.py puts them.
pub fn installed_folder() -> Result<PathBuf, Error> {
    let program = env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|error| Error::new(format!("gate can't find its own folder: {error}")))?;
    let beside = program.with_file_name("liquid-engine");
    if cfg!(debug_assertions) && !beside.exists() {
        return Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("liquid-engine"));
    }
    Ok(beside)
}

fn cannot_load(folder: &Path, reason: &str) -> Error {
    Error::new(format!(
        "The Liquid engine in {} can't be used: {reason}\n\
         Install themegate again. In its repository, run python3 scripts/liquid_engine.py",
        folder.display()
    ))
}

fn json_line(value: &impl Serialize) -> Result<Vec<u8>, Error> {
    let mut line = serde_json::to_vec(value)
        .map_err(|error| Error::new(format!("The data can't be sent to Liquid: {error}")))?;
    line.push(b'\n');
    Ok(line)
}

fn read_answer(line: &str, name: &str) -> Result<Result<Rendered, Error>, Error> {
    match serde_json::from_str(line) {
        Ok(Answer::Rendered(rendered)) => Ok(Ok(rendered)),
        Ok(Answer::Failed { failed }) => {
            let message = format!("{name} couldn't be rendered: {failed}");
            Ok(Err(Error::new(message)))
        }
        Err(error) => Err(Error::new(format!(
            "The Liquid engine gave an answer that can't be read: {error}"
        ))),
    }
}

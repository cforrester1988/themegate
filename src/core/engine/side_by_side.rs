//! Renders a list of files with one or more engines at the same time, because one engine
//! uses only one of the computer's cores. The results are the same with any number.

use std::panic::resume_unwind;
use std::sync::Arc;
use std::thread;

use serde::Deserialize;
use serde::Serialize;

use super::Engine;
use super::RUBY_FILES;
use super::Render;
use super::Rendered;
use super::Shared;
use super::run::Ending;
use super::run::MOST_STEPS;
use super::run::Run;
use super::waiting::Task;
use super::waiting::Waiting;
use crate::core::error::Error;

/// Each takes 50 MB. On 8 cores that other programs used too, a theme with 81 sections took
/// 21 seconds with one engine, 16 with two, 10 with four and 9 with eight. More help little,
/// because each engine has to parse the snippets that all sections use.
const MOST_ENGINES: usize = 4;

/// A line that Ruby answers with.
#[derive(Deserialize)]
#[serde(untagged)]
enum Answer {
    Rendered(Rendered),
    Failed { failed: String },
}

/// What became of one render. The error is about that render only, such as an endless loop.
type Outcome = Result<Rendered, Error>;

/// One render that an engine has taken.
struct Done {
    /// Its place in the list.
    index: usize,
    outcome: Outcome,
    /// Whether it could end in another way as the first one of an engine.
    is_doubtful: bool,
}

/// How many engines suit this computer.
pub fn engines_for_this_computer() -> usize {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    cores.min(MOST_ENGINES)
}

impl Engine {
    /// Renders everything with one engine. The results come in the order of `renders`, and
    /// the error means that nothing could be rendered.
    #[cfg(test)]
    pub fn render_all(&self, shared: &Shared, renders: &[Render]) -> Result<Vec<Outcome>, Error> {
        self.render_side_by_side(shared, renders, 1)
    }

    /// The same with this many engines, or fewer when there's less to render.
    pub fn render_side_by_side(
        &self,
        shared: &Shared,
        renders: &[Render],
        engines: usize,
    ) -> Result<Vec<Outcome>, Error> {
        let start = json_line(shared)?;
        let waiting = Arc::new(waiting_for(renders)?);
        let work = || self.render_waiting(&start, renders, &waiting);

        let mut done: Vec<(usize, Outcome)> = Vec::new();
        thread::scope(|scope| {
            let engines = engines.min(renders.len());
            let threads: Vec<_> = (0..engines).map(|_| scope.spawn(work)).collect();
            for thread in threads {
                // A panic goes on here, where the caller can catch it.
                done.extend(thread.join().unwrap_or_else(|panic| resume_unwind(panic))?);
            }
            Ok::<(), Error>(())
        })?;
        done.sort_by_key(|(index, _)| *index);
        Ok(done.into_iter().map(|(_, outcome)| outcome).collect())
    }

    /// The work of one engine. It takes what waits until nothing is left.
    fn render_waiting(
        &self,
        start: &[u8],
        renders: &[Render],
        waiting: &Arc<Waiting>,
    ) -> Result<Vec<(usize, Outcome)>, Error> {
        let mut results = Vec::new();
        // Ruby ends with a render that has to be stopped, and the rest gets a new start.
        while !waiting.is_empty() {
            let run = self.ruby.run(&self.library, &RUBY_FILES, start, waiting)?;
            for done in outcomes(run, renders)? {
                let outcome = if done.is_doubtful {
                    self.render_alone(start, renders, waiting, done.index)?
                } else {
                    done.outcome
                };
                results.push((done.index, outcome));
            }
        }
        Ok(results)
    }

    /// Renders one of them again with an engine of its own.
    fn render_alone(
        &self,
        start: &[u8],
        renders: &[Render],
        waiting: &Waiting,
        index: usize,
    ) -> Result<Outcome, Error> {
        let only_one = Arc::new(waiting.only(index));
        let run = self
            .ruby
            .run(&self.library, &RUBY_FILES, start, &only_one)?;
        let mut done = outcomes(run, renders)?;
        match done.pop() {
            Some(done) => Ok(done.outcome),
            None => Err(Error::new("The Liquid engine took no work")),
        }
    }
}

/// The list that the engines take from.
pub fn waiting_for(renders: &[Render]) -> Result<Waiting, Error> {
    let tasks: Result<Vec<Task>, Error> = renders
        .iter()
        .enumerate()
        .map(|(index, render)| {
            Ok(Task {
                index,
                file: render.name.clone(),
                line: json_line(render)?,
            })
        })
        .collect();
    Ok(Waiting::new(tasks?))
}

/// What became of each render that one start of Ruby has taken.
fn outcomes(run: Run, renders: &[Render]) -> Result<Vec<Done>, Error> {
    // Each line ends with a line break, so what follows the last one is unfinished.
    let mut lines: Vec<&str> = run.output.split('\n').collect();
    lines.pop();
    // The first line says that the engine is ready, and each other one is an answer.
    let Some((_ready, answers)) = lines.split_first() else {
        let message = format!("The Liquid engine couldn't start: {}", run.ending);
        return Err(Error::new(message));
    };
    let mut done = Vec::new();
    for (place, index) in run.taken.iter().enumerate() {
        let name = &renders[*index].name;
        let outcome = match answers.get(place) {
            Some(line) => read_answer(line, name)?,
            // Ruby was stopped in this one.
            None => Err(cannot_render(name, &run.ending.to_string())),
        };
        // A render has less memory after others, and needs fewer steps because it finds
        // files that they have parsed. Parsing a whole theme takes less than half of them.
        // One that takes too long after others does so by itself too.
        let steps = run.steps.get(place).copied().unwrap_or(0);
        let took_too_long = answers.len() <= place && matches!(run.ending, Ending::TooManySteps);
        let may_differ = outcome.is_err() && !took_too_long || steps > MOST_STEPS / 2;
        done.push(Done {
            index: *index,
            outcome,
            is_doubtful: place > 0 && may_differ,
        });
    }
    Ok(done)
}

fn read_answer(line: &str, name: &str) -> Result<Outcome, Error> {
    match serde_json::from_str(line) {
        Ok(Answer::Rendered(rendered)) => Ok(Ok(rendered)),
        Ok(Answer::Failed { failed }) => Ok(Err(cannot_render(name, &failed))),
        Err(error) => Err(Error::new(format!(
            "The Liquid engine gave an answer that can't be read: {error}"
        ))),
    }
}

fn cannot_render(name: &str, reason: &str) -> Error {
    Error::new(format!("{name} couldn't be rendered: {reason}"))
}

pub fn json_line(value: &impl Serialize) -> Result<Vec<u8>, Error> {
    let mut line = serde_json::to_vec(value)
        .map_err(|error| Error::new(format!("The data can't be sent to Liquid: {error}")))?;
    line.push(b'\n');
    Ok(line)
}

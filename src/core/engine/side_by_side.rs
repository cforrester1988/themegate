//! Renders a list of files with one or more engines at the same time, because one engine
//! uses only one of the computer's cores. The results are the same with any number.

use std::panic::resume_unwind;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::thread;

use serde::Deserialize;
use serde::Serialize;

use super::Engine;
use super::RUBY_FILES;
use super::Render;
use super::Rendered;
use super::Shared;
use super::run::Ending;
use super::run::MEMORY_ALONE;
use super::run::MEMORY_BESIDE_OTHERS;
use super::run::MOST_STEPS;
use super::run::Run;
use super::waiting::Task;
use super::waiting::Waiting;
use crate::core::error::Error;

/// Each usually takes 50 MB. On 8 cores that other programs used too, a theme with 81 sections took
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
    /// Whether it would end in the same way in an engine of its own. Otherwise the outcome
    /// would depend on which renders each engine took.
    is_final: bool,
}

/// What all engines of a run work on.
struct Work<'a> {
    engine: &'a Engine,
    /// What Ruby reads first.
    start: Vec<u8>,
    renders: &'a [Render],
    waiting: Arc<Waiting>,
    /// Held by an engine that uses more memory than the others may.
    alone: Mutex<()>,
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
        let work = Work {
            engine: self,
            start: json_line(shared)?,
            renders,
            waiting: Arc::new(waiting_for(renders)?),
            alone: Mutex::new(()),
        };

        let mut done: Vec<(usize, Outcome)> = Vec::new();
        thread::scope(|scope| {
            let engines = engines.min(renders.len());
            let threads: Vec<_> = (0..engines)
                .map(|_| scope.spawn(|| work.take_until_done()))
                .collect();
            for thread in threads {
                // A panic goes on here, where the caller can catch it.
                done.extend(thread.join().unwrap_or_else(|panic| resume_unwind(panic))?);
            }
            Ok::<(), Error>(())
        })?;
        done.sort_by_key(|(index, _)| *index);
        Ok(done.into_iter().map(|(_, outcome)| outcome).collect())
    }
}

impl Work<'_> {
    /// What one engine does.
    fn take_until_done(&self) -> Result<Vec<(usize, Outcome)>, Error> {
        let mut results = Vec::new();
        // Ruby ends with a render that has to be stopped, and the rest gets a new start.
        while !self.waiting.is_empty() {
            let run = self.run(&self.waiting, MEMORY_BESIDE_OTHERS)?;
            for done in done_in(run, self.renders)? {
                let outcome = if done.is_final {
                    done.outcome
                } else {
                    self.render_alone(done.index)?
                };
                results.push((done.index, outcome));
            }
        }
        Ok(results)
    }

    /// Renders one of them again with an engine of its own.
    fn render_alone(&self, index: usize) -> Result<Outcome, Error> {
        let _one_at_a_time = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        let run = self.run(&Arc::new(self.waiting.only(index)), MEMORY_ALONE)?;
        match done_in(run, self.renders)?.pop() {
            Some(done) => Ok(done.outcome),
            None => Err(Error::new("The Liquid engine took no work")),
        }
    }

    fn run(&self, waiting: &Arc<Waiting>, most_memory: usize) -> Result<Run, Error> {
        let Engine { ruby, library } = self.engine;
        ruby.run(library, &RUBY_FILES, &self.start, waiting, most_memory)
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

/// What became of each render that Ruby took from one start to its end.
fn done_in(run: Run, renders: &[Render]) -> Result<Vec<Done>, Error> {
    // Each line ends with a line break, so what follows the last one is unfinished.
    let mut lines: Vec<&str> = run.output.split('\n').collect();
    lines.pop();
    // The first line says that the engine is ready, and each other one is an answer.
    let Some((_ready, answers)) = lines.split_first() else {
        let message = format!("The Liquid engine couldn't start: {}", run.ending);
        return Err(Error::new(message));
    };
    let mut all = Vec::new();
    for (place, index) in run.taken.iter().enumerate() {
        let name = &renders[*index].name;
        let steps = run.steps.get(place).copied().unwrap_or(0);
        let (outcome, is_final) = match answers.get(place) {
            Some(line) => {
                let outcome = read_answer(line, name)?;
                // It can fail for lack of memory. And after others it takes fewer steps, because
                // they have parsed some of its files. Parsing a whole theme takes less than half
                // of the steps.
                let has_room = place == 0 || steps <= MOST_STEPS / 2;
                let is_final = outcome.is_ok() && has_room;
                (outcome, is_final)
            }
            // Ruby was stopped in this one. By itself it would take even more steps.
            None => (
                Err(cannot_render(name, &run.ending.to_string())),
                matches!(run.ending, Ending::TooManySteps),
            ),
        };
        all.push(Done {
            index: *index,
            outcome,
            is_final,
        });
    }
    Ok(all)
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

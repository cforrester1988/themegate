//! `gate definitions`: prints the query and imports its saved result.
//! Checks read the imported file through the core, not through this module.

mod convert;
mod import;
mod pages;
mod saved_result;

use std::path::PathBuf;

use clap::Subcommand;

use crate::core::error::Error;

const QUERY: &str = include_str!("query.graphql");

#[derive(Subcommand)]
pub enum Command {
    /// Print the query that Shopify's CLI runs to read a store's definitions
    Query,
    /// Turn saved results into the project's definitions file
    Import {
        /// Every saved page of the query's result, or Shopify's .shopify/metafields.json
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// The file to write
        #[arg(long, default_value = ".themegate-definitions.json")]
        output: PathBuf,
    },
}

/// Returns the text to print.
pub fn run(command: Command) -> Result<String, Error> {
    match command {
        Command::Query => Ok(QUERY.to_string()),
        Command::Import { files, output } => import::import(&files, &output),
    }
}

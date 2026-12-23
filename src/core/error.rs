//! The program's one error type: everything that stops a run, in words a user can act on.

use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Error {
    NoFolder(PathBuf),
    NotATheme(PathBuf),
    AppProject(PathBuf),
    /// The theme's `.theme-check.yml` can't be read or used.
    Config {
        file: PathBuf,
        reason: String,
    },
    /// Shopify's library refused to run, for a reason other than the config.
    Shopify(String),
    /// Shopify's library panicked, with this message.
    ShopifyCrash(String),
    /// The result couldn't be written to standard output.
    Output(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::NoFolder(path) => write!(f, "There's no folder at {}", path.display()),
            Error::NotATheme(folder) => write!(
                f,
                "{} isn't a theme: a theme has the folders config, layout and templates",
                folder.display()
            ),
            Error::AppProject(folder) => write!(
                f,
                "{} belongs to a Shopify app. gate checks themes; apps aren't supported yet",
                folder.display()
            ),
            Error::Config { file, reason } => {
                write!(f, "The config {} can't be used: {reason}", file.display())
            }
            Error::Shopify(reason) => write!(f, "Shopify's checks couldn't run: {reason}"),
            Error::ShopifyCrash(message) => write!(
                f,
                "Shopify's checks crashed, so the theme wasn't checked. Their message: {message}"
            ),
            Error::Output(reason) => write!(f, "The result couldn't be printed: {reason}"),
        }
    }
}

//! Gets what gate needs to work on a theme without running Shopify's rules: the theme's
//! config and Shopify's object list.

use std::path::Path;
use std::path::PathBuf;
use std::sync::mpsc;

use theme_check::context::Mode;
use theme_check::docs::ThemeLiquidDocsManager;
use theme_check::node::config::load_config;
use theme_check::path::fs_path;

use crate::core::report::problem::Problem;
use crate::core::report::problem::ProblemCode;
use crate::core::shopify::catch_library_crash;
use crate::core::shopify::config;
use crate::core::shopify::config::ThemeConfig;
use crate::core::shopify::object_list;

pub struct ThemeSetup {
    pub config: ThemeConfig,
    /// The folder with Shopify's object list.
    pub object_list: PathBuf,
}

/// `folder` has to be an absolute path. The library downloads the list when it's not on this
/// computer yet.
pub fn set_up(folder: &Path) -> Result<ThemeSetup, Problem> {
    let bad_config = |error| Problem::new(ProblemCode::BadConfig, error);
    let file = config::read_or_refuse(folder).map_err(bad_config)?;
    let root = folder.to_string_lossy();
    let loaded = catch_library_crash(|| load_config(None, &root))
        .map_err(|error| Problem::new(ProblemCode::Crashed, error))?
        .map_err(|error| bad_config(config::refusal(folder, &error.message)))?;

    let (log_sender, log) = mpsc::channel();
    let write_log = Box::new(move |line: &str| {
        // It fails only when nobody reads the log any more.
        let _ = log_sender.send(line.to_string());
    });
    catch_library_crash(|| {
        let list = ThemeLiquidDocsManager::new(write_log);
        // In the order of a run of the rules, which `find_list` knows.
        list.schemas(Mode::Theme);
        list.docset();
    })
    .map_err(|error| Problem::new(ProblemCode::Crashed, error))?;
    let log: Vec<String> = log.try_iter().collect();

    Ok(ThemeSetup {
        config: ThemeConfig {
            folder: folder.to_path_buf(),
            file,
            ignore: config::texts(&loaded.ignore),
            theme_root: PathBuf::from(fs_path(&loaded.root_uri)),
        },
        object_list: object_list::find_list(&log)?,
    })
}

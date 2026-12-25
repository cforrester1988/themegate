//! Where the files are that a run reads: the theme's own, and those that its config, its
//! baseline and an app's files lead to.

use std::collections::BTreeSet;
use std::fs;
use std::path;
use std::path::Path;
use std::path::PathBuf;

use crate::core::baseline::Baseline;
use crate::core::model::definitions::SHOPIFY_FILE;
use crate::core::project;
use crate::core::project::Project;
use crate::core::project::THEME_FOLDERS;
use crate::core::project::app_files::extension_directories;
use crate::core::project::app_files::is_app_file;
use crate::core::project::app_paths::full_path;
use crate::core::project::app_paths::path_from_app;
use crate::core::project::extension_folders::names_in;
use crate::core::project::find_extensions::USUAL_DIRECTORIES;
use crate::core::project::find_extensions::find_extensions;
use crate::core::shopify::config;
use crate::core::shopify::config_files::config_files;
use crate::core::shopify::config_files::definition_files;

#[derive(Default, PartialEq)]
pub struct Places {
    /// Where the paths in the findings start: the theme's root, or the app's folder.
    base: PathBuf,
    /// Files that are read, or would be if they were there. Also a few folders.
    pub paths: BTreeSet<PathBuf>,
    /// Folders in which any TOML file counts.
    pub toml_folders: Vec<PathBuf>,
    /// Folders in which every theme file counts.
    pub theme_roots: Vec<PathBuf>,
    /// The folder of an app, and a path or pattern for the folders with its extensions.
    pub searches: Vec<(PathBuf, String)>,
}

impl Places {
    /// `path` is what the user asked to check, which may not be there just now.
    pub fn of(path: &Path, uses_baseline: bool) -> Places {
        let given = path::absolute(path).unwrap_or(path.to_path_buf());
        let mut places = Places {
            base: given.clone(),
            paths: BTreeSet::from([given]),
            ..Places::default()
        };
        let Ok(folder) = fs::canonicalize(path) else {
            return places;
        };
        // They decide whether it's a theme, an app or an extension.
        places.toml_folders.push(folder.clone());
        let theme_folders = THEME_FOLDERS.iter().map(|name| folder.join(name));
        places.paths.extend(theme_folders);

        let project = project::find_project(path);
        if uses_baseline && !matches!(project, Ok(Project::Extension(_))) {
            places.paths.insert(Baseline::path_in(&folder));
        }
        if let Ok(Project::App(app)) = project {
            places.add_app(&app);
            places.base = app;
        } else {
            // What isn't a theme now can be one again after the next save.
            places.base = places.add_theme(&folder);
        }
        places
    }

    /// The path of a file as the findings have it.
    pub fn name_of(&self, file: &Path) -> String {
        path_from_app(&self.base, file)
    }

    /// `folder` is the one with the config. Gives the one with the theme's files.
    fn add_theme(&mut self, folder: &Path) -> PathBuf {
        self.paths.extend(config_files(folder));
        let mut definitions = definition_files(folder);
        if definitions.is_empty() {
            // It's read without a word about it in the config.
            definitions.push(folder.join(SHOPIFY_FILE));
        }
        self.paths.extend(definitions);
        let root = config::root_of(folder).unwrap_or(folder.to_path_buf());
        self.theme_roots.push(root.clone());
        root
    }

    fn add_app(&mut self, app: &Path) {
        // A `root` in it would make this something else than an app.
        self.paths.extend(config_files(app));
        for name in names_in(app).unwrap_or_default() {
            if is_app_file(&name) {
                self.add_searches(app, &name);
            }
        }
        let found = find_extensions(app).unwrap_or_default();
        for folder in found.folders {
            let folder = full_path(app, &folder);
            self.add_theme(&folder);
            self.toml_folders.push(folder);
        }
    }

    fn add_searches(&mut self, app: &Path, app_file: &str) {
        let mut directories = extension_directories(app, app_file).unwrap_or_default();
        if directories.is_empty() {
            directories.push(USUAL_DIRECTORIES[0].to_string());
        }
        for directory in directories {
            self.searches.push((app.to_path_buf(), directory));
        }
    }
}

use clap::ArgMatches;
use motexd_util_terminal::Shell;
use std::{path::PathBuf, sync::OnceLock};

use project::ProjectConfiguration;

pub mod project;

pub struct GlobalContext {
    pub project_config: OnceLock<ProjectConfiguration>,
    pub cmd: PathBuf,
    pub shell: Shell,
}

impl GlobalContext {
    pub fn new() -> Self {
        GlobalContext {
            project_config: OnceLock::new(),
            cmd: std::env::current_dir().unwrap(),
            shell: Shell::init(),
        }
    }

    pub fn global_vars_set(&mut self, arg_matches: &ArgMatches) {
        let quite: bool = arg_matches.get_one::<bool>("quiet").unwrap().to_owned();
        self.shell.set_quiet(quite);
    }
}

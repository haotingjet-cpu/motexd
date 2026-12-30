use clap::ArgMatches;
use motexd_util_terminal::Shell;
use std::{error::Error, path::PathBuf, sync::OnceLock};

use project::ProjectConfiguration;

pub mod project;

pub struct GlobalContext {
    pub project_config: OnceLock<ProjectConfiguration>,
    pub cwd: PathBuf,
    pub shell: Shell,
}

impl Default for GlobalContext {
    fn default() -> Self {
        Self::new()
    }
}

impl GlobalContext {
    pub fn new() -> Self {
        GlobalContext {
            project_config: OnceLock::new(),
            cwd: std::env::current_dir().unwrap(),
            shell: Shell::init(),
        }
    }

    pub fn global_vars_set(&mut self, arg_matches: &ArgMatches) {
        let quite: bool = arg_matches.get_one::<bool>("quiet").unwrap().to_owned();
        self.shell.set_quiet(quite);
    }

    pub fn init_project(&self) -> Result<&Self, Box<dyn Error>> {
        let project_config = ProjectConfiguration::init_from_path(self.cwd.join("Motexd.toml"))?;

        self.project_config
            .set(project_config)
            .expect("專案設定檔無法寫回 gctx");
        Ok(self)
    }
}

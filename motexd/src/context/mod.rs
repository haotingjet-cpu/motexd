use clap::ArgMatches;
use motexd_util_terminal::Shell;
use motexd_utils::{
    Pipe,
    path::{AbsPathBuf, RelPath},
};
use std::{error::Error, sync::OnceLock};

use project::ProjectConfiguration;

pub mod project;

pub struct GlobalContext {
    pub project_config: OnceLock<ProjectConfiguration>,
    pub cwd: AbsPathBuf,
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
            #[allow(clippy::unwrap_used, reason = "無法取得工作目錄則必須 panic")]
            cwd: std::env::current_dir()
                .unwrap()
                .pipe(|p| AbsPathBuf::new(p).unwrap()),
            shell: Shell::init(),
        }
    }

    pub fn global_vars_set(mut self, arg_matches: &ArgMatches) -> Result<Self, Box<dyn Error>> {
        let quite: bool = arg_matches
            .get_one::<bool>("quiet")
            .ok_or("無法取得靜默執行參數")?
            .to_owned();
        self.shell.set_quiet(quite);
        Ok(self)
    }

    pub fn init_project(&self) -> Result<&Self, Box<dyn Error>> {
        let abs_path = self.cwd.join(RelPath::from_static("Motexd.toml"));
        let project_config = ProjectConfiguration::init_from_path(abs_path)?;

        self.project_config
            .set(project_config)
            .map_err(|_| "專案設定檔無法寫回 gctx")?;
        Ok(self)
    }
}

use std::{path::PathBuf, sync::OnceLock};

use crate::project::ProjectConfiguration;

pub struct GlobalContext {
    pub project_config: OnceLock<ProjectConfiguration>,
    pub cmd: PathBuf,
}
impl GlobalContext {
    pub fn new() -> Self {
        GlobalContext {
            project_config: OnceLock::new(),
            cmd: std::env::current_dir().unwrap(),
        }
    }
}

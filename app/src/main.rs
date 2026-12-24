use std::{
    error::Error,
    path::{Path, PathBuf},
};

use clap::Command;

use crate::project::ProjectConfiguration;

mod cli;
mod commands;
mod ops;
mod project;

fn main() -> Result<(), Box<dyn Error>> {
    let arg_match = cli::cli().get_matches();
    let parent_dir: PathBuf = std::env::current_dir()?;
    let name = "latex";
    let project_config = ProjectConfiguration::new(name, parent_dir);

    if let Some((s, a)) = arg_match.subcommand() {
        let f = commands::builtin_exec(s).unwrap();
        f(&project_config, a)?;
    }

    Ok(())
}

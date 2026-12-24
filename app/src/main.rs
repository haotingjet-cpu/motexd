use std::{
    error::Error,
    path::{Path, PathBuf},
};

use clap::Command;

use crate::project::ProjectConfiguration;

mod commands;
mod ops;
mod project;

fn cli() -> Command {
    Command::new("motexd")
        .about("latex 專案管理器")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(commands::builtin())
}

fn main() -> Result<(), Box<dyn Error>> {
    let arg_match = cli().get_matches();
    let parent_dir: PathBuf = Path::new("C:/rust/motexd/test/").to_path_buf();
    let name = "latex";
    let project_config = ProjectConfiguration::new(name, parent_dir);

    if let Some((s, a)) = arg_match.subcommand() {
        let f = commands::builtin_exec(s).unwrap();
        f(&project_config, a)?;
    }

    Ok(())
}

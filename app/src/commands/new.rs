use std::path::PathBuf;

use super::command_prelude::*;

use crate::ops;

pub fn cli() -> Command {
    Command::new("new").about("建立新 latex 專案").arg(
        Arg::new("path")
            .long("path")
            .short('p')
            .value_parser(value_parser!(PathBuf))
            .help("專案路徑"),
    )
}

pub fn exec(ops: &ProjectConfiguration, arg_matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let path = arg_matches.get_one::<PathBuf>("path");

    let new_options = {
        if let Some(p) = path {
            let parent = p.parent().unwrap().to_owned();
            let parent = if parent.is_absolute() {
                parent
            } else {
                std::env::current_dir()?.join(parent)
            };
            let name = p.file_name().and_then(|n| n.to_str()).unwrap().to_owned();
            ops::NewOptions {
                parent_folder: parent,
                name,
            }
        } else {
            ops::NewOptions {
                parent_folder: ops.path.clone(),
                name: ops.name.clone(),
            }
        }
    };
    ops::new(&new_options)
}

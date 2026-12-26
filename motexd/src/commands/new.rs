use std::path::PathBuf;

use super::command_prelude::*;

use crate::ops;

pub fn cli() -> Command {
    Command::new("new")
        .about("建立新 latex 專案")
        .arg(
            Arg::new("path")
                .required(true)
                .value_parser(value_parser!(PathBuf))
                .help("專案路徑"),
        )
        .arg(
            Arg::new("no_git")
                .long("no-git")
                .action(ArgAction::SetTrue)
                .help("不初始化 git 在專案中"),
        )
}

pub fn exec(gctx: &GlobalContext, arg_matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let path = arg_matches.get_one::<PathBuf>("path").unwrap().to_owned();

    let with_git = !(arg_matches.get_one::<bool>("no_git").unwrap().to_owned());

    let new_options = {
        let parent = if path.is_absolute() {
            path.parent().unwrap().to_owned()
        } else {
            gctx.cmd.join(&path).parent().unwrap().to_owned()
        };
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap()
            .to_owned();
        ops::NewOptions {
            parent_folder: parent,
            name,
            with_git,
        }
    };
    ops::new(gctx, &new_options)
}

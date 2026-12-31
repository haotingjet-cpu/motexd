use std::path::PathBuf;

use super::command_prelude::*;
use crate::ops;
use std::borrow::Cow;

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
    let path = arg_matches
        .get_one::<PathBuf>("path")
        .ok_or("須包含路徑資訊")?
        .to_owned();

    let with_git = !(arg_matches
        .get_one::<bool>("no_git")
        .ok_or("no_git 參數取得失敗")?
        .to_owned());

    let new_options = {
        let parent = (if path.is_absolute() {
            Cow::Borrowed(path.as_path())
        } else {
            Cow::Owned(gctx.cwd.join(&path))
        })
        .parent()
        .ok_or("無法取得檔案路徑的母資料夾路徑")?
        .to_owned();

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("無法取得檔案名稱")?
            .to_owned();
        ops::NewOptions {
            parent_folder: parent,
            name,
            with_git,
        }
    };
    ops::new(gctx, &new_options)
}

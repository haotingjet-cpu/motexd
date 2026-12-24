use super::command_prelude::*;

use crate::ops;

pub fn cli() -> Command {
    Command::new("new").about("建立新 latex 專案")
}

pub fn exec(ops: &ProjectConfiguration, arg_matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let new_options = ops::NewOptions {
        parent_folder: ops.path.clone(),
        name: ops.name.to_owned(),
    };
    ops::new(&new_options)
}

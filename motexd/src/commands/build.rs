use super::command_prelude::*;
use crate::ops;

pub fn cli() -> Command {
    Command::new("build").about("編譯此 latex 專案")
}

pub fn exec(gcts: &GlobalContext, _: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let build_opts = ops::BuildOptions {};
    ops::build(gcts, &build_opts)?;
    Ok(())
}

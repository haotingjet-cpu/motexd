use super::command_prelude::*;
use crate::ops;

pub fn cli() -> Command {
    Command::new("clean").about("清理編譯暫存檔")
}

pub fn exec(gctx: &GlobalContext, _: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let clean_opt = ops::CleanOptions {};

    ops::clean(gctx, clean_opt)?;
    Ok(())
}

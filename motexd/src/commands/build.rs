use super::command_prelude::*;
use crate::ops;

pub fn cli() -> Command {
    Command::new("build")
        .arg(
            Arg::new("watch")
                .long("watch")
                .action(ArgAction::SetTrue)
                .visible_alias("pvc")
                .help("是否持續監測"),
        )
        .arg(
            Arg::new("view")
                .long("view")
                .short('v')
                .action(ArgAction::SetTrue)
                .help("是否編譯完自動開啟預設 pdf 瀏覽器"),
        )
        .about("編譯此 latex 專案")
}

pub fn exec(gcts: &GlobalContext, arg_matches: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let watch = arg_matches
        .get_one::<bool>("watch")
        .ok_or("無法取得 watch 參數")?
        .to_owned();
    let view = arg_matches
        .get_one::<bool>("view")
        .ok_or("無法取得是否開啟預設 pdf 瀏覽器參數")?
        .to_owned();

    let build_opts = ops::BuildOptions { watch, view };
    ops::build(gcts, &build_opts)?;
    Ok(())
}

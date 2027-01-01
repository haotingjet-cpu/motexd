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
        .arg(
            Arg::new("use_latexmk")
                .long("use-latexmk")
                .action(ArgAction::SetTrue)
                .help("是否使用 latexmk 自動編譯"),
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

    let use_latexmk = arg_matches
        .get_one::<bool>("use_latexmk")
        .ok_or("無法取得是否使用 latexmk 編譯參數")?
        .to_owned();

    let build_opts = ops::BuildOptions {
        watch,
        view,
        use_latexmk,
    };

    ops::build(gcts, &build_opts)?;
    Ok(())
}

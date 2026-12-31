pub use context::GlobalContext;

use std::error::Error;

mod cli;
mod commands;
mod context;
mod ops;

fn main() -> Result<(), Box<dyn Error>> {
    let arg_match = cli::cli().get_matches();
    let gctx = GlobalContext::new().global_vars_set(&arg_match)?;

    arg_match
        .subcommand()
        .and_then(|(s, a)| commands::builtin_exec(s).map(|cmd| (cmd, a)))
        .ok_or_else(|| Box::<dyn std::error::Error>::from("不存在此 subcommand"))
        .and_then(|(cmd, a)| cmd(&gctx, a))?;

    Ok(())
}

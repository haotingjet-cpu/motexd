pub use context::GlobalContext;

use std::error::Error;

mod cli;
mod commands;
mod context;
mod ops;

fn main() -> Result<(), Box<dyn Error>> {
    let arg_match = cli::cli().get_matches();
    let mut gctx = GlobalContext::new();

    arg_match
        .subcommand()
        .map(|(s, a)| commands::builtin_exec(s).unwrap()(&mut gctx, a))
        .transpose()?;

    Ok(())
}

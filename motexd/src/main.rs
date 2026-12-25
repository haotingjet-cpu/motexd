pub use context::GlobalContext;

use std::error::Error;

mod cli;
mod commands;
mod context;
mod ops;
mod project;

fn main() -> Result<(), Box<dyn Error>> {
    let arg_match = cli::cli().get_matches();
    let mut gctx = GlobalContext::new();

    if let Some((s, a)) = arg_match.subcommand() {
        let f = commands::builtin_exec(s).unwrap();
        f(&mut gctx, a)?;
    }

    Ok(())
}

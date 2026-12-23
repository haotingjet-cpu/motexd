pub use clap::Command;

pub fn subcommand(name: &'static str) -> Command {
    Command::new(name)
}

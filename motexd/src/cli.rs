use crate::commands::{self, command_prelude::*};
use clap::builder::styling::{AnsiColor, Effects, Styles};

pub fn cli() -> Command {
    Command::new("motexd")
        .about("latex 專案管理器")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .styles(get_styles())
        .subcommands(commands::builtin())
        .arg(
            Arg::new("quiet")
                .short('q')
                .long("quiet")
                .global(true)
                .action(ArgAction::SetTrue),
        )
}

fn get_styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Green.on_default() | Effects::BOLD)
        .usage(AnsiColor::Green.on_default() | Effects::BOLD)
        .literal(AnsiColor::Cyan.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Cyan.on_default())
        .error(AnsiColor::Red.on_default() | Effects::BOLD)
        .valid(AnsiColor::Green.on_default() | Effects::BOLD)
        .invalid(AnsiColor::Yellow.on_default() | Effects::BOLD)
}

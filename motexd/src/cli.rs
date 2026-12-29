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
        .header(AnsiColor::Green.on_default() | Effects::BOLD) // 區塊標題 (如 Options:, Usage:)
        .usage(AnsiColor::Green.on_default() | Effects::BOLD) // Usage 行
        .literal(AnsiColor::Cyan.on_default() | Effects::BOLD) // 參數與子命令名稱 (如 -c, --config)
        .placeholder(AnsiColor::Cyan.on_default()) // 佔位符 (如 <FILE>)
        .error(AnsiColor::Red.on_default() | Effects::BOLD) // 錯誤訊息
        .valid(AnsiColor::Green.on_default() | Effects::BOLD) // 合法值提示
        .invalid(AnsiColor::Yellow.on_default() | Effects::BOLD) // 非法值警告
}

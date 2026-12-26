use command_prelude::*;

pub mod build;
pub mod command_prelude;
pub mod new;

pub type Exec = fn(&GlobalContext, &ArgMatches) -> Result<(), Box<dyn Error>>;

pub fn builtin() -> Vec<Command> {
    vec![self::new::cli(), self::build::cli()]
}

pub fn builtin_exec(cmd: &str) -> Option<Exec> {
    let f = match cmd {
        "new" => new::exec,
        "build" => build::exec,
        _ => return None,
    };
    Some(f)
}

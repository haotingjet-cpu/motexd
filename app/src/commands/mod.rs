use command_prelude::*;

pub mod command_prelude;
pub mod new;

pub type Exec = fn(&ProjectConfiguration, &ArgMatches) -> Result<(), Box<dyn Error>>;

pub fn builtin() -> Vec<Command> {
    vec![self::new::cli()]
}

pub fn builtin_exec(cmd: &str) -> Option<Exec> {
    let f = match cmd {
        "new" => new::exec,
        _ => return None,
    };
    Some(f)
}

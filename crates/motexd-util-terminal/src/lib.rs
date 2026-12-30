use std::fmt::Display;

pub struct Shell {
    pub quiet: bool,
}

impl Shell {
    pub fn init() -> Self {
        Self { quiet: false }
    }

    pub fn set_quiet(&mut self, quiet: bool) -> &mut Self {
        self.quiet = quiet;
        self
    }

    pub fn println<T: Display>(&self, message: T) {
        self.print_inner(&message, true, false);
    }

    pub fn print<T: Display>(&self, message: T) {
        self.print_inner(&message, false, false);
    }

    pub fn eprintln<T: Display>(&self, message: T) {
        self.print_inner(&message, true, true);
    }

    fn print_inner(&self, message: &dyn Display, newline: bool, is_err: bool) {
        if self.quiet {
            return;
        }

        match (newline, is_err) {
            (true, false) => println!("{}", message),
            (false, false) => print!("{}", message),
            (true, true) => eprintln!("{}", message),
            (false, true) => eprint!("{}", message),
        }
    }
}

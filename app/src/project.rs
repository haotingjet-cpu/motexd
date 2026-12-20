use std::{error::Error, path::Path};

#[derive(Debug)]
pub struct ProjectMeta {
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub doi: String,
    pub compiler: SupportedCompiler,
    pub shell_escape: bool,
    pub cache_dir_path: String,
    pub bib_path: Option<Vec<String>>,
    pub dependences: Vec<utils::DependencesVec>,
}

impl ProjectMeta {
    pub fn init_from_path<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        use read_toml::read_toml;
        let config = read_toml(path).unwrap();

        let compiler = SupportedCompiler::from_string(config.compiler())?;

        let project = ProjectMeta {
            name: config.name(),
            version: config.version(),
            authors: config.authors(),
            doi: config.doi().unwrap_or("".to_owned()),
            compiler,
            shell_escape: config.shell_escape(),
            cache_dir_path: config.cache_dir_path(),
            bib_path: config.bib_path(),
            dependences: config.get_dependences(),
        };

        Ok(project)
    }

    pub fn display(&self) -> &Self {
        use owo_colors::OwoColorize;
        let colerize = |val_name: &str, val: &str| {
            format!(
                "{} {} {} {}",
                "│".bright_cyan(),
                val_name.bold(),
                ":".dimmed(),
                val.yellow()
            )
        };
        #[rustfmt::skip]
        {
            println!("{}","╭─ Project Configuration ─────────────────╮".bright_cyan());
            println!("{}", colerize("project name", &self.name));
            println!("{}", colerize("version     ", &self.version));
            println!("{}", colerize("authors     ", &("[".to_owned() + &self.authors.join(", ") + "]")));

            if self.doi.as_str() != "" {
            println!("{}", colerize("doi         ", &self.doi))
            }

            println!("{}", colerize("compiler    ", self.compiler.to_string()));
            println!("{}", colerize("shell_escape", if self.shell_escape { "true" } else { "false" }));
            println!("{}","╰─────────────────────────────────────────╯".bright_cyan());
        };
        self
    }
}

#[derive(Debug)]
pub enum SupportedCompiler {
    Lualatex,
    Xelatex,
}

impl SupportedCompiler {
    pub fn from_string(engine: String) -> Result<Self, Box<dyn Error>> {
        match engine.as_str().trim() {
            "lualatex" => Ok(Self::Lualatex),
            "xelatex" => Ok(Self::Xelatex),
            _ => {
                let s = format!("{} is not supported", engine);
                Err(s.into())
            }
        }
    }

    pub fn to_string(&self) -> &str {
        match self {
            Self::Lualatex => "lualatex",
            Self::Xelatex => "xelatex",
        }
    }
}

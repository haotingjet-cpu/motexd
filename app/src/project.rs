use std::{error::Error, path::Path};

#[derive(Debug)]
pub struct ProjectConfiguration {
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub doi: String,
    pub compiler: SupportedCompiler,
    pub shell_escape: bool,
    pub cache_dir_path: String,
    pub entry: String,
    pub dist: String,
    pub bib_path: Vec<String>,
    pub bib_backend: Option<String>,
    pub dependences: Vec<utils::DependencesVec>,
}

impl ProjectConfiguration {
    pub fn init_from_path<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        use read_toml::read_toml;
        let config = read_toml(path).unwrap();

        let compiler = SupportedCompiler::from_string(config.compiler())?;

        let project = ProjectConfiguration {
            name: config.name(),
            version: config.version(),
            authors: config.authors(),
            doi: config.doi().unwrap_or_default(),
            compiler,
            shell_escape: config.shell_escape(),
            cache_dir_path: config
                .cache_dir_path()
                .unwrap_or_else(|| "./motexd".to_owned()),
            bib_path: config.bib_path(),
            bib_backend: config.bib_baackend(),
            dependences: config.get_dependences(),
            entry: config
                .entry()
                .unwrap_or_else(|| "./src/main.tex".to_owned()),
            dist: config.dist().unwrap_or_else(|| "./dist".to_owned()),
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
            println!("{}", colerize("temp dir    ", &self.cache_dir_path));
            println!("{}", colerize("dist        ", &self.dist));
            println!("{}", colerize("entry       ", &self.entry));
            println!("{}", colerize("shell_escape", if self.shell_escape { "true" } else { "false" }));
        if let Some(backend) = &self.bib_backend {
            println!("{}", colerize("bib backend ", backend));
            println!("{}", colerize("bib path    ", &("[".to_owned() + &self.bib_path.join(", ") + "]")));
        };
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

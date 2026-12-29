use motexd_util_depency::DependentPackage;
use std::{error::Error, path::PathBuf};
use utils::Istr;

use crate::GlobalContext;

#[derive(Debug)]
pub struct ProjectConfiguration {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub doi: String,
    pub compiler: SupportedCompiler,
    pub shell_escape: bool,
    pub temp_dir_path: PathBuf,
    pub entry: PathBuf,
    pub dist: PathBuf,
    pub bib_path: Vec<String>,
    pub bib_backend: Option<String>,
    pub dependences: Vec<DependentPackage>,
}

impl ProjectConfiguration {
    pub fn new(name: &str, parent: PathBuf) -> Self {
        Self {
            path: parent,
            name: name.to_owned(),
            version: "0.0.1".to_owned(),
            authors: vec![],
            doi: "".to_owned(),
            compiler: SupportedCompiler::Lualatex,
            shell_escape: false,
            temp_dir_path: ".motexd".into(),
            entry: "src/main.tex".into(),
            dist: "dist".into(),
            bib_path: vec![],
            bib_backend: None,
            dependences: vec![],
        }
    }
}

impl ProjectConfiguration {
    #[allow(dead_code)]
    pub fn init_from_path(path: PathBuf) -> Result<Self, Box<dyn Error>> {
        use docs::read_toml;
        let config = read_toml(&path).unwrap();

        let compiler = SupportedCompiler::from_string(config.compiler())?;

        let project = ProjectConfiguration {
            path: path.parent().ok_or("what?")?.to_path_buf(),
            name: config.name(),
            version: config.version(),
            authors: config.authors(),
            doi: config.doi().unwrap_or_default(),
            compiler,
            shell_escape: config.shell_escape(),
            temp_dir_path: config
                .cache_dir_path()
                .unwrap_or_else(|| "./motexd".to_owned())
                .into(),
            bib_path: config.bib_path(),
            bib_backend: config.bib_baackend(),
            dependences: config.get_dependences(),
            entry: config
                .entry()
                .unwrap_or_else(|| "./src/main.tex".to_owned())
                .into(),
            dist: config.dist().unwrap_or_else(|| "./dist".to_owned()).into(),
        };

        Ok(project)
    }

    pub fn display(&self, gctx: &GlobalContext) -> &Self {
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

        let f_print = |w| {
            gctx.shell.println(w);
        };

        #[rustfmt::skip]
        {
            f_print(format!("{}","╭─ Project Configuration ─────────────────╮".bright_cyan()));
            f_print(format!("{}", colerize("project name", &self.name)));
            f_print(format!("{}", colerize("version     ", &self.version)));
            f_print(format!("{}", colerize("authors     ", &("[".to_owned() + &self.authors.join(", ") + "]"))));

            if self.doi.as_str() != "" {
            f_print(format!("{}", colerize("doi         ", &self.doi)))
            }

            f_print(format!("{}", colerize("compiler    ", self.compiler.to_string())));
            f_print(format!("{}", colerize("temp dir    ", &self.temp_dir_path.to_str().unwrap())));
            f_print(format!("{}", colerize("dist        ", &self.dist.to_str().unwrap())));
            f_print(format!("{}", colerize("entry       ", &self.entry.to_str().unwrap())));
            f_print(format!("{}", colerize("shell_escape", if self.shell_escape { "true" } else { "false" })));
        if let Some(backend) = &self.bib_backend {
            f_print(format!("{}", colerize("bib backend ", backend)));
            f_print(format!("{}", colerize("bib path    ", &("[".to_owned() + &self.bib_path.join(", ") + "]"))));
        };
            f_print(format!("{}","╰─────────────────────────────────────────╯".bright_cyan()));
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
    pub fn pdf_mode_num(&self) -> i8 {
        match self {
            Self::Lualatex => 4,
            Self::Xelatex => 5,
        }
    }

    pub fn compile_val(&self, args: Vec<&str>) -> Istr {
        let args_line = args.join(" ");

        let w = match self {
            Self::Lualatex => {
                format!("$lualatex = 'lualatex {} %O %S';", args_line)
            }
            Self::Xelatex => {
                format!("$xelatex = 'xelatex {} %O %S';", args_line)
            }
        };
        w.into()
    }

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

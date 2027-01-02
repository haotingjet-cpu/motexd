use motexd_util_support::{BibBackend, DependentPackage, SupportedCompiler};
use std::error::Error;
use std::fmt::Display;
use utils::Pipe;
use utils::path::{AbsPathBuf, RelPathBuf};

use crate::GlobalContext;

#[derive(Debug)]
pub struct ProjectConfiguration {
    pub path: AbsPathBuf,
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub doi: String,
    pub compiler: SupportedCompiler,
    pub shell_escape: bool,
    pub temp_dir_path: RelPathBuf,
    pub entry: RelPathBuf,
    pub dist: RelPathBuf,
    pub bib_path: Vec<String>,
    pub bib_backend: Option<BibBackend>,
    pub dependences: Vec<DependentPackage>,
}

impl ProjectConfiguration {
    pub fn new(name: &str, parent: AbsPathBuf) -> Option<Self> {
        Some(Self {
            path: parent,
            name: name.to_owned(),
            version: "0.0.1".to_owned(),
            authors: vec![],
            doi: "".to_owned(),
            compiler: SupportedCompiler::Lualatex,
            shell_escape: false,
            temp_dir_path: RelPathBuf::new(".motexd")?,
            entry: RelPathBuf::new("src/main.tex")?,
            dist: RelPathBuf::new("dist")?,
            bib_path: vec![],
            bib_backend: None,
            dependences: vec![],
        })
    }
}

impl ProjectConfiguration {
    #[allow(dead_code)]
    pub fn init_from_path(path: AbsPathBuf) -> Result<Self, Box<dyn Error>> {
        use docs::read_toml;
        let config = read_toml(&path)?;

        let compiler = SupportedCompiler::from_string(&*config.compiler())?;

        let project = ProjectConfiguration {
            path: path
                .parent()
                .and_then(|p| Some(p.to_abs_path_buf()))
                .ok_or("what?")?,
            name: config.name(),
            version: config.version(),
            authors: config.authors(),
            doi: config.doi().unwrap_or_default(),
            compiler,
            shell_escape: config.shell_escape(),
            temp_dir_path: config
                .cache_dir_path()
                .unwrap_or_else(|| "./motexd".to_owned())
                .pipe(|s| RelPathBuf::new(s))
                .ok_or("what?")?,
            bib_path: config.bib_path(),
            bib_backend: config
                .bib_baackend()
                .and_then(|a| BibBackend::from_string(a.as_str()).ok()),
            dependences: config.get_dependences(),
            entry: config
                .entry()
                .unwrap_or_else(|| "./src/main.tex".to_owned())
                .pipe(|s| RelPathBuf::new(s))
                .ok_or("what?")?,
            dist: config
                .dist()
                .unwrap_or_else(|| "./dist".to_owned())
                .pipe(|s| RelPathBuf::new(s))
                .ok_or("what?")?,
        };

        Ok(project)
    }

    pub fn display(&self, gctx: &GlobalContext) -> &Self {
        use owo_colors::OwoColorize;

        fn colerize(val_name: &str, val: impl Display) -> String {
            format!(
                "{} {} {} {}",
                "│".bright_cyan(),
                val_name.bold(),
                ":".dimmed(),
                val.yellow()
            )
        }

        let f_print = |w| {
            gctx.shell.println(w);
        };

        #[rustfmt::skip]
        {
            f_print(format!("{}","╭─ Project Configuration ─────────────────╮".bright_cyan()));
            f_print(colerize("project name", &self.name).to_string());
            f_print(colerize("version     ", &self.version).to_string());
            f_print(colerize("authors     ", &("[".to_owned() + &self.authors.join(", ") + "]")).to_string());

            if !self.doi.is_empty() {
            f_print(colerize("doi         ", &self.doi).to_string())
            }

            f_print(colerize("compiler    ", self.compiler.to_string()).to_string());
            f_print(colerize("temp dir    ", self.temp_dir_path.display()));
            f_print(colerize("dist        ", self.dist.display()));
            f_print(colerize("entry       ", self.entry.display()));
            f_print(colerize("shell_escape", if self.shell_escape { "true" } else { "false" }).to_string());
        if let Some(backend) = &self.bib_backend {
            f_print(colerize("bib backend ", &backend.to_string()).to_string());
            f_print(colerize("bib path    ", &("[".to_owned() + &self.bib_path.join(", ") + "]")).to_string());
        };
            f_print(format!("{}","╰─────────────────────────────────────────╯".bright_cyan()));
        };
        self
    }
}

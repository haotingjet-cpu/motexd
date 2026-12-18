use std::{error::Error, path::Path};

#[derive(Debug)]
pub struct ProjectMeta {
    pub neme: String,
    pub version: String,
    pub main_tex_file_path: String,
    pub authors: Vec<String>,
    pub doi: String,
    pub compiler: SupportedCompiler,
    pub cache_dir_path: String,
    pub bib_path: Option<Vec<String>>,
    pub dependences: Vec<utils::DependencesVec>,
}

impl ProjectMeta {
    pub fn init_from_path<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        use read_toml::read_toml;
        let toml_path = "C:\\rust\\motexd\\example\\standard_project_structure\\Motexd.toml";
        let config = read_toml(toml_path).unwrap();

        let compiler = SupportedCompiler::from_string(config.compiler())?;

        let project = ProjectMeta {
            neme: config.name(),
            version: config.version(),
            main_tex_file_path: config.tex_path(),
            authors: config.authors(),
            doi: config.doi().unwrap_or("".to_owned()),
            compiler,
            cache_dir_path: config.cache_dir_path(),
            bib_path: config.bib_path(),
            dependences: config.get_dependences(),
        };

        Ok(project)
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
}

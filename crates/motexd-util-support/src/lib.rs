use motexd_utils::Istr;
use std::{
    error::Error,
    fmt::{self, Display, Write},
};

#[derive(Debug)]
pub struct DependentPackage {
    pub name: String,
    pub version: String,
    pub options: Vec<DepOption>,
}

#[derive(Debug)]
pub enum DepOption {
    Simple(String),
    Detail { name: String, info: String },
}

#[derive(Debug, Clone)]
pub enum SupportedCompiler {
    Lualatex,
    Xelatex,
    Biber,
    Bibtex,
}

#[derive(Debug)]
pub enum BibBackend {
    Bibtex,
    Biber,
}

impl fmt::Display for DepOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DepOption::Simple(s) => f.write_str(s),
            DepOption::Detail { name, info } => write!(f, "{}={}", name, info),
        }
    }
}

impl DependentPackage {
    pub fn to_word(&self) -> Istr {
        if self.options.is_empty() {
            format!("\\usepackage{{{}}}", self.name).into()
        } else {
            let mut out = String::from("\\usepackage[");
            for (i, opt) in self.options.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let _ = write!(out, "{}", opt);
            }
            let _ = write!(out, "]{{{}}}", self.name);

            out.into()
        }
    }
}

impl SupportedCompiler {
    pub fn pdf_mode_num(&self) -> i8 {
        match self {
            Self::Lualatex => 4,
            Self::Xelatex => 5,
            Self::Biber => 2,
            Self::Bibtex => -1,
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
            Self::Biber => "$bibtex_use = 2;".to_owned(),
            Self::Bibtex => "".to_owned(),
        };
        w.into()
    }

    pub fn from_string<'a>(engine: impl Into<&'a str> + Display) -> Result<Self, Box<dyn Error>> {
        let engine = engine.into();
        match engine.trim() {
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
            Self::Biber => "biber",
            Self::Bibtex => "bibtex",
        }
    }
}

impl BibBackend {
    pub fn from_string(w: &str) -> Result<Self, Box<dyn Error>> {
        match w {
            "biber" => Ok(Self::Biber),
            "bibtex" => Ok(Self::Bibtex),
            _ => Err("bib backend not support".into()),
        }
    }
}

impl fmt::Display for BibBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Biber => "biber",
            Self::Bibtex => "bibtex",
        };

        write!(f, "{}", s)
    }
}

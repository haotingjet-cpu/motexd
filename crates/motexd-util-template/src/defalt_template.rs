use std::error::Error;

use toml_edit::{DocumentMut, value};

pub const TOML_TEMPLATE: &str = r#"[project]
name = "project_name"
version = "0.0.1"

[project.metadata]
author = []

[build]
engine = "lualatex"
entry = "src/main.tex"
temp_dir = "motexd"
dist = "dist/"
shell_escape = false

[dependencies]
"#;

pub fn create_defalt_template(name: &str) -> Result<String, Box<dyn Error>> {
    let mut document = TOML_TEMPLATE.parse::<DocumentMut>()?;

    document["project"]["name"] = value(name);

    Ok(document.to_string())
}

pub const GITIGNORE_TEMPLATE: &str = r#"motexd/*
!motexd/package_use.tex"#;

pub const MAIN_TEX_TEMPLATE: &str = r#"\documentclass[12pt]{article}
\begin{document}

\end{document}"#;

use toml_edit::{DocumentMut, value};

pub const TEMPLATE: &str = r#"[project]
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

pub fn create_defalt_template(name: &str) -> String {
    let mut document = TEMPLATE.parse::<DocumentMut>().unwrap();

    document["project"]["name"] = value(name);

    document.to_string()
}

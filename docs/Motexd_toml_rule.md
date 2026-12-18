```toml
[project]
name = "project_name"
version = "0.0.1"
main = "src/main.tex"

[project.metadata]
author = ["your_name"]
doi = ""

[build]
engine = "lualatex"
path = "./build"
shell_escape = false

[bib]
path = ["references.bib"]

[dependencies]
tikz = "3.1.10"
biblatex = {version = "3.23", options = {backend="biber", style = "apa"}}
```

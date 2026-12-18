mod project;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let toml_path = ".\\example\\standard_project_structure\\Motexd.toml";

    let project_meta = project::ProjectMeta::init_from_path(toml_path)?;
    println!("{project_meta:?}");
    Ok(())
}

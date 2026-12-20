use std::{error::Error, path::Path};

mod construct;
mod project;

fn main() -> Result<(), Box<dyn Error>> {
    let toml_path = Path::new("C:/rust/motexd/test/latex/Motexd.toml");

    let project_meta = project::ProjectMeta::init_from_path(toml_path)?;
    project_meta.display();
    construct::construct(toml_path.parent().unwrap())?;
    // let _file = construct::create_file_with_dirs(tex_path)?;
    Ok(())
}

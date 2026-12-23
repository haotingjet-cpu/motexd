use std::{error::Error, path::Path};

mod commands;
mod ops;
mod project;

fn main() -> Result<(), Box<dyn Error>> {
    let parent_dir = Path::new("C:/rust/motexd/test/");
    let name = "latex".to_owned();
    let opts = ops::NewOptions {
        parent_folder: parent_dir.to_path_buf(),
        name,
    };

    commands::new::exec(&opts)?;

    Ok(())
}

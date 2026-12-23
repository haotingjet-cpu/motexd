use std::path::Path;
use std::{error::Error, path::PathBuf};
use utils::construct::construct;

pub struct NewOptions {
    pub parent_folder: PathBuf,
    pub name: String,
}

pub fn new(opts: &NewOptions) -> Result<(), Box<dyn Error>> {
    if !opts.parent_folder.exists() {
        return Err("{opts.parent_folder} is not exist".into());
    }

    let project_path = opts.parent_folder.join(&opts.name);

    if project_path.exists() {
        return Err("專案 已存在".into());
    }
    construct(&opts.parent_folder, vec![], vec![])?;

    construct(
        &project_path,
        vec![Path::new("dist"), Path::new("motexd"), Path::new("src")],
        vec![
            Path::new(".gitignore"),
            Path::new("Motexd.toml"),
            Path::new("motexd.lock"),
            Path::new("src/main.tex"),
            Path::new("motexd/package_use.tex"),
        ],
    )?;

    // 建立
    Ok(())
}

use std::{error::Error, fs::OpenOptions, io::Write};
use utils::construct::construct;

use super::GlobalContext;

pub fn pre_build(gctx: &GlobalContext) -> Result<(), Box<dyn Error>> {
    create_all_dir(gctx)?;
    create_use_package_from_depency(gctx)?;
    Ok(())
}

pub fn create_all_dir(gctx: &GlobalContext) -> Result<(), Box<dyn Error>> {
    if let Some(p) = gctx.project_config.get() {
        construct(&gctx.cwd, vec![&p.temp_dir_path, &p.dist], vec![])?;
    }
    Ok(())
}

pub fn create_use_package_from_depency(gctx: &GlobalContext) -> Result<(), Box<dyn Error>> {
    if let Some(p) = gctx.project_config.get() {
        let temp_dir = gctx.cwd.join(&p.temp_dir_path);

        let use_package_file_path = temp_dir.join("use_package.tex");

        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(use_package_file_path)?;

        for d in &p.dependences {
            let s = d.to_word();
            let _ = file.write_all(s.as_str().as_bytes());
            let _ = file.write_all("\n".as_bytes());
        }
    }
    Ok(())
}

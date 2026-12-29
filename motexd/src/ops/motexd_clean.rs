use std::error::Error;

use crate::GlobalContext;

pub struct CleanOptions {}

pub fn clean(gctx: &GlobalContext, _: CleanOptions) -> Result<(), Box<dyn Error>> {
    gctx.init_project()?;

    let project = gctx.project_config.get().expect("無法開啟專案設定資料夾");

    let temp_dir = gctx.cmd.join(&project.temp_dir_path);

    delete_files_only_in_folder(temp_dir)?;

    Ok(())
}

use std::fs;
use std::io;
use std::path::Path;

fn delete_files_only_in_folder<P: AsRef<Path>>(dir_path: P) -> io::Result<()> {
    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

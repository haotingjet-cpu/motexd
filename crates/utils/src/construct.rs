use std::error::Error;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub fn construct(
    parent: &PathBuf,
    dirs: Vec<&PathBuf>,
    files: Vec<&PathBuf>,
) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(parent)?;

    for dir in dirs {
        let target_dir = parent.join(dir);
        fs::create_dir_all(target_dir)?;
    }

    for file in files {
        let target_file = parent.join(file);
        create_file_with_dirs(target_file)?;
    }

    Ok(())
}

pub fn create_file_with_dirs<P: AsRef<Path>>(path: P) -> Result<(), Box<dyn Error>> {
    File::create(path).map(|_| ()).map_err(|e| e.into())
}

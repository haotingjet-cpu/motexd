use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;
use thiserror::Error;

pub enum CreateFileStatus {
    Success,
    Existing,
}

pub fn construct(parent: &Path) -> Result<(), Box<dyn Error>> {
    let tex_path = parent.join("src").join("main.tex");
    let lock_path = parent.join("Motexd.lock");

    let _ = create_file_with_dirs(tex_path)?;

    let _ = create_file_with_dirs(lock_path)?;

    Ok(())
}

pub fn create_file_with_dirs<P: AsRef<Path>>(path: P) -> Result<CreateFileStatus, Box<dyn Error>> {
    let path = path.as_ref();

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let res = OpenOptions::new().write(true).create_new(true).open(path);

    match res {
        Ok(_) => Ok(CreateFileStatus::Success),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            // 檔案已存在
            Ok(CreateFileStatus::Existing)
        }
        Err(_) => Err("a".into()),
    }
}

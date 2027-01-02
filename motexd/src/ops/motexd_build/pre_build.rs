use motexd_utils::{Istr, construct::construct, path::RelPath};
use std::{
    error::Error,
    fmt::Display,
    fs::{File, OpenOptions},
    io::Write,
};

use super::GlobalContext;

pub fn pre_build(gctx: &GlobalContext) -> Result<(), Box<dyn Error>> {
    create_all_dir(gctx)?;
    let mut word_in_use_package_file = Istr::new();
    let mut use_package_file = create_use_package_from_depency(gctx)?;

    if let Some(p) = gctx.project_config.get() {
        for d in &p.dependences {
            let s = d.to_word();
            word_in_use_package_file = word_in_use_package_file + s;
        }
    }

    word_in_use_package_file = word_in_use_package_file + bib_setting(gctx)?;

    write_file(&mut use_package_file, &word_in_use_package_file)?;
    Ok(())
}

pub fn create_all_dir(gctx: &GlobalContext) -> Result<(), Box<dyn Error>> {
    if let Some(p) = gctx.project_config.get() {
        construct(&gctx.cwd, vec![&p.temp_dir_path, &p.dist], vec![])?;
    }
    Ok(())
}

pub fn write_file(file: &mut File, s: &dyn Display) -> Result<(), Box<dyn Error>> {
    writeln!(file, "{}", s)?;
    Ok(())
}

pub fn bib_setting(gctx: &GlobalContext) -> Result<Istr, Box<dyn Error>> {
    let mut w = Istr::new();
    if let Some(p) = gctx.project_config.get() {
        for i in &p.bib_path {
            let s = Istr::from(format!("\\addbibresource{{{}}}", i));
            w = w + s;
        }
    }
    Ok(w)
    //\addbibresource{refs.bib}
}

pub fn create_use_package_from_depency(gctx: &GlobalContext) -> Result<File, Box<dyn Error>> {
    if let Some(p) = gctx.project_config.get() {
        let temp_dir = gctx.cwd.join(&p.temp_dir_path);

        let use_package_file_path = temp_dir.join(RelPath::from_static("use_package.tex"));

        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(use_package_file_path)?;
        Ok(file)
    } else {
        Err("無法開啟設定檔".into())
    }
}

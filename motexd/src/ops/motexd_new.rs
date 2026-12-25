use crate::GlobalContext;
use crate::context::project::ProjectConfiguration;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::{error::Error, path::PathBuf};
use utils::construct::construct;

pub struct NewOptions {
    pub parent_folder: PathBuf,
    pub name: String,
}

pub fn new(gctx: &mut GlobalContext, opts: &NewOptions) -> Result<(), Box<dyn Error>> {
    create_files(opts)?;
    gctx.project_config
        .set(ProjectConfiguration::new(
            &opts.name,
            opts.parent_folder.to_owned(),
        ))
        .expect("只能設定一次".into());

    let project = gctx.project_config.get().unwrap();

    let mut toml_file = OpenOptions::new().read(true).write(true).open(
        opts.parent_folder
            .join(&opts.name)
            .join(Path::new("Motexd.toml")),
    )?;

    construct_toml_file(&mut toml_file, &project.name);

    let mut gitignore_file = OpenOptions::new().read(true).write(true).open(
        opts.parent_folder
            .join(&opts.name)
            .join(Path::new(".gitignore")),
    )?;

    construct_gitignore(&mut gitignore_file);

    Ok(())
}

fn create_files(opts: &NewOptions) -> Result<(), Box<dyn Error>> {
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
    Ok(())
}

pub fn construct_toml_file(toml_file: &mut File, name: &str) {
    use docs::create_defalt_template;
    let defalt_toml = create_defalt_template(name);

    toml_file.write_all(defalt_toml.as_bytes()).unwrap();
}

pub fn construct_gitignore(gitignore_file: &mut File) {
    use docs::defalt_template::GITIGNORE_TEMPLATE;

    gitignore_file
        .write_all(GITIGNORE_TEMPLATE.as_bytes())
        .unwrap();
}

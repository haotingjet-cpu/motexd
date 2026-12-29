use crate::GlobalContext;
use crate::context::project::ProjectConfiguration;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::{error::Error, path::PathBuf};
use utils::construct::construct;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub struct NewOptions {
    pub parent_folder: PathBuf,
    pub name: String,
    pub with_git: bool,
}

pub fn new(_: &GlobalContext, opts: &NewOptions) -> Result<(), Box<dyn Error>> {
    create_files(opts)?;

    let project = ProjectConfiguration::new(&opts.name, opts.parent_folder.to_owned());

    let project_path = opts.parent_folder.join(&opts.name);

    if opts.with_git {
        check_to_init_git(&project_path)?;
    }

    let mut toml_file = open_opts().open(project_path.join(Path::new("Motexd.toml")))?;

    construct_toml_file(&mut toml_file, &project.name);

    let mut main_tex_file = open_opts().open(project_path.join(Path::new("src/main.tex")))?;

    construct_main_tex(&mut main_tex_file);

    Ok(())
}

fn open_opts() -> OpenOptions {
    let mut o = OpenOptions::new();
    o.read(true).write(true).create(true);
    o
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
        vec![
            &PathBuf::from("dist"),
            &PathBuf::from("motexd"),
            &PathBuf::from("src"),
        ],
        vec![],
    )?;
    Ok(())
}

pub fn construct_toml_file(toml_file: &mut File, name: &str) {
    use docs::create_defalt_template;
    let defalt_toml = create_defalt_template(name);

    toml_file.write_all(defalt_toml.as_bytes()).unwrap();
}

fn check_to_init_git(project_path: &PathBuf) -> Result<(), Box<dyn Error>> {
    let has_git = {
        let mut cmd = Command::new("git");
        cmd.arg("--version");

        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        match cmd.output() {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    };

    if has_git {
        let mut cmd = Command::new("git");
        cmd.arg("init").arg(project_path);

        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        cmd.output()?;

        let mut gitignore_file = open_opts().open(project_path.join(Path::new(".gitignore")))?;

        construct_gitignore(&mut gitignore_file);
    }

    Ok(())
}

pub fn construct_gitignore(gitignore_file: &mut File) {
    use docs::defalt_template::GITIGNORE_TEMPLATE;

    gitignore_file
        .write_all(GITIGNORE_TEMPLATE.as_bytes())
        .unwrap();
}

pub fn construct_main_tex(tex_file: &mut File) {
    use docs::defalt_template::MAIN_TEX_TEMPLATE;
    tex_file.write_all(MAIN_TEX_TEMPLATE.as_bytes()).unwrap()
}

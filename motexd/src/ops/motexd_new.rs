use crate::GlobalContext;
use crate::context::project::ProjectConfiguration;
use motexd_utils::{
    construct::construct,
    path::{AbsPathBuf, PathUtils, RelPath, RelPathBuf},
};
use std::error::Error;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::process::Command;

pub struct NewOptions {
    pub parent_folder: AbsPathBuf,
    pub name: String,
    pub with_git: bool,
}

pub fn new(_: &GlobalContext, opts: &NewOptions) -> Result<(), Box<dyn Error>> {
    create_files(opts)?;

    let project = ProjectConfiguration::new(&opts.name, opts.parent_folder.to_owned())
        .ok_or("project config 無法建立")?;

    let name = RelPathBuf::new(&opts.name).ok_or("非法專案路徑")?;

    let project_path = opts.parent_folder.join(&name);

    if opts.with_git {
        check_to_init_git(&project_path)?;
    }

    let mut toml_file = open_opts().open(project_path.join(RelPath::from_static("Motexd.toml")))?;

    construct_toml_file(&mut toml_file, &project.name)?;

    let mut main_tex_file = open_opts().open(project_path.join(&project.entry))?;

    create_main_tex(&mut main_tex_file)?;

    Ok(())
}

fn open_opts() -> OpenOptions {
    let mut o = OpenOptions::new();
    o.read(true).write(true).create(true);
    o
}

fn create_files(opts: &NewOptions) -> Result<(), Box<dyn Error>> {
    if !opts.parent_folder.as_path().exists() {
        return Err("{opts.parent_folder} is not exist".into());
    }

    let project_path = opts
        .parent_folder
        .join(RelPath::from_static(opts.name.as_str()));

    if project_path.exists() {
        return Err("專案 已存在".into());
    }
    construct(&opts.parent_folder, vec![], vec![])?;

    construct(
        &project_path,
        vec![
            &RelPath::from_static("dist"),
            &RelPath::from_static("motexd"),
            &RelPath::from_static("src"),
        ],
        vec![],
    )?;
    Ok(())
}

pub fn construct_toml_file(toml_file: &mut File, name: &str) -> Result<(), Box<dyn Error>> {
    use motexd_util_template::create_defalt_template;
    let defalt_toml = create_defalt_template(name);

    toml_file.write_all(defalt_toml?.as_bytes())?;
    Ok(())
}

fn check_to_init_git(project_path: &AbsPathBuf) -> Result<(), Box<dyn Error>> {
    let has_git = {
        let mut cmd = Command::new("git");
        cmd.arg("--version");

        match cmd.output() {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    };

    if has_git {
        let mut cmd = Command::new("git");
        cmd.arg("init").arg(project_path.as_path());

        cmd.output()?;

        let mut gitignore_file =
            open_opts().open(project_path.join(RelPath::from_static(".gitignore")))?;

        construct_gitignore(&mut gitignore_file)?;
    }

    Ok(())
}

pub fn construct_gitignore(gitignore_file: &mut File) -> Result<(), Box<dyn Error>> {
    use motexd_util_template::defalt_template::GITIGNORE_TEMPLATE;

    gitignore_file.write_all(GITIGNORE_TEMPLATE.as_bytes())?;
    Ok(())
}

pub fn create_main_tex(tex_file: &mut File) -> Result<(), Box<dyn Error>> {
    use motexd_util_template::defalt_template::MAIN_TEX_TEMPLATE;
    tex_file.write_all(MAIN_TEX_TEMPLATE.as_bytes())?;
    Ok(())
}

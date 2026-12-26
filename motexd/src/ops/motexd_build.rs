use crate::GlobalContext;
use crate::context::project::ProjectConfiguration;
use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use utils::Istr;

pub struct BuildOptions {}

pub fn build(gctx: &GlobalContext, _: &BuildOptions) -> Result<(), Box<dyn Error>> {
    let project_config = ProjectConfiguration::init_from_path(gctx.cmd.join("Motexd.toml"))?;

    gctx.project_config
        .set(project_config)
        .expect("專案設定檔無法寫回 gctx");

    if let Some(p) = gctx.project_config.get() {
        p.display();
        p.dependences
            .iter()
            .for_each(|a| println!("name:{} version: {}", a.name, a.version));

        let pdf_mode = Istr::from(format!("$pdf_mode = {};", p.compiler.pdf_mode_num()));

        let mut compile_arg = vec!["-synctex=1", "-interaction=nonstopmode"];
        if p.shell_escape {
            compile_arg.push("-shell-escape");
        }

        let compile_val = p.compiler.compile_val(compile_arg);

        let x = pdf_mode + compile_val;

        let mut f = create_latexmkrc_file(gctx.cmd.join(&p.temp_dir_path))?;

        f.write_all(x.as_str().as_bytes())?;

        println!("{}", x);
    }

    println!("building");
    Ok(())
}

fn create_latexmkrc_file(temp_dir_path: PathBuf) -> Result<File, Box<dyn Error>> {
    let f = File::create(temp_dir_path.join(".latexmkrc"))?;
    Ok(f)
}

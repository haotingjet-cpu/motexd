pub use crate::GlobalContext;
pub use crate::context::project::ProjectConfiguration;

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use utils::Istr;

pub mod pre_build;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub struct BuildOptions {}

pub fn build(gctx: &GlobalContext, _: &BuildOptions) -> Result<(), Box<dyn Error>> {
    let project_config = ProjectConfiguration::init_from_path(gctx.cmd.join("Motexd.toml"))?;

    gctx.project_config
        .set(project_config)
        .expect("專案設定檔無法寫回 gctx");

    let project_config = gctx
        .project_config
        .get()
        .expect("專案設定檔無法從 gctx 打開");
    project_config.display(gctx);

    project_config
        .dependences
        .iter()
        .for_each(|a| gctx.shell.println(a.to_word()));

    write_latexmkrc_file(project_config, gctx.cmd.join(&project_config.temp_dir_path))?;

    build_cmd(gctx, gctx.cmd.join(&project_config.temp_dir_path))?;

    move_pdf(
        gctx.cmd.join(&project_config.temp_dir_path),
        gctx.cmd.join(&project_config.dist),
    )?;

    Ok(())
}

fn move_pdf(temp_dir: PathBuf, dist_dir: PathBuf) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(&dist_dir)?;

    for entry in fs::read_dir(&temp_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext.eq_ignore_ascii_case("pdf") {
                    if let Some(file_name) = path.file_name() {
                        let dest_path = dist_dir.join(file_name);

                        if fs::rename(&path, &dest_path).is_err() {
                            fs::copy(&path, &dest_path)?;
                            fs::remove_file(&path)?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn build_cmd(gctx: &GlobalContext, temp_dir: PathBuf) -> Result<(), Box<dyn Error>> {
    let path = temp_dir.join(".latexmkrc");

    let mut cmd = Command::new("latexmk");

    cmd.arg("-r").arg(path);

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd.stdout(Stdio::piped()).spawn()?;

    let stdout = child.stdout.take().expect("無法取得 stdout");
    let reader = BufReader::new(stdout);

    for line in reader.lines() {
        match line {
            Ok(text) => gctx.shell.println(format!("│ {}", text)),
            Err(e) => gctx.shell.eprintln(format!("│ {}", e)),
        }
    }

    let status = child.wait()?;
    gctx.shell.println(format!["進程結束，狀態碼: {}", status]);
    Ok(())
}

fn write_latexmkrc_file(
    p: &ProjectConfiguration,
    temp_dir_path: PathBuf,
) -> Result<(), Box<dyn Error>> {
    let mut f = File::create(temp_dir_path.join(".latexmkrc"))?;

    let latexxmkrc_word = {
        let pdf_mode = Istr::from(format!("$pdf_mode = {};", p.compiler.pdf_mode_num()));

        let mut compile_arg = vec!["-synctex=1", "-interaction=nonstopmode"];
        if p.shell_escape {
            compile_arg.push("-shell-escape");
        }

        let out_dir = Istr::from(format!(
            "$out_dir = '{}';",
            p.temp_dir_path.to_str().unwrap()
        ));

        let ensure_path = Istr::from(format!(
            "ensure_path('TEXINPUTS', {});",
            vec![p.temp_dir_path.to_str().unwrap(), "src"].join(", ")
        ));

        let defalt_file = Istr::from(format!(
            "@default_files = ('{}');",
            p.entry.to_str().unwrap()
        ));

        let compile_val = p.compiler.compile_val(compile_arg);
        pdf_mode
            + Istr::i()
            + out_dir
            + Istr::i()
            + compile_val
            + Istr::i()
            + ensure_path
            + Istr::i()
            + defalt_file
    };

    f.write_all(latexxmkrc_word.as_str().as_bytes())?;

    Ok(())
}

pub use crate::GlobalContext;
pub use crate::context::project::ProjectConfiguration;

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use motexd_util_support::SupportedCompiler;
use motexd_util_tracker::Tracker;
use motexd_utils::{
    Istr,
    path::{AbsPath, RelPath},
};
use std::fs::File;
use std::io::Write;

pub mod pre_build;

#[derive(Debug)]
pub struct BuildOptions {
    pub watch: bool,
    pub view: bool,
    pub use_latexmk: bool,
}

pub fn build(gctx: &GlobalContext, opts: &BuildOptions) -> Result<(), Box<dyn Error>> {
    if opts.use_latexmk {
        build_with_latexmk(gctx, opts)?;
    } else {
        build_without_latexmk(gctx, opts)?;
    }
    Ok(())
}

pub fn build_with_latexmk(gctx: &GlobalContext, opts: &BuildOptions) -> Result<(), Box<dyn Error>> {
    gctx.init_project()?;

    let project_config = gctx
        .project_config
        .get()
        .ok_or("專案設定檔無法從 gctx 打開")?;
    project_config.display(gctx);

    self::pre_build::pre_build(gctx)?;

    write_latexmkrc_file(
        project_config,
        &gctx.cwd.join(&project_config.temp_dir_path),
        opts.view,
    )?;

    build_cmd(
        gctx,
        &gctx.cwd.join(&project_config.temp_dir_path),
        opts.watch,
    )?;

    move_pdf(
        &gctx.cwd.join(&project_config.temp_dir_path),
        &gctx.cwd.join(&project_config.dist),
    )?;

    Ok(())
}

pub fn build_without_latexmk(gctx: &GlobalContext, _: &BuildOptions) -> Result<(), Box<dyn Error>> {
    gctx.init_project()?;

    let project_config = gctx
        .project_config
        .get()
        .ok_or("專案設定檔無法從 gctx 打開")?;
    project_config.display(gctx);

    let mut tracker = Tracker::new();

    let entry_name = project_config
        .entry
        .as_path()
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    self::pre_build::pre_build(gctx)?;
    loop {
        let next_compiler = tracker.get_next_compiler(
            entry_name.as_str(),
            project_config.compiler.clone(),
            &project_config.bib_backend,
            &gctx.cwd.join(&project_config.temp_dir_path),
        )?;

        if let Some(compiler) = next_compiler {
            let cmd = get_build_cmd_without_latexmk(gctx, compiler, &entry_name)?;
            cmd_run(gctx, cmd)?;
        } else {
            break;
        }
    }
    move_pdf(
        &gctx.cwd.join(&project_config.temp_dir_path),
        &gctx.cwd.join(&project_config.dist),
    )?;
    Ok(())
}

fn cmd_run(gctx: &GlobalContext, mut cmd: Command) -> Result<(), Box<dyn Error>> {
    let mut child = cmd.stdout(Stdio::piped()).spawn()?;

    let stdout = child.stdout.take().ok_or("無法取得 stdout")?;
    let reader = BufReader::new(stdout);

    for line in reader.lines() {
        match line {
            Ok(text) => gctx.shell.println(format!("│ {}", text)),
            Err(e) => gctx.shell.eprintln(format!("│ {}", e)),
        }
    }

    let status = child.wait()?;
    gctx.shell.println(format!("進程結束，狀態碼: {}", status));
    Ok(())
}

fn move_pdf(temp_dir: &AbsPath, dist_dir: &AbsPath) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(dist_dir)?;

    for entry in fs::read_dir(temp_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file()
            && let Some(ext) = path.extension()
            && ext.eq_ignore_ascii_case("pdf")
            && let Some(file_name) = path.file_name()
        {
            let dest_path = dist_dir.join(RelPath::new(file_name).ok_or("非法路徑名稱")?);

            if fs::rename(&path, &dest_path).is_err() {
                fs::copy(&path, &dest_path)?;
                fs::remove_file(&path)?;
            }
        }
    }
    Ok(())
}

fn build_cmd(gctx: &GlobalContext, temp_dir: &AbsPath, watch: bool) -> Result<(), Box<dyn Error>> {
    let path = temp_dir.join(RelPath::from_static(".latexmkrc"));

    let mut cmd = Command::new("latexmk");

    if watch {
        cmd.arg("-pvc");
    }

    cmd.arg("-r").arg(path.as_path());

    cmd_run(gctx, cmd)?;
    Ok(())
}

fn get_build_cmd_without_latexmk(
    gctx: &GlobalContext,
    compiler: SupportedCompiler,
    entry_name: &str,
) -> Result<Command, Box<dyn Error>> {
    let mut cmd = Command::new(compiler.to_string());
    let project = gctx.project_config.get().ok_or("無法勘起 project config")?;
    let tmp_dir = gctx.cwd.join(&project.temp_dir_path);
    match compiler {
        SupportedCompiler::Biber => {
            let mut entry = project.entry.clone();
            entry.set_extension("");
            cmd.arg(format!("--output-directory={}", tmp_dir.display()));
            cmd.arg(entry_name);
        }
        SupportedCompiler::Bibtex => {
            todo!("bibtex not support")
        }
        _ => {
            cmd.arg(format!("-output-directory={}", tmp_dir.display()));
            cmd.arg(project.entry.as_path());
        }
    }
    Ok(cmd)
}

fn write_latexmkrc_file(
    p: &ProjectConfiguration,
    temp_dir_path: &AbsPath,
    view: bool,
) -> Result<(), Box<dyn Error>> {
    let mut f = File::create(temp_dir_path.join(RelPath::from_static(".latexmkrc")))?;

    let latexxmkrc_word = {
        let pdf_mode = Istr::from(format!("$pdf_mode = {};", p.compiler.pdf_mode_num()));

        let mut compile_arg = vec!["-synctex=1", "-interaction=nonstopmode"];
        if p.shell_escape {
            compile_arg.push("-shell-escape");
        }

        let out_dir = Istr::from(format!(
            "$out_dir = '{}';",
            p.temp_dir_path.to_str().ok_or("out_dir 無法取得")?
        ));

        let view = if view {
            Istr::i()
        } else {
            Istr::from("$view = 'none';")
        };

        let ensure_path = Istr::from(format!(
            "ensure_path('TEXINPUTS', {});",
            [
                p.temp_dir_path.to_str().ok_or("temp_dir_path 無法取得")?,
                "src"
            ]
            .iter()
            .map(|s| format!("\"{}\"", s))
            .collect::<Vec<String>>()
            .join(", ")
        ));

        let defalt_file = Istr::from(format!(
            "@default_files = ('{}');",
            p.entry.to_str().ok_or("default_files")?
        ));

        let compile_val = p.compiler.compile_val(compile_arg);
        pdf_mode
            + Istr::i()
            + out_dir
            + view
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

use std::{
    error::Error,
    fmt,
    fs::{self, OpenOptions},
    io::{BufRead, BufReader},
};

use motexd_util_support::{BibBackend, SupportedCompiler};
use motexd_utils::path::{AbsPath, AbsPathBuf, RelPath};
use regex::Regex;
use sha2::{Digest, Sha256};

const TRACK_FILE_EXTENSION_LIST: &[&str] = &["aux", "toc", "bbl", "bcf"];
const MAX_RUN_TIME: u8 = 5;

#[derive(Debug, Default)]
pub struct Tracker {
    pub run_times: u8,
    pub tracked_file: Vec<TrackedFile>,
    pub bib_has_run: bool, // false
}

#[derive(Debug)]
pub struct TrackedFile {
    pub file_path: AbsPathBuf,
    pub old_sha256: Option<[u8; 32]>,
    pub changed: bool,
}

impl Tracker {
    pub fn get_next_compiler(
        &mut self,
        entry_name: &str,
        compiler: SupportedCompiler,
        bib_backend: &Option<BibBackend>,
        temp_dir_path: &AbsPath,
    ) -> Result<Option<SupportedCompiler>, Box<dyn Error>> {
        if self.run_times >= MAX_RUN_TIME {
            return Err(format!("編譯出錯，已編譯超過 {} 次", MAX_RUN_TIME).into());
        }
        self.run_times += 1;

        let mut need_track_files = get_all_to_track_file_path(temp_dir_path, entry_name);
        self.delete_repeat_or_deleted_file(&mut need_track_files)
            .iter_push(need_track_files.into_iter());

        for file_data in &mut self.tracked_file {
            let bytes = fs::read(&file_data.file_path)?;
            let new_sha: [u8; 32] = Sha256::digest(&bytes).into();

            if let Some(old_sha) = file_data.old_sha256 {
                file_data.changed = old_sha != new_sha;
            } else {
                file_data.changed = true;
            }
            file_data.old_sha256 = Some(new_sha);
        }

        let bib_source_changed = match bib_backend {
            Some(BibBackend::Biber) => self.tracked_file.iter().any(|f| {
                f.changed && f.file_path.extension().and_then(|s| s.to_str()) == Some("bcf")
            }),
            Some(BibBackend::Bibtex) => self.tracked_file.iter().any(|f| {
                f.changed && f.file_path.extension().and_then(|s| s.to_str()) == Some("aux")
            }),
            None => false,
        };

        if (!self.bib_has_run || bib_source_changed)
            && let Some(bib_compiler) =
                self.check_bib_needed(entry_name, bib_backend, temp_dir_path)?
        {
            self.bib_has_run = true;
            return Ok(Some(bib_compiler));
        }

        if self.run_times == 1 || self.tracked_file.iter().any(|t| t.changed) {
            Ok(Some(compiler))
        } else {
            Ok(None)
        }
    }

    fn check_bib_needed(
        &self,
        entry_name: &str,
        bib_backend: &Option<BibBackend>,
        temp_dir_path: &AbsPath,
    ) -> Result<Option<SupportedCompiler>, Box<dyn Error>> {
        match bib_backend {
            Some(BibBackend::Bibtex) => {
                let aux_path =
                    temp_dir_path.join(RelPath::from_static(&format!("{}.aux", entry_name)));
                if !aux_path.is_file() {
                    return Ok(None);
                }

                let bib_check = Regex::new(r"\\bibdata\{[^}]+\}")?;
                let cite_check = Regex::new(r"\\citation\{[^}]+\}")?;
                let file = OpenOptions::new().read(true).open(aux_path)?;
                let buf_reader = BufReader::new(file);

                let mut has_bib = false;
                let mut has_cite = false;

                for line in buf_reader.lines() {
                    let line = line.unwrap_or_default();
                    has_bib = has_bib || bib_check.is_match(&line);
                    has_cite = has_cite || cite_check.is_match(&line);

                    if has_bib && has_cite {
                        return Ok(Some(SupportedCompiler::Bibtex));
                    }
                }
            }
            Some(BibBackend::Biber) => {
                let bcf_path =
                    temp_dir_path.join(RelPath::from_static(&format!("{}.bcf", entry_name)));
                if !bcf_path.as_path().is_file() {
                    return Ok(None);
                }

                let file = OpenOptions::new().read(true).open(bcf_path)?;
                let buf_reader = BufReader::new(file);

                let mut has_bib = false;
                let mut has_cite = false;

                for line in buf_reader.lines() {
                    let line = line.unwrap_or_default();
                    has_bib = has_bib || line.contains("<bcf:datasource");
                    has_cite = has_cite || line.contains("<bcf:citekey");

                    if has_bib && has_cite {
                        return Ok(Some(SupportedCompiler::Biber));
                    }
                }
            }
            None => {}
        }
        Ok(None)
    }

    fn delete_repeat_or_deleted_file(&mut self, v_2: &mut Vec<AbsPathBuf>) -> &mut Self {
        // v_1 保留交集
        let v_1 = &mut self.tracked_file;
        v_1.retain(|f| v_2.contains(&f.file_path));

        // v_2 保留 v_2 差集 v_1
        v_2.retain(|p| !v_1.iter().any(|f| &f.file_path == p));
        self
    }

    fn iter_push(&mut self, to_push: impl Iterator<Item = AbsPathBuf>) {
        to_push.for_each(|path| self.tracked_file.push(TrackedFile::new(path)));
    }

    pub fn new() -> Self {
        Self::default()
    }
}

fn get_all_to_track_file_path(parent_dir: &AbsPath, entry_name: &str) -> Vec<AbsPathBuf> {
    TRACK_FILE_EXTENSION_LIST
        .iter()
        .filter_map(|ext| {
            let path = parent_dir.join(RelPath::from_static(&format!("{}.{}", entry_name, ext)));
            if path.as_path().is_file() {
                Some(path)
            } else {
                None
            }
        })
        .collect()
}

impl TrackedFile {
    pub fn new(path: AbsPathBuf) -> Self {
        Self {
            file_path: path,
            old_sha256: None,
            changed: true,
        }
    }
}

impl fmt::Display for TrackedFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} have {}", self.file_path.display(), {
            if self.changed {
                "changed"
            } else {
                "not changed"
            }
        })
    }
}

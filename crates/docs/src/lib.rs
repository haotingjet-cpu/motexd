pub use crate::defalt_template::create_defalt_template;

use motexd_util_depency::{DepOption, DependentPackage};
use serde::Deserialize;
use std::collections::HashMap;
use std::{error::Error, fs, path::Path};
use toml;

pub mod defalt_template;
pub mod toml_define;
use toml_define::{BibInfo, BuildInfo, Dependences, MainData};

pub fn read_toml<P: AsRef<Path>>(path: P) -> Result<ProjectConfig, Box<dyn Error>> {
    let raw_file = fs::read_to_string(path)?;
    let project_config: ProjectConfig = toml::from_str(&raw_file)?;

    Ok(project_config)
}

#[derive(Deserialize, Debug)]
pub struct ProjectConfig {
    pub project: MainData,
    pub build: BuildInfo,
    pub bib: Option<BibInfo>,
    #[serde(default)]
    pub dependencies: HashMap<String, Dependences>,
}

impl ProjectConfig {
    pub fn name(&self) -> String {
        self.project.name()
    }
    pub fn version(&self) -> String {
        self.project.version()
    }

    pub fn authors(&self) -> Vec<String> {
        if let Some(a) = &self.project.metadata {
            a.author()
        } else {
            vec![]
        }
    }

    pub fn doi(&self) -> Option<String> {
        if let Some(metadata) = &self.project.metadata {
            // 沒 metadata 或有 metadata 但沒有 doi 都會回傳 `None`
            metadata.doi()
        } else {
            None
        }
    }

    pub fn compiler(&self) -> String {
        self.build.compiler()
    }

    pub fn entry(&self) -> Option<String> {
        self.build.entry()
    }

    pub fn dist(&self) -> Option<String> {
        self.build.dist()
    }

    pub fn cache_dir_path(&self) -> Option<String> {
        self.build.temp_dir()
    }

    pub fn bib_path(&self) -> Vec<String> {
        if let Some(b) = &self.bib {
            b.bib_path().unwrap_or_default()
        } else {
            vec![]
        }
    }

    pub fn bib_baackend(&self) -> Option<String> {
        if let Some(b) = &self.bib {
            Some(b.backend())
        } else {
            None
        }
    }

    pub fn shell_escape(&self) -> bool {
        self.build.shell_escape()
    }

    pub fn get_dependences(&self) -> Vec<DependentPackage> {
        let dep_vec = self.dependencies.iter().map(|(dep_name, info)| {
            let (version, opt) = match info {
                toml_define::Dependences::Simple(v) => (v, vec![]),
                toml_define::Dependences::Detail { version, options } => {
                    let opts = options.iter().map(|(set_name, status)| match status {
                        toml_define::DependencesOptions::Simple => {
                            DepOption::Simple(set_name.to_owned())
                        }
                        toml_define::DependencesOptions::Detail(s) => DepOption::Detail {
                            name: set_name.to_owned(),
                            info: s.to_owned(),
                        },
                    });
                    (version, opts.collect())
                }
            };
            DependentPackage {
                name: dep_name.to_owned(),
                version: version.to_owned(),
                options: opt,
            }
        });

        dep_vec.collect()
    }
}

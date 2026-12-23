use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
pub struct MainData {
    name: String,
    version: String,
    pub metadata: Option<MetaData>,
}

impl MainData {
    pub(crate) fn name(&self) -> String {
        self.name.to_owned()
    }

    pub(crate) fn version(&self) -> String {
        self.version.to_owned()
    }
}

#[derive(Deserialize, Debug)]
pub struct MetaData {
    author: Vec<String>,
    doi: Option<String>,
}

impl MetaData {
    pub(crate) fn author(&self) -> Vec<String> {
        self.author.clone()
    }

    pub(crate) fn doi(&self) -> Option<String> {
        self.doi.to_owned()
    }
}

#[derive(Deserialize, Debug)]
pub struct BuildInfo {
    engine: String,
    entry: Option<String>,
    temp_dir: Option<String>,
    dist: Option<String>,
    shell_escape: bool,
}

impl BuildInfo {
    pub fn compiler(&self) -> String {
        self.engine.to_owned()
    }

    pub fn temp_dir(&self) -> Option<String> {
        self.temp_dir.to_owned()
    }
    pub fn dist(&self) -> Option<String> {
        self.dist.to_owned()
    }

    pub fn shell_escape(&self) -> bool {
        self.shell_escape
    }

    pub fn entry(&self) -> Option<String> {
        self.entry.clone()
    }
}

#[derive(Deserialize, Debug)]
pub struct BibInfo {
    path: Option<Vec<String>>,
    backend: String,
}

impl BibInfo {
    pub(crate) fn bib_path(&self) -> Option<Vec<String>> {
        self.path.to_owned()
    }
    pub(crate) fn backend(&self) -> String {
        self.backend.to_owned()
    }
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum Dependences {
    Simple(String), // version
    Detail {
        version: String,
        #[serde(default)]
        options: HashMap<String, DependencesOptions>,
    },
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum DependencesOptions {
    Simple,
    Detail(String),
}

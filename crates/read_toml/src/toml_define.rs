use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
pub struct MainData {
    name: String,
    version: String,
    main: String,
    pub metadata: Option<MetaData>,
}

impl MainData {
    pub(crate) fn name(&self) -> String {
        self.name.to_owned()
    }

    pub(crate) fn version(&self) -> String {
        self.version.to_owned()
    }

    pub(crate) fn main_tex_path(&self) -> String {
        self.main.to_owned()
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
    pub engine: String,
    pub path: String,
    pub shell_escape: bool,
}

impl BuildInfo {
    pub fn compiler(&self) -> String {
        self.engine.to_owned()
    }

    pub fn path(&self) -> String {
        self.path.to_owned()
    }
}

#[derive(Deserialize, Debug)]
pub struct BibInfo {
    path: Vec<String>,
}

impl BibInfo {
    pub(crate) fn bib_path(&self) -> Vec<String> {
        self.path.to_owned()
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

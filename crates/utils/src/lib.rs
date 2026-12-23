pub mod command_prelude;
pub mod construct;

#[derive(Debug)]
pub struct DependencesVec {
    pub name: String,
    pub version: String,
    pub options: Vec<DepOption>,
}

#[derive(Debug)]
pub enum DepOption {
    Simple(String),
    Detail { name: String, info: String },
}

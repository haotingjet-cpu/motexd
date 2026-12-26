pub use self::istr::Istr;

pub mod construct;
pub mod istr;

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

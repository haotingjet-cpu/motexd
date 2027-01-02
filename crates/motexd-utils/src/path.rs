use std::{
    borrow::{Borrow, Cow},
    ffi::OsStr,
    fmt,
    ops::Deref,
    path::{Display, Path, PathBuf},
    str::FromStr,
};

#[derive(Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RelPath {
    path: Path,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RelPathBuf {
    path: PathBuf,
}

pub trait PathUtils {
    fn exists(&self) -> bool;
}

impl PathUtils for AbsPathBuf {
    fn exists(&self) -> bool {
        self.as_path().exists()
    }
}

impl PathUtils for AbsPath {
    fn exists(&self) -> bool {
        self.as_path().exists()
    }
}

impl PathUtils for RelPath {
    fn exists(&self) -> bool {
        self.as_path().exists()
    }
}

impl PathUtils for RelPathBuf {
    fn exists(&self) -> bool {
        self.as_path().exists()
    }
}

impl RelPath {
    pub fn new<S: AsRef<Path> + ?Sized>(s: &S) -> Option<&Self> {
        let p = s.as_ref();
        if p.is_relative() {
            Some(unsafe { &*(p as *const Path as *const RelPath) })
        } else {
            None
        }
    }

    /// 新增時以確保必然成功，例如 AbsPath::new("lala") 這種
    pub fn from_static(s: &str) -> &Self {
        #[allow(clippy::unwrap_used)]
        Self::new(s).unwrap()
    }

    pub fn join(&self, oth: &RelPath) -> RelPathBuf {
        RelPathBuf {
            path: self.path.join(&oth.path),
        }
    }

    pub fn as_path(&self) -> &Path {
        &self.path
    }
}

impl RelPathBuf {
    pub fn new<P: Into<PathBuf>>(p: P) -> Option<Self> {
        let path = p.into();
        if path.is_relative() {
            Some(Self { path })
        } else {
            None
        }
    }

    pub fn set_extension<S: AsRef<OsStr>>(&mut self, s: S) {
        self.path.set_extension(s);
    }

    pub fn extension(&mut self) -> Option<&OsStr> {
        self.path.extension()
    }

    pub fn push(&mut self, oth: &RelPath) {
        self.path.push(&oth.path);
    }

    pub fn as_ref_path(&self) -> &RelPath {
        unsafe { &*(self.path.as_path() as *const Path as *const RelPath) }
    }
}

impl Deref for RelPathBuf {
    type Target = RelPath;
    fn deref(&self) -> &Self::Target {
        self.as_ref_path()
    }
}

impl Borrow<RelPath> for RelPathBuf {
    fn borrow(&self) -> &RelPath {
        self.as_ref_path()
    }
}

impl ToOwned for RelPath {
    type Owned = RelPathBuf;
    fn to_owned(&self) -> Self::Owned {
        RelPathBuf {
            path: self.path.to_path_buf(),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AbsPath {
    path: Path,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AbsPathBuf {
    path: PathBuf,
}

impl AbsPath {
    pub fn new<S: AsRef<Path> + ?Sized>(s: &S) -> Option<&Self> {
        let p = s.as_ref();
        if p.is_absolute() {
            Some(unsafe { &*(p as *const Path as *const AbsPath) })
        } else {
            None
        }
    }

    /// 新增時以確保必然成功，例如 AbsPath::new("lala") 這種
    pub fn unwrap_new(s: &str) -> &Self {
        #[allow(clippy::unwrap_used)]
        Self::new(s).unwrap()
    }

    pub fn join(&self, oth: &RelPath) -> AbsPathBuf {
        AbsPathBuf {
            path: self.path.join(&oth.path),
        }
    }

    pub fn is_file(&self) -> bool {
        self.path.is_file()
    }

    pub fn parent(&self) -> Option<&AbsPath> {
        self.path.parent().and_then(AbsPath::new)
    }

    pub fn as_path(&self) -> &Path {
        &self.path
    }
}

impl AbsPathBuf {
    pub fn new<P: Into<PathBuf>>(p: P) -> Option<Self> {
        let path = p.into();
        if path.is_absolute() {
            Some(Self { path })
        } else {
            None
        }
    }

    /// 原地拼接相對路徑
    pub fn push(&mut self, oth: &RelPath) {
        self.path.push(&oth.path);
    }

    pub fn as_abs_path(&self) -> &AbsPath {
        unsafe { &*(self.path.as_path() as *const Path as *const AbsPath) }
    }

    pub fn extension(&self) -> Option<&OsStr> {
        self.path.extension()
    }
}

impl Deref for AbsPathBuf {
    type Target = AbsPath;
    fn deref(&self) -> &Self::Target {
        self.as_abs_path()
    }
}

impl Borrow<AbsPath> for AbsPathBuf {
    fn borrow(&self) -> &AbsPath {
        self.as_abs_path()
    }
}

impl ToOwned for AbsPath {
    type Owned = AbsPathBuf;
    fn to_owned(&self) -> Self::Owned {
        AbsPathBuf {
            path: self.path.to_path_buf(),
        }
    }
}

impl AsRef<Path> for RelPath {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}
impl AsRef<Path> for RelPathBuf {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}
impl AsRef<Path> for AbsPath {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}
impl AsRef<Path> for AbsPathBuf {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

#[derive(Debug, Clone)]
pub struct PathParseError(String);

impl fmt::Display for PathParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AbsPath {
    pub fn to_abs_path_buf(&self) -> AbsPathBuf {
        AbsPathBuf {
            path: self.path.to_path_buf(),
        }
    }
}

impl std::error::Error for PathParseError {}

impl FromStr for AbsPathBuf {
    type Err = PathParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let path = PathBuf::from(s);
        AbsPathBuf::new(path)
            .ok_or_else(|| PathParseError(format!("必須是絕對路徑，但收到: '{}'", s)))
    }
}

impl FromStr for RelPathBuf {
    type Err = PathParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let path = PathBuf::from(s);
        RelPathBuf::new(path)
            .ok_or_else(|| PathParseError(format!("必須是相對路徑，但收到: '{}'", s)))
    }
}

impl RelPath {
    pub fn to_str(&self) -> Option<&str> {
        self.path.to_str()
    }

    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        self.path.to_string_lossy()
    }

    pub fn display(&self) -> Display<'_> {
        self.path.display()
    }
}

impl AbsPath {
    pub fn to_str(&self) -> Option<&str> {
        self.path.to_str()
    }

    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        self.path.to_string_lossy()
    }

    pub fn display(&self) -> Display<'_> {
        self.path.display()
    }
}

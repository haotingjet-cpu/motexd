use std::borrow::Borrow;
use std::ops::Deref;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RelPath {
    path: Path,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RelPathBuf {
    path: PathBuf,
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

    pub fn join(&self, oth: &RelPath) -> AbsPathBuf {
        AbsPathBuf {
            path: self.path.join(&oth.path),
        }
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

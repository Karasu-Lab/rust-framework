use super::{ByteStream, EntryStream, Metadata, ReadFile};
use crate::Result;
use crate::config::filesystems::LocalDisk;
use std::{path::PathBuf, sync::Arc};

pub(crate) struct Local {
    pub root: PathBuf,
    pub mount: Option<String>,
    pub public: bool,
    pub fake: Option<Fake>,
}

#[derive(Debug)]
pub(crate) struct Fake {
    pub name: String,
}

impl Fake {
    pub fn new(name: &str) -> Result<Self> {
        Ok(Self { name: name.into() })
    }
}

fn unsupported<T>() -> Result<T> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported).into())
}

impl Local {
    pub fn new(root: PathBuf, config: &LocalDisk) -> Self {
        Self {
            root,
            mount: config.mount.clone(),
            public: config.public,
            fake: None,
        }
    }

    pub fn fake(fake: Fake, config: Option<&LocalDisk>) -> Self {
        Self {
            root: PathBuf::new(),
            mount: config.and_then(|config| config.mount.clone()),
            public: config.is_some_and(|config| config.public),
            fake: Some(fake),
        }
    }

    pub async fn read_range(&self, _path: &str, _range: Option<&str>) -> Result<ReadFile> {
        unsupported()
    }

    pub async fn write(&self, _path: &str, _stream: ByteStream) -> Result<()> {
        unsupported()
    }

    pub async fn rename(&self, _path: &str, _destination: &str) -> Result<bool> {
        unsupported()
    }

    pub async fn metadata(&self, _path: &str) -> Result<Metadata> {
        unsupported()
    }

    pub async fn delete(&self, _path: &str) -> Result<()> {
        unsupported()
    }

    pub async fn make_directory(&self, _path: &str) -> Result<()> {
        unsupported()
    }

    pub async fn directory_exists(&self, _path: &str) -> Result<bool> {
        unsupported()
    }

    pub async fn delete_directory(&self, _path: &str) -> Result<()> {
        unsupported()
    }

    pub fn list(self: Arc<Self>, _path: String, _recursive: bool, _directories: bool) -> EntryStream {
        Box::pin(futures_util::stream::once(async { unsupported() }))
    }

    pub async fn same_root(&self, other: &Self) -> Result<bool> {
        Ok(self.root == other.root)
    }

    pub async fn same_file(&self, _path: &str, _other: &Self, _destination: &str) -> Result<bool> {
        unsupported()
    }
}

pub(crate) fn stream_file(_file: std::fs::File) -> ByteStream {
    Box::pin(futures_util::stream::once(async { unsupported() }))
}

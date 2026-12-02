use super::bucket::{Bucket, Head, ListPage, Object, Range};
use crate::{Result, config::filesystems::LaravelCloudDisk};
use bytes::Bytes;
use std::{sync::Arc, time::SystemTime};

#[derive(Clone)]
pub(crate) struct LaravelCloud {
    pub config: Arc<LaravelCloudDisk>,
}

fn unsupported<T>() -> Result<T> {
    Err(crate::error::fail(
        "Laravel Cloud Object Storage isn't supported on Workers",
    ))
}

impl LaravelCloud {
    pub fn new(config: LaravelCloudDisk) -> Self {
        Self {
            config: Arc::new(config),
        }
    }
    pub fn public_url(&self) -> Option<String> {
        None
    }
    pub async fn copy_from(&self, _: &Self, _: &str, _: &str) -> Result<bool> {
        unsupported()
    }
    pub fn presign(&self, _: &str, _: SystemTime, _: bool) -> Result<super::web::SignedRequest> {
        unsupported()
    }
}

impl Bucket for LaravelCloud {
    async fn head(&self, _: &str) -> Result<Head> {
        unsupported()
    }
    async fn get(&self, _: &str, _: Option<&Range>) -> Result<Object> {
        unsupported()
    }
    async fn put(&self, _: &str, _: Bytes) -> Result<()> {
        unsupported()
    }
    async fn delete(&self, _: &str) -> Result<()> {
        unsupported()
    }
    async fn list_page(&self, _: &str, _: bool, _: u16, _: Option<&str>) -> Result<ListPage> {
        unsupported()
    }
    async fn start_upload(&self, _: &str) -> Result<String> {
        unsupported()
    }
    async fn upload_part(&self, _: &str, _: &str, _: usize, _: Bytes) -> Result<String> {
        unsupported()
    }
    async fn complete_upload(&self, _: &str, _: &str, _: &[String]) -> Result<()> {
        unsupported()
    }
    async fn abort_upload(&self, _: &str, _: &str) -> Result<()> {
        unsupported()
    }
}

//! adjnite storage abstraction.
//!
//! Backends:
//! - `fs` (local filesystem) ? dev fallback / no-s3 profile
//! - `s3` (S3-compatible) ? MinIO/prod
//!
//! The same behavior is expected from both backends (see tests).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::StreamExt;
use object_store::aws::AmazonS3Builder;
use object_store::local::LocalFileSystem;
use object_store::path::Path as ObjectPath;
use object_store::{ObjectStore, PutPayload};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageBackendKind {
    Fs,
    S3,
}

impl StorageBackendKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fs => "fs",
            Self::S3 => "s3",
        }
    }
}

impl std::str::FromStr for StorageBackendKind {
    type Err = StorageError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fs" | "filesystem" | "local" => Ok(Self::Fs),
            "s3" | "minio" => Ok(Self::S3),
            other => Err(StorageError::InvalidConfig(format!(
                "unknown storage backend '{other}' (expected fs|s3)"
            ))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub backend: StorageBackendKind,
    /// Filesystem root (fs backend). Also used as local fallback root by callers if desired.
    pub fs_root: PathBuf,
    /// S3-compatible settings (s3 backend).
    pub s3_endpoint: String,
    pub s3_bucket: String,
    pub s3_region: String,
    pub s3_access_key_id: String,
    pub s3_secret_access_key: String,
    pub s3_force_path_style: bool,
}

impl StorageConfig {
    pub fn from_env() -> Result<Self, StorageError> {
        let backend_raw = std::env::var("ADJNITE_STORAGE_BACKEND").unwrap_or_else(|_| "fs".into());
        let backend: StorageBackendKind = backend_raw.parse()?;
        let fs_root =
            std::env::var("ADJNITE_STORAGE_FS_ROOT").unwrap_or_else(|_| ".adjnite-storage".into());
        let s3_endpoint = std::env::var("ADJNITE_S3_ENDPOINT")
            .or_else(|_| std::env::var("ADJNITE_MINIO_ENDPOINT"))
            .unwrap_or_default();
        let s3_bucket = std::env::var("ADJNITE_S3_BUCKET")
            .or_else(|_| std::env::var("ADJNITE_MINIO_BUCKET"))
            .unwrap_or_else(|_| "adjnite".into());
        let s3_region = std::env::var("ADJNITE_S3_REGION").unwrap_or_else(|_| "us-east-1".into());
        let s3_access_key_id = std::env::var("ADJNITE_S3_ACCESS_KEY_ID")
            .or_else(|_| std::env::var("ADJNITE_MINIO_ROOT_USER"))
            .unwrap_or_default();
        let s3_secret_access_key = std::env::var("ADJNITE_S3_SECRET_ACCESS_KEY")
            .or_else(|_| std::env::var("ADJNITE_MINIO_ROOT_PASSWORD"))
            .unwrap_or_default();
        let s3_force_path_style = std::env::var("ADJNITE_S3_FORCE_PATH_STYLE")
            .ok()
            .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(true);

        let cfg = Self {
            backend,
            fs_root: PathBuf::from(fs_root),
            s3_endpoint,
            s3_bucket,
            s3_region,
            s3_access_key_id,
            s3_secret_access_key,
            s3_force_path_style,
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<(), StorageError> {
        match self.backend {
            StorageBackendKind::Fs => {
                if self.fs_root.as_os_str().is_empty() {
                    return Err(StorageError::InvalidConfig(
                        "ADJNITE_STORAGE_FS_ROOT must not be empty".into(),
                    ));
                }
            }
            StorageBackendKind::S3 => {
                for (name, value) in [
                    (
                        "ADJNITE_S3_ENDPOINT/ADJNITE_MINIO_ENDPOINT",
                        &self.s3_endpoint,
                    ),
                    ("ADJNITE_S3_BUCKET/ADJNITE_MINIO_BUCKET", &self.s3_bucket),
                    (
                        "ADJNITE_S3_ACCESS_KEY_ID/ADJNITE_MINIO_ROOT_USER",
                        &self.s3_access_key_id,
                    ),
                    (
                        "ADJNITE_S3_SECRET_ACCESS_KEY/ADJNITE_MINIO_ROOT_PASSWORD",
                        &self.s3_secret_access_key,
                    ),
                ] {
                    if value.trim().is_empty() {
                        return Err(StorageError::InvalidConfig(format!(
                            "{name} is required when ADJNITE_STORAGE_BACKEND=s3"
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("invalid storage config: {0}")]
    InvalidConfig(String),
    #[error("object not found: {0}")]
    NotFound(String),
    #[error("storage io error: {0}")]
    Io(String),
    #[error("storage backend error: {0}")]
    Backend(String),
}

pub type StorageResult<T> = Result<T, StorageError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    pub key: String,
    pub bytes: Bytes,
}

#[async_trait]
pub trait ObjectStorage: Send + Sync {
    fn kind(&self) -> StorageBackendKind;
    async fn put(&self, key: &str, bytes: Bytes) -> StorageResult<()>;
    async fn get(&self, key: &str) -> StorageResult<Bytes>;
    async fn delete(&self, key: &str) -> StorageResult<()>;
    async fn exists(&self, key: &str) -> StorageResult<bool>;
    async fn list_prefix(&self, prefix: &str) -> StorageResult<Vec<String>>;
}

#[derive(Clone)]
pub struct FsStorage {
    root: PathBuf,
    store: Arc<LocalFileSystem>,
}

impl FsStorage {
    pub fn new(root: impl AsRef<Path>) -> StorageResult<Self> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(&root).map_err(|e| StorageError::Io(e.to_string()))?;
        let store = LocalFileSystem::new_with_prefix(&root)
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(Self {
            root,
            store: Arc::new(store),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[async_trait]
impl ObjectStorage for FsStorage {
    fn kind(&self) -> StorageBackendKind {
        StorageBackendKind::Fs
    }

    async fn put(&self, key: &str, bytes: Bytes) -> StorageResult<()> {
        let path = ObjectPath::from(key);
        self.store
            .put(&path, PutPayload::from_bytes(bytes))
            .await
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(())
    }

    async fn get(&self, key: &str) -> StorageResult<Bytes> {
        let path = ObjectPath::from(key);
        let result = self
            .store
            .get(&path)
            .await
            .map_err(|e| map_not_found(key, e))?;
        let bytes = result
            .bytes()
            .await
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(bytes)
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        let path = ObjectPath::from(key);
        match self.store.delete(&path).await {
            Ok(()) => Ok(()),
            Err(object_store::Error::NotFound { .. }) => Ok(()), // idempotent delete
            Err(e) => Err(StorageError::Backend(e.to_string())),
        }
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        let path = ObjectPath::from(key);
        match self.store.head(&path).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(e) => Err(StorageError::Backend(e.to_string())),
        }
    }

    async fn list_prefix(&self, prefix: &str) -> StorageResult<Vec<String>> {
        let prefix_path = ObjectPath::from(prefix);
        let mut out = Vec::new();
        let mut stream = self.store.list(Some(&prefix_path));
        while let Some(item) = stream.next().await {
            let meta = item.map_err(|e| StorageError::Backend(e.to_string()))?;
            out.push(meta.location.to_string());
        }
        out.sort();
        Ok(out)
    }
}

#[derive(Clone)]
pub struct S3Storage {
    store: Arc<dyn ObjectStore>,
    bucket: String,
}

impl S3Storage {
    pub fn from_config(cfg: &StorageConfig) -> StorageResult<Self> {
        cfg.validate()?;
        let mut builder = AmazonS3Builder::new()
            .with_endpoint(&cfg.s3_endpoint)
            .with_bucket_name(&cfg.s3_bucket)
            .with_region(&cfg.s3_region)
            .with_access_key_id(&cfg.s3_access_key_id)
            .with_secret_access_key(&cfg.s3_secret_access_key)
            .with_allow_http(cfg.s3_endpoint.starts_with("http://"));

        // MinIO/local S3-compatible endpoints generally need path-style.
        if cfg.s3_force_path_style {
            builder = builder.with_virtual_hosted_style_request(false);
        }

        let store = builder
            .build()
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(Self {
            store: Arc::new(store),
            bucket: cfg.s3_bucket.clone(),
        })
    }

    pub fn bucket(&self) -> &str {
        &self.bucket
    }
}

#[async_trait]
impl ObjectStorage for S3Storage {
    fn kind(&self) -> StorageBackendKind {
        StorageBackendKind::S3
    }

    async fn put(&self, key: &str, bytes: Bytes) -> StorageResult<()> {
        let path = ObjectPath::from(key);
        self.store
            .put(&path, PutPayload::from_bytes(bytes))
            .await
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(())
    }

    async fn get(&self, key: &str) -> StorageResult<Bytes> {
        let path = ObjectPath::from(key);
        let result = self
            .store
            .get(&path)
            .await
            .map_err(|e| map_not_found(key, e))?;
        let bytes = result
            .bytes()
            .await
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(bytes)
    }

    async fn delete(&self, key: &str) -> StorageResult<()> {
        let path = ObjectPath::from(key);
        match self.store.delete(&path).await {
            Ok(()) => Ok(()),
            Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(e) => Err(StorageError::Backend(e.to_string())),
        }
    }

    async fn exists(&self, key: &str) -> StorageResult<bool> {
        let path = ObjectPath::from(key);
        match self.store.head(&path).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(e) => Err(StorageError::Backend(e.to_string())),
        }
    }

    async fn list_prefix(&self, prefix: &str) -> StorageResult<Vec<String>> {
        let prefix_path = ObjectPath::from(prefix);
        let mut out = Vec::new();
        let mut stream = self.store.list(Some(&prefix_path));
        while let Some(item) = stream.next().await {
            let meta = item.map_err(|e| StorageError::Backend(e.to_string()))?;
            out.push(meta.location.to_string());
        }
        out.sort();
        Ok(out)
    }
}

fn map_not_found(key: &str, err: object_store::Error) -> StorageError {
    match err {
        object_store::Error::NotFound { .. } => StorageError::NotFound(key.to_string()),
        other => StorageError::Backend(other.to_string()),
    }
}

pub async fn build_storage(cfg: &StorageConfig) -> StorageResult<Arc<dyn ObjectStorage>> {
    match cfg.backend {
        StorageBackendKind::Fs => Ok(Arc::new(FsStorage::new(&cfg.fs_root)?)),
        StorageBackendKind::S3 => Ok(Arc::new(S3Storage::from_config(cfg)?)),
    }
}

#[cfg(test)]
mod tests;

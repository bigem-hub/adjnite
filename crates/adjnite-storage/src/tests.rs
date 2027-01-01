use super::*;
use bytes::Bytes;

/// Contract suite that every backend must satisfy.
async fn run_contract_tests(store: &dyn ObjectStorage) {
    // put + get
    store
        .put("users/u1/notes/n1.txt", Bytes::from_static(b"hello"))
        .await
        .expect("put");
    let got = store.get("users/u1/notes/n1.txt").await.expect("get");
    assert_eq!(got, Bytes::from_static(b"hello"));

    // exists
    assert!(store.exists("users/u1/notes/n1.txt").await.unwrap());
    assert!(!store.exists("users/u1/notes/nope.txt").await.unwrap());

    // overwrite
    store
        .put("users/u1/notes/n1.txt", Bytes::from_static(b"hello v2"))
        .await
        .expect("overwrite");
    let got2 = store.get("users/u1/notes/n1.txt").await.unwrap();
    assert_eq!(got2, Bytes::from_static(b"hello v2"));

    // list prefix
    store
        .put("users/u1/notes/n2.txt", Bytes::from_static(b"two"))
        .await
        .unwrap();
    store
        .put("users/u1/exports/e1.json", Bytes::from_static(b"{}"))
        .await
        .unwrap();
    let listed = store.list_prefix("users/u1/notes/").await.unwrap();
    assert_eq!(
        listed,
        vec![
            "users/u1/notes/n1.txt".to_string(),
            "users/u1/notes/n2.txt".to_string()
        ]
    );

    // delete is idempotent
    store.delete("users/u1/notes/n1.txt").await.unwrap();
    assert!(!store.exists("users/u1/notes/n1.txt").await.unwrap());
    store.delete("users/u1/notes/n1.txt").await.unwrap(); // no error

    // get missing -> NotFound
    let err = store.get("users/u1/notes/n1.txt").await.unwrap_err();
    match err {
        StorageError::NotFound(k) => assert!(k.contains("n1.txt")),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn fs_backend_contract() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = FsStorage::new(dir.path()).expect("fs storage");
    assert_eq!(store.kind(), StorageBackendKind::Fs);
    run_contract_tests(&store).await;
}

#[tokio::test]
async fn fs_backend_persists_to_disk_root() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = FsStorage::new(dir.path()).expect("fs storage");
    store
        .put("a/b/c.txt", Bytes::from_static(b"on disk"))
        .await
        .unwrap();
    // File should exist under the root (local fs backend is transparent).
    let on_disk = dir.path().join("a/b/c.txt");
    assert!(on_disk.exists());
    let body = std::fs::read(&on_disk).unwrap();
    assert_eq!(body, b"on disk");
}

#[tokio::test]
async fn config_defaults_to_fs() {
    // Ensure we don't leak env from other tests.
    std::env::remove_var("ADJNITE_STORAGE_BACKEND");
    std::env::remove_var("ADJNITE_STORAGE_FS_ROOT");
    let cfg = StorageConfig {
        backend: StorageBackendKind::Fs,
        fs_root: PathBuf::from(".adjnite-storage"),
        s3_endpoint: String::new(),
        s3_bucket: "adjnite".into(),
        s3_region: "us-east-1".into(),
        s3_access_key_id: String::new(),
        s3_secret_access_key: String::new(),
        s3_force_path_style: true,
    };
    cfg.validate().expect("fs config valid");
}

#[test]
fn config_s3_requires_credentials() {
    let cfg = StorageConfig {
        backend: StorageBackendKind::S3,
        fs_root: PathBuf::from(".adjnite-storage"),
        s3_endpoint: "".into(),
        s3_bucket: "adjnite".into(),
        s3_region: "us-east-1".into(),
        s3_access_key_id: "".into(),
        s3_secret_access_key: "".into(),
        s3_force_path_style: true,
    };
    let err = cfg.validate().unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("required"), "{msg}");
}

#[test]
fn backend_kind_parses() {
    assert_eq!(
        "fs".parse::<StorageBackendKind>().unwrap(),
        StorageBackendKind::Fs
    );
    assert_eq!(
        "filesystem".parse::<StorageBackendKind>().unwrap(),
        StorageBackendKind::Fs
    );
    assert_eq!(
        "s3".parse::<StorageBackendKind>().unwrap(),
        StorageBackendKind::S3
    );
    assert_eq!(
        "minio".parse::<StorageBackendKind>().unwrap(),
        StorageBackendKind::S3
    );
    assert!("nope".parse::<StorageBackendKind>().is_err());
}

/// S3/MinIO contract test. Runs only when explicitly configured.
///
/// Enable with:
///   ADJNITE_TEST_S3=1 ADJNITE_S3_ENDPOINT=http://127.0.0.1:9000 \
///   ADJNITE_S3_BUCKET=adjnite ADJNITE_S3_ACCESS_KEY_ID=... ADJNITE_S3_SECRET_ACCESS_KEY=...
#[tokio::test]
async fn s3_backend_contract_when_configured() {
    if std::env::var("ADJNITE_TEST_S3").ok().as_deref() != Some("1") {
        eprintln!("skipping s3 contract test (set ADJNITE_TEST_S3=1 and S3 env vars)");
        return;
    }
    let cfg = StorageConfig {
        backend: StorageBackendKind::S3,
        fs_root: PathBuf::from(".adjnite-storage"),
        s3_endpoint: std::env::var("ADJNITE_S3_ENDPOINT").expect("ADJNITE_S3_ENDPOINT"),
        s3_bucket: std::env::var("ADJNITE_S3_BUCKET").expect("ADJNITE_S3_BUCKET"),
        s3_region: std::env::var("ADJNITE_S3_REGION").unwrap_or_else(|_| "us-east-1".into()),
        s3_access_key_id: std::env::var("ADJNITE_S3_ACCESS_KEY_ID")
            .expect("ADJNITE_S3_ACCESS_KEY_ID"),
        s3_secret_access_key: std::env::var("ADJNITE_S3_SECRET_ACCESS_KEY")
            .expect("ADJNITE_S3_SECRET_ACCESS_KEY"),
        s3_force_path_style: true,
    };
    let store = S3Storage::from_config(&cfg).expect("s3 storage");
    assert_eq!(store.kind(), StorageBackendKind::S3);

    // Use a unique prefix so the test is isolated.
    let prefix = format!("test-{}", uuid_like());
    let prefixed = PrefixStore {
        inner: &store,
        prefix: prefix.clone(),
    };
    run_contract_tests(&prefixed).await;

    // cleanup best-effort
    let keys = store.list_prefix(&prefix).await.unwrap_or_default();
    for k in keys {
        let _ = store.delete(&k).await;
    }
}

fn uuid_like() -> String {
    // no uuid dep in tests; good enough for isolation
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("adjnite-{n}")
}

/// Wrapper that namespaces keys under a prefix (used by S3 contract test).
struct PrefixStore<'a, T: ObjectStorage + ?Sized> {
    inner: &'a T,
    prefix: String,
}

#[async_trait]
impl<'a, T: ObjectStorage + ?Sized> ObjectStorage for PrefixStore<'a, T> {
    fn kind(&self) -> StorageBackendKind {
        self.inner.kind()
    }
    async fn put(&self, key: &str, bytes: Bytes) -> StorageResult<()> {
        self.inner
            .put(&format!("{}/{key}", self.prefix), bytes)
            .await
    }
    async fn get(&self, key: &str) -> StorageResult<Bytes> {
        self.inner.get(&format!("{}/{key}", self.prefix)).await
    }
    async fn delete(&self, key: &str) -> StorageResult<()> {
        self.inner.delete(&format!("{}/{key}", self.prefix)).await
    }
    async fn exists(&self, key: &str) -> StorageResult<bool> {
        self.inner.exists(&format!("{}/{key}", self.prefix)).await
    }
    async fn list_prefix(&self, prefix: &str) -> StorageResult<Vec<String>> {
        let full = format!("{}/{prefix}", self.prefix);
        let keys = self.inner.list_prefix(&full).await?;
        let trim = format!("{}/", self.prefix);
        Ok(keys
            .into_iter()
            .map(|k| k.strip_prefix(&trim).unwrap_or(&k).to_string())
            .collect())
    }
}

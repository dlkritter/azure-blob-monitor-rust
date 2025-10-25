// src/azure.rs
use anyhow::Result;
use std::path::PathBuf;

pub struct BlobInfo {
    pub name: String,
    pub size: u64,
}

pub struct BlobClient {
    // Hold whatever client types the Azure SDK crate uses. Fill in after checking docs.
    // e.g. inner: azure_storage_blobs::Client ...
}

impl BlobClient {
    pub async fn new(account: &str, conn_str_or_sas: &str) -> Result<Self> {
        // TODO: instantiate SDK client with connection string or SAS
        // Example pseudo:
        // let client = azure_storage_blobs::prelude::Client::new(account, conn_str_or_sas)?;
        // return Ok(Self { inner: client });
        unimplemented!("Wire this to the azure SDK crate - check crate docs for exact constructor.");
    }

    pub async fn list_blobs(&self, container: &str) -> Result<Vec<BlobInfo>> {
        // TODO: list blobs and return their names and sizes.
        // Use the SDK's list_blob method and map metadata to BlobInfo.
        unimplemented!();
    }

    pub async fn download_blob_to_temp(&self, container: &str, blob_name: &str) -> PathBuf {
    // create the file and return its path
    let temp_file_path = std::env::temp_dir().join(blob_name);
    // ... write data ...
    temp_file_path
    }

    pub async fn upload_file(&self, container: &str, target_name: &str, file_path: &std::path::Path) -> Result<()> {
        // read file bytes and call SDK upload API
        unimplemented!();
    }
}

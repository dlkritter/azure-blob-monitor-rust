// src/main.rs
use dotenv::dotenv;
use std::env;
use std::time::Duration;
use tokio::time::sleep;
use anyhow::Result;

mod azure;
mod convert;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let account = env::var("AZURE_STORAGE_ACCOUNT")?;
    let conn = env::var("AZURE_STORAGE_CONNECTION_STRING")
        .or_else(|_| env::var("AZURE_STORAGE_SAS"))?;
    let container = env::var("AZURE_BLOB_CONTAINER").unwrap_or_else(|_| "mycontainer".into());
    let interval: u64 = env::var("CHECK_INTERVAL_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(300);

    let client = azure::BlobClient::new(&account, &conn).await?;

    loop {
        println!("Listing blobs in container: {}", container);
        let blobs = client.list_blobs(&container).await?;
        for blob in blobs {
            println!("  - {} ({} bytes)", blob.name, blob.size);

            if blob.size >= 1_000_000_000 {
                println!("    -> large blob detected, processing: {}", blob.name);
                // download to a temp file
                let local_path = client.download_blob_to_temp(&container, &blob.name).await;
                // convert
                let parquet_path = convert::csv_to_parquet(&local_path).await?;
                // upload
                let target_name = format!("{}_parquet.parquet", blob.name);
                client.upload_file(&container, &target_name, &parquet_path).await?;
                println!("    -> uploaded {}", target_name);
                // cleanup local files if desired
            }
        }
        println!("Sleeping {} seconds...", interval);
        sleep(Duration::from_secs(interval)).await;
    }
}

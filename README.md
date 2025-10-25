# azure-blob-monitor-rs

Rust service that monitors an Azure Blob container and converts large CSV files (>1GB) to Parquet.

## Features
- Lists blobs and checks sizes
- Downloads blobs > 1 GB, converts CSV→Parquet, uploads result with `_parquet.parquet` suffix
- Configured via environment variables

## Quickstart
1. clone repo
2. install converter
   - `cargo install parquet --features=cli` (for parquet-fromcsv)
3. set `.env`:
   AZURE_STORAGE_ACCOUNT=...
   AZURE_STORAGE_CONNECTION_STRING=...
   AZURE_BLOB_CONTAINER=mycontainer
4. `cargo run --release`

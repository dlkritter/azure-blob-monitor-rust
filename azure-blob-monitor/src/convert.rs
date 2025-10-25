// src/convert.rs
use anyhow::Result;
use std::path::{Path, PathBuf};
use tokio::process::Command;
use uuid::Uuid;

pub async fn csv_to_parquet(csv_path: &Path) -> Result<PathBuf> {
    // Option A: use a CLI tool (parquet-fromcsv, cc2p, or custom)
    // Ensure the binary is installed on the machine or bundle it in CI/release instructions.
    let out = csv_path.with_extension("parquet");
    // Example: call `parquet-fromcsv input.csv output.parquet` (check CLI args per tool)
    let status = Command::new("parquet-fromcsv")
        .arg(csv_path)
        .arg(&out)
        .status()
        .await?;
    if !status.success() {
        anyhow::bail!("parquet converter failed");
    }
    Ok(out)
}

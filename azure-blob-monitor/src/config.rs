use std::env;
use anyhow::{Result, Context};

/// Holds all configuration values for the Blob Monitor.
#[derive(Debug, Clone)]
pub struct Config {
    pub account: String,
    pub connection: String,
    pub container: String,
    pub check_interval_secs: u64,
}

impl Config {
    /// Reads from environment variables, providing defaults where appropriate.
    pub fn from_env() -> Result<Self> {
        // Load from .env if using dotenv in main.rs
        let account = env::var("AZURE_STORAGE_ACCOUNT")
            .context("Missing AZURE_STORAGE_ACCOUNT")?;

        // Try both connection string and SAS
        let connection = env::var("AZURE_STORAGE_CONNECTION_STRING")
            .or_else(|_| env::var("AZURE_STORAGE_SAS"))
            .context("Missing both AZURE_STORAGE_CONNECTION_STRING and AZURE_STORAGE_SAS")?;

        let container = env::var("AZURE_BLOB_CONTAINER")
            .unwrap_or_else(|_| "mycontainer".to_string());

        let check_interval_secs = env::var("CHECK_INTERVAL_SECS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(300);

        Ok(Self {
            account,
            connection,
            container,
            check_interval_secs,
        })
    }

    /// Prints the loaded configuration (masking secrets).
    pub fn debug_print(&self) {
        println!("--- Configuration ---");
        println!("Account: {}", self.account);
        println!("Container: {}", self.container);
        println!("Interval: {} sec", self.check_interval_secs);

        // Don't print full connection string for security.
        let masked = if self.connection.len() > 8 {
            format!("{}****", &self.connection[..8])
        } else {
            "****".to_string()
        };
        println!("Connection: {}", masked);
        println!("---------------------");
    }
}

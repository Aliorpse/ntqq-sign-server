mod config;
mod server;
mod signer;
mod version;

use std::env;

use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::signer::Signer;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    if let Err(e) = run().await {
        tracing::error!("{e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), String> {
    let config_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "config.toml".to_string());
    let cfg = Config::load(&config_path)?;
    let signer = Signer::spawn(cfg.wrapper.path).await?;
    server::serve(cfg.server, signer)
        .await
        .map_err(|e| format!("server error: {e}"))
}

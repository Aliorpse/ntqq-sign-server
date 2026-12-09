use std::env;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub wrapper: WrapperConfig,
    pub server: ServerConfig,
}

#[derive(Deserialize)]
pub struct WrapperConfig {
    pub path: PathBuf,
}

#[derive(Deserialize)]
pub struct ServerConfig {
    pub addr: SocketAddr,
    #[serde(default)]
    pub root: String,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("failed to read config {}: {e}", path.display()))?;
        let mut cfg: Self = toml::from_str(&raw)
            .map_err(|e| format!("failed to parse config {}: {e}", path.display()))?;

        cfg.wrapper.path = expand_tilde(&cfg.wrapper.path)?;
        let root = cfg.server.root.trim().trim_matches('/');
        cfg.server.root = if root.is_empty() {
            "/".to_string()
        } else {
            format!("/{root}")
        };

        Ok(cfg)
    }
}

fn expand_tilde(path: &Path) -> Result<PathBuf, String> {
    if let Ok(rest) = path.strip_prefix("~") {
        let home = env::var_os("HOME")
            .ok_or_else(|| "cannot expand '~': HOME environment variable is not set".to_string())?;
        Ok(PathBuf::from(home).join(rest))
    } else {
        Ok(path.to_path_buf())
    }
}

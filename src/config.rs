//! Minimal Twig configuration.
//!
//! The spec's config examples are TOML (the dependency note mentions YAML, but
//! every example in the body is TOML, so TOML wins). We keep it deliberately
//! small: a single `root` for now. Host-specific config is intentionally
//! omitted until it does something real.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::layout::Layout;

/// The on-disk configuration.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Config {
    /// The layout root, e.g. `~/git`. `None` means use the default.
    pub root: Option<String>,
}

impl Config {
    /// Load configuration from the default location, returning defaults if the
    /// file is absent.
    pub fn load() -> Result<Config> {
        match Self::path() {
            Some(path) if path.exists() => {
                let text = std::fs::read_to_string(&path)?;
                Ok(toml::from_str(&text)?)
            }
            _ => Ok(Config::default()),
        }
    }

    /// The config file path (`<config_dir>/twig/config.toml`).
    pub fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("twig").join("config.toml"))
    }

    /// Resolve the effective root, honouring precedence:
    /// `--root` > `$TWIG_ROOT` > config `root` > default (`~/git`).
    pub fn resolve_root(&self, cli_root: Option<&str>) -> String {
        if let Some(root) = cli_root {
            return root.to_string();
        }
        if let Ok(env_root) = std::env::var("TWIG_ROOT") {
            if !env_root.trim().is_empty() {
                return env_root;
            }
        }
        self.root
            .clone()
            .unwrap_or_else(|| Layout::DEFAULT_ROOT.to_string())
    }
}

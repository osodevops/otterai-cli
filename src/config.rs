use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{OtterError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConfigFile {
    #[serde(default)]
    pub default: DefaultConfig,
    #[serde(default)]
    pub output: OutputConfig,
    #[serde(default)]
    pub watch: WatchConfig,
    #[serde(default)]
    pub network: NetworkConfig,
    #[serde(default)]
    pub profiles: HashMap<String, ProfileConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DefaultConfig {
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_true")]
    pub color: bool,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: default_format(),
            color: true,
            page_size: default_page_size(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchConfig {
    #[serde(default = "default_interval")]
    pub interval: u64,
    #[serde(default)]
    pub on_new_exec: String,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            interval: default_interval(),
            on_new_exec: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    #[serde(default = "default_timeout")]
    pub timeout: u64,
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    #[serde(default = "default_backoff_base")]
    pub retry_backoff_base: u64,
    #[serde(default = "default_user_agent", skip_serializing)]
    pub user_agent: String,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            timeout: default_timeout(),
            max_retries: default_max_retries(),
            retry_backoff_base: default_backoff_base(),
            user_agent: default_user_agent(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileConfig {
    pub email: Option<String>,
}

fn default_format() -> String {
    "auto".to_string()
}
fn default_true() -> bool {
    true
}
fn default_page_size() -> u64 {
    25
}
fn default_interval() -> u64 {
    60
}
fn default_timeout() -> u64 {
    30
}
fn default_max_retries() -> u32 {
    3
}
fn default_backoff_base() -> u64 {
    2
}
fn default_user_agent() -> String {
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string()
}

pub fn default_config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| OtterError::ConfigError("Cannot determine config directory".into()))?;
    Ok(dir.join("ottercli").join("config.toml"))
}

pub fn load_config(path: Option<&str>) -> Result<ConfigFile> {
    let config_path = match path {
        Some(p) => PathBuf::from(p),
        None => default_config_path()?,
    };

    if !config_path.exists() {
        return Ok(ConfigFile::default());
    }

    let content = fs::read_to_string(&config_path).map_err(|e| {
        OtterError::ConfigError(format!(
            "Failed to read config at {}: {e}",
            config_path.display()
        ))
    })?;

    toml::from_str(&content)
        .map_err(|e| OtterError::ConfigError(format!("Invalid config TOML: {e}")))
}

pub fn save_config(config: &ConfigFile, path: Option<&str>) -> Result<()> {
    let config_path = match path {
        Some(p) => PathBuf::from(p),
        None => default_config_path()?,
    };

    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| OtterError::ConfigError(format!("Failed to create config dir: {e}")))?;
    }

    let content = toml::to_string_pretty(config)
        .map_err(|e| OtterError::ConfigError(format!("Failed to serialize config: {e}")))?;

    fs::write(&config_path, &content).map_err(|e| {
        OtterError::ConfigError(format!(
            "Failed to write config to {}: {e}",
            config_path.display()
        ))
    })?;

    // Set file permissions to 0600 on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o600);
        fs::set_permissions(&config_path, perms).ok();
    }

    Ok(())
}

pub fn resolve_email(
    cli_email: Option<&str>,
    profile: &str,
    config: &ConfigFile,
) -> Option<String> {
    // 1. CLI flag
    if let Some(e) = cli_email {
        return Some(e.to_string());
    }
    // 2. Environment variable
    if let Ok(e) = std::env::var("OTTER_EMAIL") {
        return Some(e);
    }
    // 3. Profile in config
    if let Some(p) = config.profiles.get(profile) {
        if let Some(ref e) = p.email {
            return Some(e.clone());
        }
    }
    // 4. Default in config
    config.default.email.clone()
}

pub fn resolve_password(cli_password: Option<&str>) -> Option<String> {
    // 1. CLI flag
    if let Some(p) = cli_password {
        return Some(p.to_string());
    }
    // 2. Environment variable
    if let Ok(p) = std::env::var("OTTER_PASSWORD") {
        return Some(p);
    }
    None
}

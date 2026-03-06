use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::error::{OtterError, Result};

/// Cookies and metadata persisted between CLI invocations
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SavedSession {
    pub email: String,
    pub user_id: String,
    pub csrf_token: String,
    pub cookies: HashMap<String, String>,
}

fn session_path() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| OtterError::ConfigError("Cannot determine config directory".into()))?;
    Ok(dir.join("ottercli").join("session.json"))
}

pub fn save(session: &SavedSession) -> Result<()> {
    let path = session_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| OtterError::ConfigError(format!("Cannot create config dir: {e}")))?;
    }
    let json = serde_json::to_string_pretty(session)
        .map_err(|e| OtterError::ConfigError(format!("Cannot serialize session: {e}")))?;
    fs::write(&path, &json)
        .map_err(|e| OtterError::ConfigError(format!("Cannot write session file: {e}")))?;

    // Restrict permissions on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).ok();
    }

    Ok(())
}

pub fn load() -> Result<SavedSession> {
    let path = session_path()?;
    let json = fs::read_to_string(&path)
        .map_err(|e| OtterError::ConfigError(format!("Cannot read session file: {e}")))?;
    serde_json::from_str(&json)
        .map_err(|e| OtterError::ConfigError(format!("Invalid session file: {e}")))
}

pub fn clear() -> Result<()> {
    let path = session_path()?;
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|e| OtterError::ConfigError(format!("Cannot remove session file: {e}")))?;
    }
    Ok(())
}

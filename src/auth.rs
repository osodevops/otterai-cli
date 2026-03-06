use crate::error::{OtterError, Result};

const SERVICE_NAME: &str = "ottercli";

pub fn store_password(email: &str, password: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, email)
        .map_err(|e| OtterError::KeyringError(format!("Failed to create keyring entry: {e}")))?;
    // Delete existing entry first to avoid "already exists" error on macOS Keychain
    entry.delete_credential().ok();
    entry
        .set_password(password)
        .map_err(|e| OtterError::KeyringError(format!("Failed to store password: {e}")))?;
    Ok(())
}

pub fn get_password(email: &str) -> Result<String> {
    let entry = keyring::Entry::new(SERVICE_NAME, email)
        .map_err(|e| OtterError::KeyringError(format!("Failed to create keyring entry: {e}")))?;
    entry
        .get_password()
        .map_err(|e| OtterError::KeyringError(format!("Failed to retrieve password: {e}")))
}

pub fn delete_password(email: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, email)
        .map_err(|e| OtterError::KeyringError(format!("Failed to create keyring entry: {e}")))?;
    entry
        .delete_credential()
        .map_err(|e| OtterError::KeyringError(format!("Failed to delete password: {e}")))?;
    Ok(())
}

/// Store session data (CSRF token, user ID) as JSON in the keyring
pub fn store_session(email: &str, session_json: &str) -> Result<()> {
    let key = format!("{email}:session");
    let entry = keyring::Entry::new(SERVICE_NAME, &key)
        .map_err(|e| OtterError::KeyringError(format!("Failed to create keyring entry: {e}")))?;
    entry.delete_credential().ok();
    entry
        .set_password(session_json)
        .map_err(|e| OtterError::KeyringError(format!("Failed to store session: {e}")))?;
    Ok(())
}

pub fn get_session(email: &str) -> Result<String> {
    let key = format!("{email}:session");
    let entry = keyring::Entry::new(SERVICE_NAME, &key)
        .map_err(|e| OtterError::KeyringError(format!("Failed to create keyring entry: {e}")))?;
    entry
        .get_password()
        .map_err(|e| OtterError::KeyringError(format!("Failed to retrieve session: {e}")))
}

pub fn delete_session(email: &str) -> Result<()> {
    let key = format!("{email}:session");
    let entry = keyring::Entry::new(SERVICE_NAME, &key)
        .map_err(|e| OtterError::KeyringError(format!("Failed to create keyring entry: {e}")))?;
    entry.delete_credential().ok(); // Ignore errors on delete
    Ok(())
}

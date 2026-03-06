use crate::error::Result;

use super::client::OtterClient;
use super::endpoints;

/// Login and return the user profile JSON
pub async fn login(client: &OtterClient, email: &str, password: &str) -> Result<serde_json::Value> {
    client.login(email, password).await
}

/// Get current user profile
pub async fn whoami(client: &OtterClient) -> Result<serde_json::Value> {
    client.get::<serde_json::Value>(endpoints::USER, &[]).await
}

/// Check if the current session is valid by calling the user endpoint
pub async fn check_session(client: &OtterClient) -> Result<bool> {
    match whoami(client).await {
        Ok(_) => Ok(true),
        Err(crate::error::OtterError::SessionExpired) => Ok(false),
        Err(crate::error::OtterError::AuthError(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

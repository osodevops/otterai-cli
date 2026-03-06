use crate::error::Result;

use super::client::OtterClient;
use super::endpoints;

pub async fn get_notification_settings(client: &OtterClient) -> Result<serde_json::Value> {
    client
        .get::<serde_json::Value>(endpoints::NOTIFICATION_SETTINGS, &[])
        .await
}

use crate::error::Result;

use super::client::OtterClient;
use super::endpoints;

pub async fn list_speakers(client: &OtterClient) -> Result<serde_json::Value> {
    client
        .get::<serde_json::Value>(endpoints::SPEAKERS, &[])
        .await
}

pub async fn create_speaker(client: &OtterClient, name: &str) -> Result<serde_json::Value> {
    client
        .post_form::<serde_json::Value>(endpoints::CREATE_SPEAKER, &[("speaker_name", name)])
        .await
}

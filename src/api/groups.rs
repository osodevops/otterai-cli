use crate::error::Result;

use super::client::OtterClient;
use super::endpoints;

pub async fn list_groups(client: &OtterClient) -> Result<serde_json::Value> {
    client
        .get::<serde_json::Value>(endpoints::LIST_GROUPS, &[])
        .await
}

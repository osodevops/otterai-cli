use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Speaker {
    #[serde(alias = "speaker_id")]
    pub speaker_id: Option<String>,
    #[serde(alias = "id")]
    pub id: Option<String>,
    pub name: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

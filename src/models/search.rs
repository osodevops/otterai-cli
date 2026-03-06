use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub speech_id: Option<String>,
    pub title: Option<String>,
    #[serde(default)]
    pub matches: Vec<SearchMatch>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchMatch {
    pub text: Option<String>,
    pub speaker: Option<String>,
    pub timestamp: Option<f64>,
    pub context: Option<String>,
}

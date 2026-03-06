use serde::{Deserialize, Serialize};

use super::speaker::Speaker;
use super::user::User;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Speech {
    #[serde(alias = "speech_id")]
    pub speech_id: Option<String>,
    pub otid: Option<String>,
    pub title: Option<String>,
    #[serde(alias = "created_at")]
    pub created_at: Option<i64>,
    #[serde(alias = "start_time")]
    pub start_time: Option<i64>,
    #[serde(alias = "end_time")]
    pub end_time: Option<i64>,
    #[serde(alias = "modified_time")]
    pub modified_time: Option<i64>,
    pub duration: Option<u64>,
    pub summary: Option<String>,
    pub folder: Option<String>,
    #[serde(default)]
    pub deleted: bool,
    #[serde(alias = "process_finished", default)]
    pub process_finished: bool,
    #[serde(alias = "upload_finished", default)]
    pub upload_finished: bool,
    #[serde(alias = "live_status")]
    pub live_status: Option<String>,
    #[serde(alias = "public_share_url")]
    pub public_share_url: Option<String>,
    #[serde(alias = "download_url")]
    pub download_url: Option<String>,
    pub owner: Option<User>,
    #[serde(default)]
    pub speakers: Vec<Speaker>,
    #[serde(alias = "word_clouds", default)]
    pub word_clouds: Vec<String>,
    #[serde(alias = "shared_with", default)]
    pub shared_with: Vec<String>,
    #[serde(alias = "shared_groups", default)]
    pub shared_groups: Vec<String>,
    #[serde(default)]
    pub can_edit: bool,
    #[serde(default)]
    pub can_comment: bool,
    #[serde(alias = "is_read", default)]
    pub is_read: bool,
    pub transcript: Option<Transcript>,
    pub action_items: Option<Vec<ActionItem>>,
    pub ai_summary: Option<AiSummary>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcript {
    #[serde(default)]
    pub paragraphs: Vec<TranscriptParagraph>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptParagraph {
    pub speaker: Option<Speaker>,
    pub text: String,
    #[serde(alias = "start_time")]
    pub start_time: Option<f64>,
    #[serde(alias = "end_time")]
    pub end_time: Option<f64>,
    #[serde(default)]
    pub words: Vec<TranscriptWord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptWord {
    pub text: String,
    #[serde(alias = "start_time")]
    pub start_time: Option<f64>,
    #[serde(alias = "end_time")]
    pub end_time: Option<f64>,
    pub confidence: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionItem {
    pub id: Option<String>,
    pub text: String,
    pub assignee: Option<String>,
    #[serde(default)]
    pub completed: bool,
    #[serde(alias = "source_timestamp")]
    pub source_timestamp: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSummary {
    pub text: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

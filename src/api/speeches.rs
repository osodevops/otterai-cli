use crate::error::Result;

use super::client::OtterClient;
use super::endpoints;

/// List speeches with optional filters
pub async fn list_speeches(
    client: &OtterClient,
    folder: Option<&str>,
    page_size: u64,
    source: Option<&str>,
) -> Result<serde_json::Value> {
    let mut params: Vec<(&str, String)> = vec![("page_size", page_size.to_string())];

    if let Some(f) = folder {
        params.push(("folder", f.to_string()));
    } else {
        params.push(("folder", "0".to_string()));
    }
    if let Some(s) = source {
        params.push(("source", s.to_string()));
    } else {
        params.push(("source", "owned".to_string()));
    }

    client
        .get::<serde_json::Value>(endpoints::SPEECHES, &params)
        .await
}

/// Get a single speech by otid
pub async fn get_speech(client: &OtterClient, speech_id: &str) -> Result<serde_json::Value> {
    client
        .get::<serde_json::Value>(endpoints::SPEECH, &[("otid", speech_id.to_string())])
        .await
}

/// Search transcripts using advanced_search
pub async fn search(
    client: &OtterClient,
    query: &str,
    speech_id: Option<&str>,
    limit: Option<u64>,
) -> Result<serde_json::Value> {
    let mut params: Vec<(&str, String)> = vec![("query", query.to_string())];

    if let Some(sid) = speech_id {
        params.push(("otid", sid.to_string()));
    }
    let size = limit.unwrap_or(500);
    params.push(("size", size.to_string()));

    client
        .get::<serde_json::Value>(endpoints::ADVANCED_SEARCH, &params)
        .await
}

/// Delete a speech (move to trash)
pub async fn delete_speech(client: &OtterClient, speech_id: &str) -> Result<serde_json::Value> {
    client
        .post_form::<serde_json::Value>(endpoints::MOVE_TO_TRASH, &[("otid", speech_id)])
        .await
}

/// Get upload parameters for S3
pub async fn get_upload_params(client: &OtterClient) -> Result<serde_json::Value> {
    client
        .get::<serde_json::Value>(endpoints::SPEECH_UPLOAD_PARAMS, &[])
        .await
}

/// Finalise upload after S3 transfer.
/// Matches gmchad API: finish_speech_upload?bucket=X&key=Y&language=en&country=us&userid=Z
pub async fn finish_upload(
    client: &OtterClient,
    bucket: &str,
    key: &str,
    language: &str,
    country: &str,
) -> Result<serde_json::Value> {
    let params: Vec<(&str, String)> = vec![
        ("bucket", bucket.to_string()),
        ("key", key.to_string()),
        ("language", language.to_string()),
        ("country", country.to_string()),
        ("appid", "otter_web".to_string()),
    ];

    client
        .get::<serde_json::Value>(endpoints::FINISH_SPEECH_UPLOAD, &params)
        .await
}

/// Download/export a speech — returns raw file bytes.
/// Matches gmchad API: POST bulk_export with data={"formats": fmt, "speech_otid_list": [id]}
pub async fn bulk_export(
    client: &OtterClient,
    speech_id: &str,
    format: &str,
) -> Result<bytes::Bytes> {
    client
        .post_bytes(
            endpoints::BULK_EXPORT,
            &[
                ("formats", format),
                ("speech_otid_list", &format!("[\"{speech_id}\"]")),
            ],
        )
        .await
}

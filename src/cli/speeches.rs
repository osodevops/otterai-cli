use clap::Subcommand;
use std::time::Instant;

use crate::api::{self, OtterClient};
use crate::error::{OtterError, Result};
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum SpeechesCommand {
    /// List speeches/transcripts
    List {
        /// Filter by folder ID
        #[arg(long)]
        folder: Option<String>,
        /// Number of results per page
        #[arg(long, default_value = "25")]
        page_size: u64,
        /// Source filter: owned, shared, or all
        #[arg(long)]
        source: Option<String>,
        /// Only show speeches after this date (ISO 8601)
        #[arg(long)]
        after: Option<String>,
        /// Only show speeches before this date (ISO 8601)
        #[arg(long)]
        before: Option<String>,
        /// Maximum number of results
        #[arg(long)]
        limit: Option<u64>,
    },
    /// Get a single speech by ID
    Get {
        /// Speech ID (otid)
        speech_id: String,
        /// Show only the transcript
        #[arg(long)]
        transcript: bool,
        /// Show only the AI summary
        #[arg(long)]
        summary: bool,
        /// Show only action items
        #[arg(long)]
        action_items: bool,
        /// Show only speaker breakdown
        #[arg(long)]
        speakers: bool,
        /// Show only word cloud / keywords
        #[arg(long)]
        word_cloud: bool,
    },
    /// Search across transcripts
    Search {
        /// Search query
        query: String,
        /// Limit search to a specific speech
        #[arg(long)]
        speech_id: Option<String>,
        /// Maximum number of results
        #[arg(long)]
        limit: Option<u64>,
    },
    /// Upload an audio file for transcription
    Upload {
        /// Path to audio file
        file: String,
        /// MIME content type
        #[arg(long)]
        content_type: Option<String>,
        /// Language code (default: en)
        #[arg(long, default_value = "en")]
        language: String,
    },
    /// Download a speech in the specified format
    Download {
        /// Speech ID (otid)
        speech_id: String,
        /// Download format: txt, pdf, docx, srt, mp3
        #[arg(long, default_value = "txt")]
        format: String,
        /// Output file path
        #[arg(long)]
        output: Option<String>,
    },
    /// Delete a speech (move to trash)
    Delete {
        /// Speech ID (otid)
        speech_id: String,
        /// Skip confirmation prompt
        #[arg(long)]
        confirm: bool,
    },
}

pub async fn run(cmd: SpeechesCommand, client: &OtterClient, format: OutputFormat) -> Result<()> {
    match cmd {
        SpeechesCommand::List {
            folder,
            page_size,
            source,
            after,
            before,
            limit,
        } => {
            list(
                client, folder, page_size, source, after, before, limit, format,
            )
            .await
        }
        SpeechesCommand::Get {
            speech_id,
            transcript,
            summary,
            action_items,
            speakers,
            word_cloud,
        } => {
            get(
                client,
                &speech_id,
                transcript,
                summary,
                action_items,
                speakers,
                word_cloud,
                format,
            )
            .await
        }
        SpeechesCommand::Search {
            query,
            speech_id,
            limit,
        } => search(client, &query, speech_id, limit, format).await,
        SpeechesCommand::Upload {
            file,
            content_type,
            language,
        } => upload(client, &file, content_type, &language, format).await,
        SpeechesCommand::Download {
            speech_id,
            format: dl_format,
            output,
        } => download(client, &speech_id, &dl_format, output, format).await,
        SpeechesCommand::Delete { speech_id, confirm } => {
            delete(client, &speech_id, confirm, format).await
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn list(
    client: &OtterClient,
    folder: Option<String>,
    page_size: u64,
    source: Option<String>,
    after: Option<String>,
    before: Option<String>,
    limit: Option<u64>,
    format: OutputFormat,
) -> Result<()> {
    let start = Instant::now();
    let mut result =
        api::speeches::list_speeches(client, folder.as_deref(), page_size, source.as_deref())
            .await?;

    // Client-side date filtering (API doesn't support date params natively)
    if after.is_some() || before.is_some() || limit.is_some() {
        if let Some(speeches) = result.get_mut("speeches").and_then(|v| v.as_array_mut()) {
            // Filter by date
            if let Some(ref after_str) = after {
                if let Ok(after_ts) = chrono::NaiveDate::parse_from_str(after_str, "%Y-%m-%d") {
                    let after_epoch = after_ts.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
                    speeches.retain(|s| {
                        s.get("created_at")
                            .and_then(|v| v.as_i64())
                            .is_none_or(|ts| ts >= after_epoch)
                    });
                }
            }
            if let Some(ref before_str) = before {
                if let Ok(before_ts) = chrono::NaiveDate::parse_from_str(before_str, "%Y-%m-%d") {
                    let before_epoch = before_ts
                        .and_hms_opt(23, 59, 59)
                        .unwrap()
                        .and_utc()
                        .timestamp();
                    speeches.retain(|s| {
                        s.get("created_at")
                            .and_then(|v| v.as_i64())
                            .is_none_or(|ts| ts <= before_epoch)
                    });
                }
            }
            // Apply limit
            if let Some(max) = limit {
                speeches.truncate(max as usize);
            }
        }
    }

    output::print_success(format, &result, start);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn get(
    client: &OtterClient,
    speech_id: &str,
    transcript: bool,
    summary: bool,
    action_items: bool,
    speakers: bool,
    word_cloud: bool,
    format: OutputFormat,
) -> Result<()> {
    let start = Instant::now();
    let result = api::speeches::get_speech(client, speech_id).await?;

    // Extract sub-section if requested
    let output_data = if transcript {
        result
            .get("transcript")
            .or_else(|| result.get("transcripts"))
            .cloned()
            .unwrap_or(serde_json::Value::Null)
    } else if summary {
        result
            .get("ai_summary")
            .or_else(|| result.get("summary"))
            .cloned()
            .unwrap_or(serde_json::Value::Null)
    } else if action_items {
        result
            .get("action_items")
            .cloned()
            .unwrap_or(serde_json::Value::Array(vec![]))
    } else if speakers {
        result
            .get("speakers")
            .cloned()
            .unwrap_or(serde_json::Value::Array(vec![]))
    } else if word_cloud {
        result
            .get("word_clouds")
            .or_else(|| result.get("word_cloud"))
            .cloned()
            .unwrap_or(serde_json::Value::Array(vec![]))
    } else {
        result
    };

    output::print_success(format, &output_data, start);
    Ok(())
}

async fn search(
    client: &OtterClient,
    query: &str,
    speech_id: Option<String>,
    limit: Option<u64>,
    format: OutputFormat,
) -> Result<()> {
    let start = Instant::now();
    let result = api::speeches::search(client, query, speech_id.as_deref(), limit).await?;
    output::print_success(format, &result, start);
    Ok(())
}

async fn upload(
    client: &OtterClient,
    file_path: &str,
    content_type: Option<String>,
    language: &str,
    format: OutputFormat,
) -> Result<()> {
    use indicatif::{ProgressBar, ProgressStyle};
    use std::path::Path;

    let start = Instant::now();
    let path = Path::new(file_path);

    if !path.exists() {
        return Err(OtterError::InvalidInput(format!(
            "File not found: {file_path}"
        )));
    }

    std::fs::metadata(path)
        .map_err(|e| OtterError::InvalidInput(format!("Cannot read file: {e}")))?;

    let mime = content_type
        .as_deref()
        .map(|s| s.to_string())
        .unwrap_or_else(|| mime_from_extension(path).to_string());

    let pb = ProgressBar::new(3);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("=> "),
    );

    // Step 1: Get S3 upload params
    pb.set_message("Getting upload params...");
    let params = api::speeches::get_upload_params(client).await?;
    pb.inc(1);

    // The response has a "data" field containing S3 form fields
    let s3_params = params
        .get("data")
        .cloned()
        .unwrap_or_else(|| params.clone());

    let s3_params_obj = s3_params.as_object().ok_or_else(|| OtterError::ApiError {
        status: 0,
        message: "Upload params response is not an object".to_string(),
    })?;

    // Step 2: Upload file to S3
    pb.set_message("Uploading to S3...");

    let s3_url = s3_params_obj
        .get("form_action")
        .and_then(|v| v.as_str())
        .unwrap_or("https://s3.us-west-2.amazonaws.com/speech-upload-prod");

    let file_bytes = tokio::fs::read(path)
        .await
        .map_err(|e| OtterError::InvalidInput(format!("Cannot read file: {e}")))?;

    // Build multipart form from S3 params (exclude form_action, stringify success_action_status)
    let mut form = reqwest::multipart::Form::new();
    for (k, v) in s3_params_obj {
        if k == "form_action" {
            continue;
        }
        let value_str = if k == "success_action_status" {
            v.to_string().trim_matches('"').to_string()
        } else if let Some(s) = v.as_str() {
            s.to_string()
        } else {
            v.to_string()
        };
        form = form.text(k.clone(), value_str);
    }

    // Add the file as the last part
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("upload")
        .to_string();

    let file_part = reqwest::multipart::Part::bytes(file_bytes)
        .file_name(file_name)
        .mime_str(&mime)
        .map_err(|e| OtterError::InvalidInput(format!("Invalid MIME type: {e}")))?;

    form = form.part("file", file_part);

    let s3_resp = client
        .http
        .post(s3_url)
        .multipart(form)
        .send()
        .await
        .map_err(OtterError::NetworkError)?;

    let s3_status = s3_resp.status();
    if !s3_status.is_success() && s3_status.as_u16() != 201 {
        let body = s3_resp.text().await.unwrap_or_default();
        return Err(OtterError::ApiError {
            status: s3_status.as_u16(),
            message: format!("S3 upload failed: {body}"),
        });
    }

    // Parse S3 XML response for bucket and key
    let s3_body = s3_resp.text().await.unwrap_or_default();
    let bucket = extract_xml_tag(&s3_body, "Bucket").unwrap_or_else(|| "speech-upload-prod".into());
    let key = extract_xml_tag(&s3_body, "Key").ok_or_else(|| OtterError::ApiError {
        status: 0,
        message: "S3 response missing Key element".to_string(),
    })?;

    pb.inc(1);

    // Step 3: Finalise upload
    pb.set_message("Finalising...");
    let result = api::speeches::finish_upload(client, &bucket, &key, language, "us").await?;
    pb.inc(1);
    pb.finish_with_message("Upload complete");

    output::print_success(format, &result, start);
    Ok(())
}

/// Detect MIME type from file extension
fn mime_from_extension(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .as_deref()
    {
        Some("mp3") => "audio/mpeg",
        Some("mp4" | "m4v") => "video/mp4",
        Some("m4a") => "audio/mp4",
        Some("wav") => "audio/wav",
        Some("ogg" | "oga") => "audio/ogg",
        Some("flac") => "audio/flac",
        Some("webm") => "video/webm",
        Some("aac") => "audio/aac",
        Some("wma") => "audio/x-ms-wma",
        _ => "audio/mpeg",
    }
}

/// Simple XML tag extractor (avoids adding an XML parsing dependency)
fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].to_string())
}

async fn download(
    client: &OtterClient,
    speech_id: &str,
    dl_format: &str,
    output_path: Option<String>,
    format: OutputFormat,
) -> Result<()> {
    let start = Instant::now();

    // bulk_export returns raw file bytes
    let bytes = api::speeches::bulk_export(client, speech_id, dl_format).await?;

    if let Some(ref path) = output_path {
        // Ensure parent directory exists
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await.map_err(|e| {
                    OtterError::InvalidInput(format!("Cannot create directory: {e}"))
                })?;
            }
        }
        tokio::fs::write(path, &bytes)
            .await
            .map_err(|e| OtterError::InvalidInput(format!("Cannot write file: {e}")))?;
        let msg = serde_json::json!({
            "message": "Downloaded successfully",
            "path": path,
            "size": bytes.len(),
            "format": dl_format,
        });
        output::print_success(format, &msg, start);
    } else {
        // Write raw bytes to stdout
        use std::io::Write;
        std::io::stdout()
            .write_all(&bytes)
            .map_err(|e| OtterError::InvalidInput(format!("Write error: {e}")))?;
    }

    Ok(())
}

async fn delete(
    client: &OtterClient,
    speech_id: &str,
    confirm: bool,
    format: OutputFormat,
) -> Result<()> {
    if !confirm {
        if !atty::is(atty::Stream::Stdin) {
            return Err(OtterError::InvalidInput(
                "Use --confirm to delete in non-interactive mode".into(),
            ));
        }
        eprint!("Delete speech {speech_id}? [y/N] ");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).ok();
        if !input.trim().eq_ignore_ascii_case("y") {
            eprintln!("Aborted");
            return Ok(());
        }
    }

    let start = Instant::now();
    let result = api::speeches::delete_speech(client, speech_id).await?;
    output::print_success(format, &result, start);
    Ok(())
}

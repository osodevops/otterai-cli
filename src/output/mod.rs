pub mod json;
pub mod plain;
pub mod table;

use crate::error::OtterError;
use crate::models::common::{Envelope, Meta};
use serde::Serialize;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Human,
    Plain,
}

impl OutputFormat {
    pub fn detect(flag: Option<&str>) -> Self {
        match flag {
            Some("json") => Self::Json,
            Some("human") | Some("table") => Self::Human,
            Some("plain") | Some("text") => Self::Plain,
            _ => {
                if atty::is(atty::Stream::Stdout) {
                    Self::Human
                } else {
                    Self::Json
                }
            }
        }
    }
}

/// Print a successful result in the chosen format
pub fn print_success<T: Serialize>(format: OutputFormat, data: &T, start: Instant) {
    let meta = Meta::new().with_duration(start.elapsed().as_millis() as u64);
    match format {
        OutputFormat::Json => {
            let envelope = Envelope::success(data, meta);
            json::print(&envelope);
        }
        OutputFormat::Human | OutputFormat::Plain => {
            // For human/plain, just pretty-print the data as JSON for now.
            // Specific commands override this with table formatting.
            let output = serde_json::to_string_pretty(data).unwrap_or_default();
            println!("{output}");
        }
    }
}

/// Print an error in the chosen format
pub fn print_error(format: OutputFormat, err: &OtterError) {
    let meta = Meta::new();
    match format {
        OutputFormat::Json => {
            let envelope = Envelope::<()>::error(err.error_code(), err.to_string(), meta);
            json::print(&envelope);
        }
        OutputFormat::Human | OutputFormat::Plain => {
            eprintln!("Error: {err}");
        }
    }
}

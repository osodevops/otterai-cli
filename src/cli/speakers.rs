use clap::Subcommand;
use std::time::Instant;

use crate::api::{self, OtterClient};
use crate::error::Result;
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum SpeakersCommand {
    /// List all speakers
    List,
    /// Create a new speaker
    Create {
        /// Speaker name
        name: String,
    },
}

pub async fn run(cmd: SpeakersCommand, client: &OtterClient, format: OutputFormat) -> Result<()> {
    match cmd {
        SpeakersCommand::List => {
            let start = Instant::now();
            let result = api::speakers::list_speakers(client).await?;
            output::print_success(format, &result, start);
            Ok(())
        }
        SpeakersCommand::Create { name } => {
            let start = Instant::now();
            let result = api::speakers::create_speaker(client, &name).await?;
            output::print_success(format, &result, start);
            Ok(())
        }
    }
}

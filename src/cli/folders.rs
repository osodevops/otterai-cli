use clap::Subcommand;
use std::time::Instant;

use crate::api::{self, OtterClient};
use crate::error::Result;
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum FoldersCommand {
    /// List all folders
    List,
}

pub async fn run(cmd: FoldersCommand, client: &OtterClient, format: OutputFormat) -> Result<()> {
    match cmd {
        FoldersCommand::List => {
            let start = Instant::now();
            let result = api::folders::list_folders(client).await?;
            output::print_success(format, &result, start);
            Ok(())
        }
    }
}

use clap::Subcommand;
use std::time::Instant;

use crate::api::{self, OtterClient};
use crate::error::Result;
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum GroupsCommand {
    /// List all groups
    List,
}

pub async fn run(cmd: GroupsCommand, client: &OtterClient, format: OutputFormat) -> Result<()> {
    match cmd {
        GroupsCommand::List => {
            let start = Instant::now();
            let result = api::groups::list_groups(client).await?;
            output::print_success(format, &result, start);
            Ok(())
        }
    }
}

use clap::Subcommand;
use std::time::Instant;

use crate::api::{self, OtterClient};
use crate::error::Result;
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum NotificationsCommand {
    /// Get notification settings
    Get,
}

pub async fn run(
    cmd: NotificationsCommand,
    client: &OtterClient,
    format: OutputFormat,
) -> Result<()> {
    match cmd {
        NotificationsCommand::Get => {
            let start = Instant::now();
            let result = api::notifications::get_notification_settings(client).await?;
            output::print_success(format, &result, start);
            Ok(())
        }
    }
}

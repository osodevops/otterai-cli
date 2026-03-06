pub mod auth;
pub mod config_cmd;
pub mod folders;
pub mod groups;
pub mod notifications;
pub mod speakers;
pub mod speeches;

use clap::{Parser, Subcommand};

use crate::api::OtterClient;
use crate::config::ConfigFile;
use crate::error::Result;
use crate::output::OutputFormat;

#[derive(Debug, Parser)]
#[command(
    name = "ottercli",
    version,
    about = "Otter.ai CLI — agent-first meeting transcript management"
)]
pub struct Cli {
    /// Output format: json, human, plain (auto-detected from TTY)
    #[arg(short, long, global = true)]
    pub output: Option<String>,

    /// Suppress non-essential output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Increase verbosity (-v, -vv, -vvv)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Disable ANSI color codes
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Path to config file
    #[arg(long, global = true)]
    pub config: Option<String>,

    /// Named credential profile
    #[arg(long, global = true, default_value = "default")]
    pub profile: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Authentication commands
    Auth {
        #[command(subcommand)]
        command: auth::AuthCommand,
    },
    /// Speech/transcript operations
    Speeches {
        #[command(subcommand)]
        command: speeches::SpeechesCommand,
    },
    /// Speaker management
    Speakers {
        #[command(subcommand)]
        command: speakers::SpeakersCommand,
    },
    /// Folder management
    Folders {
        #[command(subcommand)]
        command: folders::FoldersCommand,
    },
    /// Group management
    Groups {
        #[command(subcommand)]
        command: groups::GroupsCommand,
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
    /// Notification settings
    Notifications {
        #[command(subcommand)]
        command: notifications::NotificationsCommand,
    },
    /// Configuration management
    Config {
        #[command(subcommand)]
        command: config_cmd::ConfigCommand,
    },
    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        shell: clap_complete::Shell,
    },
}

pub async fn run(cli: Cli, client: &OtterClient, config: &ConfigFile) -> Result<()> {
    let format = OutputFormat::detect(cli.output.as_deref());

    match cli.command {
        Commands::Auth { command } => {
            auth::run(command, client, config, &cli.profile, format).await
        }
        Commands::Speeches { command } => speeches::run(command, client, format).await,
        Commands::Speakers { command } => speakers::run(command, client, format).await,
        Commands::Folders { command } => folders::run(command, client, format).await,
        Commands::Groups { command } => groups::run(command, client, format).await,
        Commands::Search {
            query,
            speech_id,
            limit,
        } => {
            let start = std::time::Instant::now();
            let result =
                crate::api::speeches::search(client, &query, speech_id.as_deref(), limit).await?;
            crate::output::print_success(format, &result, start);
            Ok(())
        }
        Commands::Notifications { command } => notifications::run(command, client, format).await,
        Commands::Config { command } => {
            config_cmd::run(command, config, cli.config.as_deref(), format).await
        }
        Commands::Completions { shell } => {
            use clap::CommandFactory;
            clap_complete::generate(
                shell,
                &mut Cli::command(),
                "ottercli",
                &mut std::io::stdout(),
            );
            Ok(())
        }
    }
}

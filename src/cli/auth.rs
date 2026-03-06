use clap::Subcommand;
use std::time::Instant;

use crate::api::{self, OtterClient};
use crate::config::{self, ConfigFile};
use crate::error::{OtterError, Result};
use crate::output::{self, OutputFormat};

#[derive(Debug, Subcommand)]
pub enum AuthCommand {
    /// Authenticate with Otter.ai
    Login {
        /// Email address
        #[arg(long, env = "OTTER_EMAIL")]
        email: Option<String>,
        /// Password
        #[arg(long, env = "OTTER_PASSWORD")]
        password: Option<String>,
    },
    /// Clear stored credentials
    Logout,
    /// Show current user info
    Whoami,
    /// Check if session is valid (exit code 0 = valid, 1 = invalid)
    Status,
    /// Force session refresh
    Refresh,
}

pub async fn run(
    cmd: AuthCommand,
    client: &OtterClient,
    config: &ConfigFile,
    profile: &str,
    format: OutputFormat,
) -> Result<()> {
    match cmd {
        AuthCommand::Login { email, password } => {
            login(client, config, profile, email, password, format).await
        }
        AuthCommand::Logout => logout(format).await,
        AuthCommand::Whoami => whoami(client, format).await,
        AuthCommand::Status => status(client, format).await,
        AuthCommand::Refresh => refresh(client, config, profile, format).await,
    }
}

async fn login(
    client: &OtterClient,
    config: &ConfigFile,
    profile: &str,
    email_flag: Option<String>,
    password_flag: Option<String>,
    format: OutputFormat,
) -> Result<()> {
    let start = Instant::now();

    let email = config::resolve_email(email_flag.as_deref(), profile, config).ok_or_else(|| {
        OtterError::InvalidInput("Email is required. Use --email or set OTTER_EMAIL".into())
    })?;

    let password = config::resolve_password(password_flag.as_deref()).ok_or_else(|| {
        OtterError::InvalidInput(
            "Password is required. Use --password or set OTTER_PASSWORD".into(),
        )
    })?;

    let result = api::auth::login(client, &email, &password).await?;

    // Persist email in config so subsequent commands know who is logged in
    let mut updated_config = config.clone();
    if profile == "default" {
        updated_config.default.email = Some(email.clone());
    } else {
        updated_config
            .profiles
            .entry(profile.to_string())
            .or_default()
            .email = Some(email.clone());
    }
    if let Err(e) = config::save_config(&updated_config, None) {
        tracing::warn!("Could not save email to config: {e}");
    }

    // Session cookies are already persisted by client.login()

    let summary = summarise_user(&result);
    output::print_success(format, &summary, start);
    Ok(())
}

async fn logout(format: OutputFormat) -> Result<()> {
    let start = Instant::now();
    crate::session::clear().ok();
    let msg = serde_json::json!({ "message": "Logged out successfully" });
    output::print_success(format, &msg, start);
    Ok(())
}

async fn whoami(client: &OtterClient, format: OutputFormat) -> Result<()> {
    let start = Instant::now();
    let result = api::auth::whoami(client).await?;
    let summary = summarise_user(&result);
    output::print_success(format, &summary, start);
    Ok(())
}

async fn status(client: &OtterClient, format: OutputFormat) -> Result<()> {
    let start = Instant::now();
    let valid = api::auth::check_session(client).await?;

    if valid {
        let msg = serde_json::json!({ "authenticated": true });
        output::print_success(format, &msg, start);
        Ok(())
    } else {
        let msg = serde_json::json!({ "authenticated": false });
        output::print_success(format, &msg, start);
        std::process::exit(1);
    }
}

async fn refresh(
    client: &OtterClient,
    config: &ConfigFile,
    profile: &str,
    format: OutputFormat,
) -> Result<()> {
    let start = Instant::now();

    let email = config::resolve_email(None, profile, config)
        .ok_or_else(|| OtterError::AuthError("No email configured".into()))?;

    let password = config::resolve_password(None).ok_or_else(|| {
        OtterError::AuthError("Password required. Set OTTER_PASSWORD env var".into())
    })?;

    let result = api::auth::login(client, &email, &password).await?;
    let summary = summarise_user(&result);
    output::print_success(format, &summary, start);
    Ok(())
}

/// Extract only the useful fields from a raw Otter.ai user/login response
fn summarise_user(raw: &serde_json::Value) -> serde_json::Value {
    let user = raw.get("user");

    let mut summary = serde_json::Map::new();

    // userid — top-level or nested
    if let Some(uid) = raw.get("userid").or_else(|| user.and_then(|u| u.get("id"))) {
        summary.insert("userid".into(), uid.clone());
    }

    // email
    if let Some(v) = raw
        .get("email")
        .or_else(|| user.and_then(|u| u.get("email")))
    {
        summary.insert("email".into(), v.clone());
    }

    // name
    if let Some(u) = user {
        if let Some(first) = u.get("first_name").and_then(|v| v.as_str()) {
            let last = u
                .get("last_name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let name = format!("{first} {last}").trim().to_string();
            if !name.is_empty() {
                summary.insert("name".into(), serde_json::Value::String(name));
            }
        }
    }

    // workspace
    if let Some(ws) = user.and_then(|u| u.get("workspace")) {
        let mut ws_summary = serde_json::Map::new();
        for key in ["name", "id", "otid"] {
            if let Some(v) = ws.get(key) {
                ws_summary.insert(key.into(), v.clone());
            }
        }
        if !ws_summary.is_empty() {
            summary.insert("workspace".into(), serde_json::Value::Object(ws_summary));
        }
    }

    // subscription plan
    if let Some(sub) = raw.get("subscription") {
        if let Some(plan) = sub.get("plan_name").or_else(|| sub.get("type")) {
            summary.insert("plan".into(), plan.clone());
        }
    }

    summary.insert(
        "message".into(),
        serde_json::Value::String("Authenticated successfully".into()),
    );

    serde_json::Value::Object(summary)
}

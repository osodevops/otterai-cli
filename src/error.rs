use std::process;

#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum OtterError {
    #[error("Authentication failed: {0}")]
    AuthError(String),

    #[error("Session expired")]
    SessionExpired,

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Rate limited, retry after {retry_after}s")]
    RateLimited { retry_after: u64 },

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("API error ({status}): {message}")]
    ApiError { status: u16, message: String },

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("WebSocket error: {0}")]
    WebSocketError(String),

    #[error("Config error: {0}")]
    ConfigError(String),

    #[error("Keyring error: {0}")]
    KeyringError(String),

    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

#[allow(dead_code)]
impl OtterError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::AuthError(_) | Self::SessionExpired => 2,
            Self::NotFound(_) => 3,
            Self::RateLimited { .. } => 4,
            Self::NetworkError(_) => 5,
            Self::InvalidInput(_) => 6,
            _ => 1,
        }
    }

    pub fn error_code(&self) -> &'static str {
        match self {
            Self::AuthError(_) => "AUTH_FAILED",
            Self::SessionExpired => "AUTH_EXPIRED",
            Self::NotFound(_) => "NOT_FOUND",
            Self::RateLimited { .. } => "RATE_LIMITED",
            Self::NetworkError(_) => "NETWORK_ERROR",
            Self::ApiError { .. } => "API_ERROR",
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::WebSocketError(_) => "WEBSOCKET_ERROR",
            Self::ConfigError(_) => "CONFIG_ERROR",
            Self::KeyringError(_) => "KEYRING_ERROR",
            Self::Other(_) => "UNKNOWN",
        }
    }

    pub fn exit(self) -> ! {
        let code = self.exit_code();
        tracing::error!("{}", self);
        process::exit(code);
    }
}

pub type Result<T> = std::result::Result<T, OtterError>;

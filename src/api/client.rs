use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{COOKIE, ORIGIN, REFERER, USER_AGENT};
use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use tokio::sync::RwLock;

use crate::config::NetworkConfig;
use crate::error::{OtterError, Result};
use crate::session::SavedSession;

use super::endpoints;

/// Session state persisted across requests
#[derive(Debug, Clone, Default)]
pub struct SessionState {
    pub email: Option<String>,
    pub password: Option<String>,
    pub csrf_token: Option<String>,
    pub user_id: Option<String>,
    pub cookies: HashMap<String, String>,
    pub authenticated: bool,
}

/// The core API client wrapping reqwest with cookie jar, CSRF handling, and retry logic.
#[derive(Debug, Clone)]
pub struct OtterClient {
    pub http: Client,
    pub session: Arc<RwLock<SessionState>>,
    pub network: NetworkConfig,
}

#[allow(dead_code)]
impl OtterClient {
    pub fn new(network: &NetworkConfig) -> Result<Self> {
        // No default headers — we attach all headers per-request in attach_session()
        // to avoid conflicts between default and per-request headers
        let http = Client::builder()
            .timeout(Duration::from_secs(network.timeout))
            .build()
            .map_err(OtterError::NetworkError)?;

        Ok(Self {
            http,
            session: Arc::new(RwLock::new(SessionState::default())),
            network: network.clone(),
        })
    }

    /// Restore session from saved session file (no re-login needed)
    pub async fn restore_session(&self) -> bool {
        let saved = match crate::session::load() {
            Ok(s) => s,
            Err(_) => return false,
        };

        let mut session = self.session.write().await;
        session.email = Some(saved.email);
        session.user_id = Some(saved.user_id);
        session.csrf_token = Some(saved.csrf_token);
        session.cookies = saved.cookies;
        session.authenticated = true;
        tracing::debug!("Session restored from file");
        true
    }

    /// Persist session cookies and metadata to file
    async fn persist_session(&self) {
        let session = self.session.read().await;
        if let (Some(ref email), Some(ref user_id), Some(ref csrf)) =
            (&session.email, &session.user_id, &session.csrf_token)
        {
            let saved = SavedSession {
                email: email.clone(),
                user_id: user_id.clone(),
                csrf_token: csrf.clone(),
                cookies: session.cookies.clone(),
            };
            if let Err(e) = crate::session::save(&saved) {
                tracing::warn!("Could not persist session: {e}");
            }
        }
    }

    /// Build a Cookie header string from stored cookies
    async fn cookie_header(&self) -> Option<String> {
        let session = self.session.read().await;
        if session.cookies.is_empty() {
            return None;
        }
        let pairs: Vec<String> = session
            .cookies
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        Some(pairs.join("; "))
    }

    /// Perform login with HTTP Basic Auth + username query param (matching gmchad API)
    pub async fn login(&self, email: &str, password: &str) -> Result<serde_json::Value> {
        let url = endpoints::url(endpoints::LOGIN);
        tracing::debug!("Authenticating...");

        let resp = self
            .http
            .get(&url)
            .header(USER_AGENT, &self.network.user_agent)
            .header(REFERER, "https://otter.ai/")
            .header(ORIGIN, "https://otter.ai")
            .query(&[("username", email)])
            .basic_auth(email, Some(password))
            .send()
            .await
            .map_err(OtterError::NetworkError)?;

        let status = resp.status();
        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            return Err(OtterError::AuthError(
                "Invalid email or password".to_string(),
            ));
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(OtterError::ApiError {
                status: status.as_u16(),
                message: body,
            });
        }

        // Extract cookies from Set-Cookie headers (not using reqwest cookie jar)
        let mut cookies = HashMap::new();
        for value in resp.headers().get_all("set-cookie") {
            if let Ok(s) = value.to_str() {
                // Parse "name=value; ..." format
                if let Some(pair) = s.split(';').next() {
                    if let Some((name, val)) = pair.split_once('=') {
                        let name = name.trim().to_string();
                        let val = val.trim().to_string();
                        tracing::debug!("Login cookie: {name}={val}");
                        cookies.insert(name, val);
                    }
                }
            }
        }

        let body: serde_json::Value = resp.json().await.map_err(|e| OtterError::ApiError {
            status: 200,
            message: format!("Failed to parse login response: {e}"),
        })?;

        // Update session state
        {
            let mut session = self.session.write().await;
            session.email = Some(email.to_string());
            session.password = Some(password.to_string());
            session.csrf_token = cookies.get("csrftoken").cloned();
            session.cookies = cookies;
            session.authenticated = true;

            // Extract user_id from response (can be string or number)
            if let Some(uid) = body.get("userid").and_then(|v| v.as_str()) {
                session.user_id = Some(uid.to_string());
            } else if let Some(uid) = body.get("userid").and_then(|v| v.as_u64()) {
                session.user_id = Some(uid.to_string());
            } else if let Some(uid) = body.get("userid").and_then(|v| v.as_i64()) {
                session.user_id = Some(uid.to_string());
            }
        }

        // Persist session to file for future invocations
        self.persist_session().await;

        tracing::info!("Login successful");
        Ok(body)
    }

    /// Attach all required headers to a request builder
    async fn attach_session(
        &self,
        mut req: reqwest::RequestBuilder,
    ) -> reqwest::RequestBuilder {
        // Standard headers
        req = req
            .header(USER_AGENT, &self.network.user_agent)
            .header(REFERER, "https://otter.ai/")
            .header(ORIGIN, "https://otter.ai");

        // Session headers
        let session = self.session.read().await;
        if let Some(ref csrf) = session.csrf_token {
            req = req.header("x-csrftoken", csrf);
        }
        if !session.cookies.is_empty() {
            let cookie_str: String = session
                .cookies
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("; ");
            req = req.header(COOKIE, &cookie_str);
        }
        req
    }

    /// GET request with retry, auto-refresh, and automatic userid injection
    pub async fn get<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        query: &[(&str, String)],
    ) -> Result<T> {
        let user_id = self.user_id().await;
        self.request_with_retry(|this| {
            let url = endpoints::url(endpoint);
            let mut req = this.http.get(&url).query(query);
            if let Some(ref uid) = user_id {
                req = req.query(&[("userid", uid)]);
            }
            req
        })
        .await
    }

    /// GET request to a full URL (not endpoint-relative)
    pub async fn get_url<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, String)],
    ) -> Result<T> {
        self.request_with_retry(|this| this.http.get(url).query(query))
            .await
    }

    /// POST request with CSRF token, userid, form body, retry, and auto-refresh
    pub async fn post_form<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        form: &[(&str, &str)],
    ) -> Result<T> {
        let user_id = self.user_id().await;
        self.request_with_retry(|this| {
            let url = endpoints::url(endpoint);
            let mut req = this.http.post(&url).form(form);
            if let Some(ref uid) = user_id {
                req = req.query(&[("userid", uid)]);
            }
            req
        })
        .await
    }

    /// POST request with CSRF token, userid, and JSON-serializable body
    pub async fn post_data<T: DeserializeOwned, B: serde::Serialize>(
        &self,
        endpoint: &str,
        body: &B,
    ) -> Result<T> {
        let user_id = self.user_id().await;
        self.request_with_retry(|this| {
            let url = endpoints::url(endpoint);
            let mut req = this.http.post(&url).form(body);
            if let Some(ref uid) = user_id {
                req = req.query(&[("userid", uid)]);
            }
            req
        })
        .await
    }

    /// POST that returns raw bytes instead of JSON (for bulk_export/download)
    pub async fn post_bytes(&self, endpoint: &str, form: &[(&str, &str)]) -> Result<bytes::Bytes> {
        let url = endpoints::url(endpoint);
        let user_id = self.user_id().await;

        let mut req = self.http.post(&url).form(form);
        if let Some(ref uid) = user_id {
            req = req.query(&[("userid", uid)]);
        }
        req = self.attach_session(req).await;

        let resp = req.send().await.map_err(OtterError::NetworkError)?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(OtterError::ApiError {
                status: status.as_u16(),
                message: body,
            });
        }
        resp.bytes().await.map_err(OtterError::NetworkError)
    }

    /// Internal: execute a request with retry + session refresh logic
    async fn request_with_retry<T, F>(&self, build_request: F) -> Result<T>
    where
        T: DeserializeOwned,
        F: Fn(&Self) -> reqwest::RequestBuilder,
    {
        let max_retries = self.network.max_retries;
        let backoff_base = self.network.retry_backoff_base;

        for attempt in 0..=max_retries {
            let req_builder = build_request(self);
            let req_builder = self.attach_session(req_builder).await;

            let resp = match req_builder.send().await {
                Ok(r) => r,
                Err(e) => {
                    if attempt < max_retries {
                        let delay = backoff_base.pow(attempt);
                        tracing::warn!(
                            "Request failed (attempt {}/{}), retrying in {delay}s: {e}",
                            attempt + 1,
                            max_retries + 1
                        );
                        tokio::time::sleep(Duration::from_secs(delay)).await;
                        continue;
                    }
                    return Err(OtterError::NetworkError(e));
                }
            };

            let status = resp.status();

            // Handle rate limiting
            if status == StatusCode::TOO_MANY_REQUESTS {
                let retry_after = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(60);

                if attempt < max_retries {
                    tracing::warn!("Rate limited, waiting {retry_after}s");
                    tokio::time::sleep(Duration::from_secs(retry_after)).await;
                    continue;
                }
                return Err(OtterError::RateLimited { retry_after });
            }

            // Handle auth errors — try re-login once
            if (status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN)
                && attempt == 0
            {
                tracing::warn!("Session expired, attempting re-login");
                if self.try_relogin().await {
                    continue;
                }
                return Err(OtterError::SessionExpired);
            }

            if status == StatusCode::NOT_FOUND {
                let body = resp.text().await.unwrap_or_default();
                return Err(OtterError::NotFound(body));
            }

            if !status.is_success() {
                let body = resp.text().await.unwrap_or_default();
                if status.is_server_error() && attempt < max_retries {
                    let delay = backoff_base.pow(attempt);
                    tracing::warn!(
                        "Server error {status} (attempt {}/{}), retrying in {delay}s",
                        attempt + 1,
                        max_retries + 1
                    );
                    tokio::time::sleep(Duration::from_secs(delay)).await;
                    continue;
                }
                return Err(OtterError::ApiError {
                    status: status.as_u16(),
                    message: body,
                });
            }

            // Success — parse response
            let body = resp.json::<T>().await.map_err(|e| {
                if e.is_decode() {
                    OtterError::ApiError {
                        status: 200,
                        message: format!("Failed to parse API response: {e}"),
                    }
                } else {
                    OtterError::NetworkError(e)
                }
            })?;
            return Ok(body);
        }

        Err(OtterError::ApiError {
            status: 0,
            message: "Max retries exceeded".to_string(),
        })
    }

    /// Attempt to re-login using stored credentials
    async fn try_relogin(&self) -> bool {
        let (email, password) = {
            let session = self.session.read().await;
            match (&session.email, &session.password) {
                (Some(e), Some(p)) => (e.clone(), p.clone()),
                _ => return false,
            }
        };

        match self.login(&email, &password).await {
            Ok(_) => {
                tracing::info!("Re-login successful");
                true
            }
            Err(e) => {
                tracing::error!("Re-login failed: {e}");
                false
            }
        }
    }

    /// Check if the client has an active session
    pub async fn is_authenticated(&self) -> bool {
        let session = self.session.read().await;
        session.authenticated
    }

    pub async fn user_id(&self) -> Option<String> {
        let session = self.session.read().await;
        session.user_id.clone()
    }
}

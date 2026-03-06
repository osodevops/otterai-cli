# OtterCLI

Rust CLI for Otter.ai — agent-first meeting transcript management.

## Build Commands

```bash
cargo build                          # Debug build
cargo build --release                # Release build
cargo check                          # Type check only
cargo test --lib --bins              # Unit tests
cargo test --features integration    # Integration tests (needs OTTER_EMAIL/OTTER_PASSWORD)
cargo fmt -- --check                 # Check formatting
cargo clippy --all-targets -- -D warnings  # Lint
```

## Architecture

Single-crate Rust binary. Key modules:

- `src/main.rs` — Entry point, tracing init, session restore, CLI dispatch
- `src/cli/` — Clap command definitions and handlers
  - `auth.rs` — login, logout, whoami, status, refresh
  - `speeches.rs` — list, get, search, upload, download, delete
  - `speakers.rs` — list, create
  - `folders.rs` — list
  - `groups.rs` — list
  - `notifications.rs` — get
  - `config_cmd.rs` — init, get, set, path
- `src/api/` — HTTP client and API endpoint wrappers
  - `client.rs` — OtterClient with manual cookie management, CSRF handling, retry/backoff, session auto-refresh
  - `endpoints.rs` — URL constants for all API endpoints
  - `auth.rs`, `speeches.rs`, `speakers.rs`, `folders.rs`, `groups.rs`, `notifications.rs`
- `src/models/` — Serde data models (Speech, Transcript, Speaker, etc.)
- `src/output/` — Output formatters (JSON envelope, human tables, plain text)
- `src/config.rs` — TOML config file management, credential resolution
- `src/session.rs` — File-based session persistence (cookies, CSRF token, user ID)
- `src/auth.rs` — Keyring credential storage (legacy, not actively used)
- `src/error.rs` — OtterError enum with exit codes

## Key Design Patterns

### Output Contract
All commands emit a JSON envelope: `{ "ok": bool, "data": ..., "meta": { "request_id", "timestamp", "duration_ms" } }`.
When stdout is a TTY, defaults to human-readable format. When piped, defaults to JSON.

### Exit Codes
0=success, 1=general, 2=auth, 3=not found, 4=rate limited, 5=network, 6=invalid input

### Credential Resolution
CLI flags > env vars (OTTER_EMAIL, OTTER_PASSWORD) > config file > interactive prompt

### Session Management
- Login saves cookies (csrftoken, sessionid, ot_uid, ot_pid) + user_id to a session file
- Subsequent commands load cookies from file — no re-login needed
- Session file: `~/.config/ottercli/session.json` (Linux) or `~/Library/Application Support/ottercli/session.json` (macOS)
- On 401/403, attempts re-login using stored credentials in session state
- Retry with exponential backoff on network/server errors

## API

Wraps unofficial Otter.ai endpoints at `https://otter.ai/forward/api/v1/`.

### Required Headers (all requests)
- `Origin: https://otter.ai` — **critical**, without this upload endpoints return misleading "app version outdated" errors
- `Referer: https://otter.ai/`
- `User-Agent` — must be a browser UA string, not a custom one
- `Cookie` — session cookies from login
- `x-csrftoken` — CSRF token from csrftoken cookie
- `userid` — injected as query parameter on all requests

### Important API Details
- Do NOT use reqwest `default_headers()` — set all headers explicitly per-request via `attach_session()`
- Do NOT use reqwest `cookie_store(true)` — manage cookies manually via session file
- `finish_speech_upload` requires `appid=otter_web` parameter
- `speech_upload_params` requires Origin header but NOT appid
- Login uses HTTP Basic Auth: `GET /login?username=email`
- `userid` is returned as integer, stored as string

### Upload Flow
1. `GET speech_upload_params?userid=X` — returns S3 pre-signed form fields
2. `POST` multipart form to S3 URL (from `form_action` in response)
3. Parse S3 XML response for `Bucket` and `Key`
4. `GET finish_speech_upload?bucket=X&key=Y&language=en&country=us&appid=otter_web&userid=Z`

## Environment Variables
- `OTTER_EMAIL` — Login email
- `OTTER_PASSWORD` — Login password
- `RUST_LOG` — Tracing filter level

## Config
- Config file: `~/.config/ottercli/config.toml` (Linux) or `~/Library/Application Support/ottercli/config.toml` (macOS)
- `user_agent` field uses `skip_serializing` to prevent stale values being baked into the config file
- `dirs::config_dir()` on macOS = `~/Library/Application Support/`, not `~/.config/`

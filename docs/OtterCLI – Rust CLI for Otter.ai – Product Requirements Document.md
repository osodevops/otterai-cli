# OtterCLI — Product Requirements Document

## Executive Summary

OtterCLI is a Rust-based command-line interface for the Otter.ai meeting transcription platform, designed specifically to be operated by both humans and AI agents. It wraps the unofficial Otter.ai API endpoints (base URL: `https://otter.ai/forward/api/v1/`) and extends them with agent-friendly features including structured JSON output, polling/watch modes, piped workflows, and MCP server capabilities. The tool addresses the significant gap left by Otter.ai's lack of a publicly accessible API for non-enterprise users while surpassing every existing unofficial wrapper in functionality, reliability, and agent-first design.[^1][^2][^3]

This PRD is written for consumption by an AI coding agent (e.g., Claude Code, Cursor, Codex). Every section is actionable and implementation-ready.

***

## Problem Statement

### Current Landscape

Otter.ai is a leading meeting transcription platform with 300+ features including real-time transcription, speaker identification, AI summaries, action items, and integrations with Zoom, Teams, and Google Meet. However, it has historically lacked a public API, forcing developers to rely on unofficial wrappers.[^4][^5][^2][^3]

### Existing Unofficial Wrappers

| Project | Language | Status | Key Limitations |
|---------|----------|--------|-----------------|
| `gmchad/otterai-api` | Python | 73 stars, unmaintained | No CLI, no live speech, no AI summaries, no action items, broken download endpoint[^1][^6] |
| `omerdn1/otter.ai-api` | Node.js | Older, unmaintained | Read-only, no upload/download, no search[^7] |
| `DarrenZal/otter-mcp` | Python | Active (Jan 2026) | Search/read only, no upload/download/write operations[^8] |
| OpenClaw `otter` skill | Python | Active (2026) | Python-based, no watch mode, limited to CRM sync[^9] |

### User Complaints About Otter.ai (Informing Feature Design)

These real-world complaints shape OtterCLI's feature set:

- **Inaccurate speaker identification** requiring heavy manual editing[^10][^11]
- **Summaries are vague/inaccurate**, need rewriting[^11][^12]
- **No official API** for non-enterprise users — automation is impossible[^13][^14]
- **Weak action item detection** — manual identification often required[^12]
- **Privacy concerns** — auto-joining meetings, sending invitations without consent[^15][^10]
- **Limited export options** — format restrictions, batch export missing[^16][^17]
- **People want actionable insights**, not just raw transcripts[^18]
- **No programmatic access to AI Chat** features[^19]
- **Rate limiting** at 500 requests/minute for enterprise[^20]

***

## Product Vision

### One-Line Summary

**A Rust CLI that gives AI agents and power users full programmatic control over Otter.ai — everything a human can do in the web UI, accessible from a terminal or automated pipeline.**

### Design Principles

1. **Agent-First**: Every command outputs structured JSON by default; all operations are non-interactive and composable via pipes
2. **Human-Friendly**: Rich terminal output with colours, tables, and progress bars when not in agent mode
3. **Complete Coverage**: Every Otter.ai web UI action has a CLI equivalent
4. **Resilient**: Automatic retry with exponential backoff, session refresh, and graceful degradation
5. **Fast**: Native Rust binary, async I/O, parallel operations where possible
6. **Secure**: Credentials in keychain/env vars, never logged, CSRF token management built-in

***

## Technical Architecture

### Language & Toolchain

- **Language**: Rust (2021 edition)
- **Async Runtime**: `tokio` with `full` features
- **CLI Framework**: `clap` v4 with derive macros for subcommand parsing
- **HTTP Client**: `reqwest` with cookie store, TLS, and multipart support
- **WebSocket**: `tokio-tungstenite` for live transcription streaming
- **Serialization**: `serde` / `serde_json` for all data models
- **Error Handling**: `thiserror` for library errors, `anyhow` for CLI-level errors
- **Logging**: `tracing` with `tracing-subscriber` for structured logging
- **Config**: `dirs` for platform-specific config paths, `toml` for config files
- **Keyring**: `keyring` crate for secure credential storage
- **Terminal UI**: `comfy-table` for tables, `indicatif` for progress bars, `colored` for ANSI output

### Project Structure

```
ottercli/
├── Cargo.toml
├── src/
│   ├── main.rs                 # Entry point, clap CLI definition
│   ├── cli/
│   │   ├── mod.rs              # CLI command routing
│   │   ├── auth.rs             # login, logout, whoami commands
│   │   ├── speeches.rs         # list, get, search, upload, download, delete
│   │   ├── speakers.rs         # list, create, assign
│   │   ├── folders.rs          # list, create, move
│   │   ├── groups.rs           # list, manage
│   │   ├── live.rs             # start, stop, stream commands
│   │   ├── export.rs           # bulk export, format conversion
│   │   ├── watch.rs            # polling/watch mode
│   │   ├── chat.rs             # AI chat query interface
│   │   └── config.rs           # config get/set commands
│   ├── api/
│   │   ├── mod.rs              # API client orchestration
│   │   ├── client.rs           # HTTP client with session management
│   │   ├── auth.rs             # Authentication (login, CSRF, session refresh)
│   │   ├── endpoints.rs        # All endpoint URL constants
│   │   ├── speeches.rs         # Speech-related API calls
│   │   ├── speakers.rs         # Speaker API calls
│   │   ├── folders.rs          # Folder API calls
│   │   ├── groups.rs           # Group API calls
│   │   ├── search.rs           # Search/query API calls
│   │   ├── upload.rs           # S3 multipart upload flow
│   │   ├── websocket.rs        # WebSocket live speech client
│   │   └── notifications.rs    # Notification settings API
│   ├── models/
│   │   ├── mod.rs
│   │   ├── user.rs             # User data model
│   │   ├── speech.rs           # Speech/transcript data model
│   │   ├── speaker.rs          # Speaker data model
│   │   ├── folder.rs           # Folder data model
│   │   ├── group.rs            # Group data model
│   │   ├── search.rs           # Search result model
│   │   └── common.rs           # Shared types (pagination, timestamps)
│   ├── output/
│   │   ├── mod.rs              # Output format routing
│   │   ├── json.rs             # JSON output formatter
│   │   ├── table.rs            # Human-readable table formatter
│   │   ├── plain.rs            # Plain text formatter
│   │   └── csv.rs              # CSV output formatter
│   ├── config.rs               # Config file management
│   ├── auth.rs                 # Credential storage (keyring + env)
│   └── error.rs                # Error types
├── tests/
│   ├── integration/
│   └── fixtures/
└── README.md
```

### Known API Endpoints (Reverse-Engineered)

Based on analysis of the `gmchad/otterai-api` source code, these are the confirmed internal endpoints:[^1]

| Endpoint | Method | Description |
|----------|--------|-------------|
| `api/v1/login` | GET | Authenticate with username/password (HTTP Basic Auth) |
| `api/v1/user` | GET | Get authenticated user profile |
| `api/v1/speeches` | GET | List all speeches (params: userid, folder, page_size, source) |
| `api/v1/speech` | GET | Get single speech by otid |
| `api/v1/advanced_search` | GET | Full-text search across transcripts[^21] |
| `api/v1/speech_upload_params` | GET | Get S3 presigned upload parameters |
| `s3.us-west-2.amazonaws.com/speech-upload-prod` | POST | Upload audio file to S3 |
| `api/v1/finish_speech_upload` | GET | Finalise upload after S3 transfer |
| `api/v1/bulk_export` | POST | Download speech in multiple formats (requires CSRF token) |
| `api/v1/move_to_trash_bin` | POST | Delete a speech (requires CSRF token) |
| `api/v1/speakers` | GET | List all speakers |
| `api/v1/create_speaker` | POST | Create a new speaker (requires CSRF token) |
| `api/v1/folders` | GET | List all folders |
| `api/v1/list_groups` | GET | List all groups |
| `api/v1/get_notification_settings` | GET | Get notification preferences |
| `api/v1/speech_start` | GET | Start live recording, returns JWT token |
| `api/v1/speech_finish` | POST | Stop live recording |
| `wss://ws.aisense.com/api/v2/client/speech?token=<JWT>` | WebSocket | Live transcription streaming |

***

## Command Reference

### Global Flags

```
ottercli [OPTIONS] <COMMAND>

Options:
  -o, --output <FORMAT>    Output format: json (default for pipes), human, csv, plain
  -q, --quiet              Suppress non-essential output
  -v, --verbose            Increase verbosity (-v, -vv, -vvv)
  --no-color               Disable ANSI color codes
  --config <PATH>          Path to config file (default: ~/.config/ottercli/config.toml)
  --profile <NAME>         Named credential profile (default: "default")
  -h, --help               Print help
  -V, --version            Print version
```

**Agent-first output contract**: When stdout is not a TTY (i.e., piped), output defaults to JSON. When stdout is a TTY, output defaults to `human` (coloured tables). This can be overridden with `--output`.

### Authentication Commands

```
ottercli auth login [--email <EMAIL>] [--password <PASSWORD>]
ottercli auth logout
ottercli auth whoami
ottercli auth status              # Check if session is valid
ottercli auth refresh             # Force session refresh
```

**Implementation details**:
- Uses HTTP Basic Auth against `api/v1/login` endpoint
- Stores session cookies and CSRF token in platform keyring (macOS Keychain, Linux Secret Service, Windows Credential Manager) via `keyring` crate
- Falls back to `~/.config/ottercli/credentials.toml` (mode 0600) if keyring unavailable
- Supports `OTTER_EMAIL` and `OTTER_PASSWORD` environment variables
- Session auto-refresh: before each API call, check cookie validity; if expired, re-authenticate transparently
- `auth status` exits with code 0 if authenticated, 1 if not (useful for agent conditionals)

### Speech / Transcript Commands

```
ottercli speeches list [--folder <ID>] [--page-size <N>] [--source owned|shared|all]
                       [--after <DATE>] [--before <DATE>] [--limit <N>]
ottercli speeches get <SPEECH_ID>
ottercli speeches get <SPEECH_ID> --transcript     # Full transcript text only
ottercli speeches get <SPEECH_ID> --summary        # AI summary only
ottercli speeches get <SPEECH_ID> --action-items   # Action items only
ottercli speeches get <SPEECH_ID> --speakers       # Speaker breakdown only
ottercli speeches get <SPEECH_ID> --word-cloud     # Keywords/word cloud
ottercli speeches search <QUERY> [--speech-id <ID>] [--limit <N>]
ottercli speeches upload <FILE> [--content-type <MIME>] [--title <TITLE>] [--language <LANG>]
ottercli speeches download <SPEECH_ID> [--format txt|pdf|docx|srt|mp3|all] [--output <PATH>]
ottercli speeches delete <SPEECH_ID> [--confirm]
ottercli speeches bulk-download [--folder <ID>] [--after <DATE>] [--format <FMT>] [--output-dir <DIR>]
ottercli speeches bulk-delete <SPEECH_ID>... [--confirm]
```

**Implementation details**:
- `list` paginates automatically; `--limit` caps total results
- `get` returns the full speech object; sub-flags extract specific sections from the response JSON
- `search` uses `advanced_search` endpoint which searches actual transcript content, not just titles[^21]
- `upload` implements the full three-step flow: get S3 params → upload to S3 → finalise[^1]
- `upload` shows progress bar with `indicatif` for large files
- `download` defaults to `.txt` format for single format; `.zip` for multiple
- `bulk-download` fetches a list then downloads in parallel (configurable concurrency)
- `delete` requires `--confirm` flag or interactive confirmation (agent mode auto-confirms with flag)
- Date filters use ISO 8601 format (e.g., `2026-01-01`)

### Speaker Commands

```
ottercli speakers list
ottercli speakers create <NAME>
ottercli speakers assign <SPEAKER_ID> <SPEECH_ID>   # Assign speaker to transcript
ottercli speakers rename <SPEAKER_ID> <NEW_NAME>
```

### Folder Commands

```
ottercli folders list
ottercli folders create <NAME>
ottercli folders move <SPEECH_ID> <FOLDER_ID>
```

### Group Commands

```
ottercli groups list
```

### Live Transcription Commands

```
ottercli live start [--title <TITLE>]                # Start live recording
ottercli live stop                                    # Stop live recording
ottercli live stream [--format json|text]             # Stream live transcript to stdout
ottercli live status                                  # Check if a live session is active
```

**Implementation details**:
- `start` calls `api/v1/speech_start` which returns a JWT token[^1]
- `stream` opens a WebSocket connection to `wss://ws.aisense.com/api/v2/client/speech?token=<JWT>` and streams transcript chunks to stdout
- In JSON mode, each line is a JSON object: `{"speaker": "...", "text": "...", "timestamp": 1234567890, "is_final": true}`
- In text mode, outputs plain text with speaker labels
- `stop` calls `api/v1/speech_finish`
- Agent use case: `ottercli live stream --format json | jq '.text'` for real-time text processing

### Search Commands

```
ottercli search <QUERY> [--limit <N>] [--speech-id <ID>]
```

**Implementation details**:
- Global search across all transcripts using `advanced_search` endpoint
- When `--speech-id` is provided, searches within a specific transcript
- Returns matching snippets with speaker labels and timestamps[^8]

### Watch / Poll Mode

```
ottercli watch [--interval <SECONDS>] [--folder <ID>] [--exec <COMMAND>]
ottercli watch --on-new "ottercli speeches get {id} --summary | jq .summary"
```

**Implementation details**:
- Polls `api/v1/speeches` at configurable intervals (default: 60s)
- Detects new speeches by comparing against last-seen speech ID/timestamp
- On new speech detected:
  - Outputs the new speech JSON to stdout
  - If `--exec` is provided, executes the command with `{id}`, `{title}`, `{date}` placeholders replaced
  - If `--on-new` is provided, pipes the speech data into the command
- Use case for agents: trigger downstream workflows when a new meeting transcript appears

### AI Chat Interface

```
ottercli chat <QUERY> [--speech-id <ID>] [--context all|recent|speech]
ottercli chat --interactive                           # Interactive chat session
```

**Implementation details**:
- Sends queries to Otter's AI Chat endpoint (leveraging the speech query functionality)
- `--context all` searches across all meeting history
- `--context speech` limits to a specific speech
- `--interactive` opens a REPL loop for back-and-forth queries
- Agent use case: `ottercli chat "What action items were assigned to John?" --context recent`

### Export / Sync Commands

```
ottercli export <SPEECH_ID> --to-markdown [--output <PATH>]
ottercli export <SPEECH_ID> --to-json [--output <PATH>]
ottercli export <SPEECH_ID> --to-notion [--database-id <ID>]     # Future
ottercli export <SPEECH_ID> --to-stdout
ottercli export recent --format json --after <DATE>               # Export recent speeches
```

### Notification Commands

```
ottercli notifications get
ottercli notifications set <KEY> <VALUE>
```

### Config Commands

```
ottercli config init                    # Interactive config setup
ottercli config get <KEY>
ottercli config set <KEY> <VALUE>
ottercli config path                    # Print config file location
ottercli config profiles list
ottercli config profiles add <NAME>
ottercli config profiles switch <NAME>
```

***

## Data Models

### Speech Model

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct Speech {
    pub speech_id: String,
    pub otid: String,
    pub title: String,
    pub created_at: i64,          // Unix timestamp
    pub start_time: i64,
    pub end_time: i64,
    pub modified_time: i64,
    pub duration: u64,            // Seconds
    pub summary: Option<String>,  // Keywords/summary
    pub folder: Option<String>,
    pub deleted: bool,
    pub process_finished: bool,
    pub upload_finished: bool,
    pub live_status: String,      // "none", "live", etc.
    pub public_share_url: Option<String>,
    pub download_url: Option<String>,
    pub owner: User,
    pub speakers: Vec<Speaker>,
    pub word_clouds: Vec<String>,
    pub shared_with: Vec<String>,
    pub shared_groups: Vec<String>,
    pub can_edit: bool,
    pub can_comment: bool,
    pub is_read: bool,
    pub transcript: Option<Transcript>,  // Populated on get_speech
    pub action_items: Option<Vec<ActionItem>>,
    pub ai_summary: Option<AiSummary>,
}
```

### Transcript Model

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct Transcript {
    pub paragraphs: Vec<TranscriptParagraph>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranscriptParagraph {
    pub speaker: Option<Speaker>,
    pub text: String,
    pub start_time: f64,
    pub end_time: f64,
    pub words: Vec<TranscriptWord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranscriptWord {
    pub text: String,
    pub start_time: f64,
    pub end_time: f64,
    pub confidence: f64,
}
```

### ActionItem Model

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct ActionItem {
    pub id: String,
    pub text: String,
    pub assignee: Option<String>,
    pub completed: bool,
    pub source_timestamp: Option<f64>,
}
```

### Search Result Model

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub speech_id: String,
    pub title: String,
    pub matches: Vec<SearchMatch>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchMatch {
    pub text: String,
    pub speaker: Option<String>,
    pub timestamp: f64,
    pub context: String,
}
```

***

## Output Format Contract

All commands follow a consistent output envelope. This is critical for agent consumers.

### JSON Output (Default for Pipes)

**Success:**
```json
{
  "ok": true,
  "data": { ... },
  "meta": {
    "request_id": "uuid",
    "timestamp": "2026-03-06T11:00:00Z",
    "duration_ms": 234
  }
}
```

**Error:**
```json
{
  "ok": false,
  "error": {
    "code": "AUTH_EXPIRED",
    "message": "Session expired, please re-authenticate",
    "details": null
  },
  "meta": {
    "request_id": "uuid",
    "timestamp": "2026-03-06T11:00:00Z"
  }
}
```

**Paginated list:**
```json
{
  "ok": true,
  "data": [ ... ],
  "pagination": {
    "total": 150,
    "page_size": 25,
    "has_more": true,
    "next_cursor": "abc123"
  },
  "meta": { ... }
}
```

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Authentication error / session expired |
| 3 | Not found (speech, speaker, folder) |
| 4 | Rate limited |
| 5 | Network error |
| 6 | Invalid input / argument error |

***

## Authentication & Session Management

### Credential Resolution Order

1. CLI flags (`--email`, `--password`)
2. Environment variables (`OTTER_EMAIL`, `OTTER_PASSWORD`)
3. Config profile (`~/.config/ottercli/config.toml`)
4. Platform keyring
5. Interactive prompt (only if TTY)

### Session Lifecycle

```
┌─────────────┐    ┌──────────────┐    ┌────────────────┐
│  Credentials │───▶│  POST /login │───▶│  Store cookies  │
│  (env/file)  │    │  (Basic Auth)│    │  + CSRF token   │
└─────────────┘    └──────────────┘    └────────────────┘
                                              │
                                              ▼
                                       ┌──────────────┐
                                       │  API Request  │
                                       │  (with cookies│
                                       │  + CSRF header│
                                       │  for POST)    │
                                       └──────┬───────┘
                                              │
                                     ┌────────┴────────┐
                                     │ 401/403 response?│
                                     └────────┬────────┘
                                        Yes   │   No
                                              ▼
                                     ┌────────────────┐
                                     │ Auto re-login  │
                                     │ + retry request │
                                     └────────────────┘
```

### CSRF Token Handling

POST endpoints (`bulk_export`, `move_to_trash_bin`, `create_speaker`) require the `x-csrftoken` header set to the `csrftoken` cookie value, plus a `Referer: https://otter.ai/` header. The client must:[^1]

1. Extract `csrftoken` from the cookie jar after login
2. Attach it as `x-csrftoken` header on every POST request
3. Refresh it on re-authentication

***

## Configuration File

**Location**: `~/.config/ottercli/config.toml` (Linux/macOS), `%APPDATA%\ottercli\config.toml` (Windows)

```toml
[default]
email = "user@example.com"
# Password stored in keyring, not in file

[output]
format = "auto"          # auto | json | human | csv | plain
color = true
page_size = 25

[watch]
interval = 60            # seconds
on_new_exec = ""         # command template

[network]
timeout = 30             # seconds
max_retries = 3
retry_backoff_base = 2   # exponential backoff base
user_agent = "ottercli/0.1.0"

[profiles.work]
email = "work@company.com"

[profiles.personal]
email = "personal@gmail.com"
```

***

## Error Handling Strategy

### Retry Policy

- All GET requests: retry up to 3 times with exponential backoff (2s, 4s, 8s)
- POST requests: retry only on 5xx errors (not 4xx)
- WebSocket: auto-reconnect with backoff on disconnect
- Rate limit (429): respect `Retry-After` header, default to 60s[^20]

### Error Categories

```rust
#[derive(Debug, thiserror::Error)]
pub enum OtterCliError {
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
}
```

***

## Agent Integration Patterns

### Pipe-Friendly Design

Every command is designed for UNIX pipe composition:

```bash
# Get all action items from recent meetings
ottercli speeches list --after 2026-03-01 | \
  jq -r '.data[].otid' | \
  xargs -I{} ottercli speeches get {} --action-items | \
  jq '.data.action_items[]'

# Search and download matching transcripts
ottercli search "quarterly review" | \
  jq -r '.data[].speech_id' | \
  xargs -I{} ottercli speeches download {} --format txt --output ./transcripts/

# Watch for new meetings and extract summaries
ottercli watch --on-new "ottercli speeches get {id} --summary"

# Bulk export all speeches to markdown
ottercli speeches list --limit 100 | \
  jq -r '.data[].otid' | \
  xargs -P4 -I{} ottercli export {} --to-markdown --output ./exports/{}.md
```

### MCP Server Mode (Future / Phase 2)

```bash
ottercli mcp serve [--transport stdio|http] [--port <PORT>]
```

Exposes OtterCLI as an MCP tool server, registering tools:[^22][^23]

| Tool Name | Description |
|-----------|-------------|
| `otter_list_speeches` | List recent meeting transcripts |
| `otter_get_speech` | Get full transcript with metadata |
| `otter_search` | Full-text search across all transcripts |
| `otter_get_action_items` | Extract action items from a meeting |
| `otter_get_summary` | Get AI summary of a meeting |
| `otter_upload` | Upload audio for transcription |
| `otter_download` | Download transcript in specified format |
| `otter_live_start` | Start live transcription |
| `otter_live_stream` | Stream live transcript |
| `otter_watch` | Watch for new transcripts |

This enables direct integration with Claude Desktop, Claude Code, and other MCP-compatible agents.[^21][^8]

***

## Feature Gap Analysis vs. Existing Tools

| Feature | gmchad/otterai-api | DarrenZal/otter-mcp | OpenClaw otter | **OtterCLI** |
|---------|-------------------|---------------------|----------------|-------------|
| Login/Auth | ✅ | ✅ | ✅ | ✅ + keyring + profiles |
| List speeches | ✅ | ✅ | ✅ | ✅ + date filters + pagination |
| Get speech | ✅ | ✅ | ✅ | ✅ + sub-selectors (transcript/summary/actions) |
| Full-text search | ✅ (query_speech) | ✅ (advanced_search) | ✅ | ✅ + global + per-speech |
| Upload | ✅ | ❌ | ✅ | ✅ + progress bar + streaming |
| Download | ✅ (broken) | ❌ | ✅ | ✅ + bulk + parallel |
| Delete | ✅ | ❌ | ❌ | ✅ + bulk |
| Speakers | ✅ (list/create) | ❌ | ❌ | ✅ + assign + rename |
| Folders | ✅ (list only) | ❌ | ❌ | ✅ + create + move |
| Groups | ✅ (list only) | ❌ | ❌ | ✅ |
| Live transcription | ❌ (TODO) | ❌ | ❌ | ✅ (WebSocket streaming) |
| AI Summary | ❌ | ❌ | ✅ | ✅ |
| Action items | ❌ | ❌ | ❌ | ✅ |
| Watch/poll mode | ❌ | ❌ | ❌ | ✅ |
| JSON output | ❌ | ❌ | ✅ (`--json`) | ✅ (default for pipes) |
| CSV output | ❌ | ❌ | ❌ | ✅ |
| Bulk operations | ❌ | ❌ | ❌ | ✅ |
| MCP server | ❌ | ✅ (Python) | ❌ | ✅ (Phase 2, native Rust) |
| Session auto-refresh | ❌ | ❌ | ❌ | ✅ |
| Retry/backoff | ❌ | ❌ | ❌ | ✅ |
| Multi-profile | ❌ | ❌ | ❌ | ✅ |
| Secure credential storage | ❌ | ❌ (env vars) | ❌ (env vars) | ✅ (keyring) |
| Shell completions | ❌ | ❌ | ❌ | ✅ (bash/zsh/fish) |

***

## Implementation Phases

### Phase 1: Core CLI (MVP)

**Goal**: Feature parity with `gmchad/otterai-api` + agent-first output + reliability

- Authentication (login, logout, whoami, status, auto-refresh)
- Speech operations (list, get, search, upload, download, delete)
- Speaker operations (list, create)
- Folder and group listing
- Notification settings
- JSON/human/plain output formatters
- Config file management
- Credential storage (env vars + config file + keyring)
- Retry with exponential backoff
- Shell completions generation (`clap_complete`)
- Comprehensive error handling with structured error output
- Unit and integration tests

**Estimated crate dependencies**:
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
clap = { version = "4", features = ["derive", "env"] }
reqwest = { version = "0.12", features = ["cookies", "json", "multipart", "stream"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
dirs = "6"
keyring = "3"
thiserror = "2"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
comfy-table = "7"
indicatif = "0.17"
colored = "3"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4"] }
clap_complete = "4"
```

### Phase 2: Advanced Features

**Goal**: Features no existing tool has

- Live transcription via WebSocket (`tokio-tungstenite`)
- Watch/poll mode for new transcripts
- Bulk operations (download, delete) with parallelism
- AI Chat query interface
- Action items extraction and filtering
- Speaker assignment to transcripts
- Folder creation and speech movement
- CSV output format
- Export to Markdown with speaker labels and timestamps

**Additional dependencies**:
```toml
tokio-tungstenite = { version = "0.24", features = ["native-tls"] }
futures-util = "0.3"
csv = "1"
```

### Phase 3: MCP Server & Ecosystem

**Goal**: Native agent platform integration

- MCP server mode (stdio + HTTP transports)
- Tool registration for all speech/search/export operations
- OAuth token passthrough for enterprise API
- Plugin system for export targets (Notion, Slack, etc.)
- Homebrew formula and crates.io publishing
- GitHub Actions release pipeline (cross-compile for Linux, macOS, Windows)

***

## Testing Strategy

### Unit Tests

- All API response parsing (mock JSON fixtures)
- Output formatters (JSON, table, CSV, plain)
- Config file parsing and merging
- Credential resolution order
- Error classification

### Integration Tests

- Full authentication flow (requires test account)
- Speech CRUD lifecycle
- Upload + download round-trip
- Search accuracy validation
- Gated behind `#[cfg(feature = "integration")]` and env vars

### Agent Compatibility Tests

- Verify JSON output schema stability across all commands
- Verify exit codes for all error conditions
- Verify pipe compatibility (no extraneous output to stdout)
- Verify `--quiet` suppresses all non-data output

***

## Distribution

### Build Targets

| Platform | Target Triple |
|----------|---------------|
| macOS (Apple Silicon) | `aarch64-apple-darwin` |
| macOS (Intel) | `x86_64-apple-darwin` |
| Linux (x86_64) | `x86_64-unknown-linux-musl` |
| Linux (ARM64) | `aarch64-unknown-linux-musl` |
| Windows (x86_64) | `x86_64-pc-windows-msvc` |

### Installation Methods

```bash
# Cargo
cargo install ottercli

# Homebrew (macOS/Linux)
brew install yourusername/tap/ottercli

# Direct download
curl -sSL https://github.com/yourusername/ottercli/releases/latest/download/ottercli-$(uname -s)-$(uname -m) -o ottercli
chmod +x ottercli

# Nix
nix profile install github:yourusername/ottercli
```

### Shell Completions

```bash
# Generate completions
ottercli completions bash > ~/.local/share/bash-completion/completions/ottercli
ottercli completions zsh > ~/.zfunc/_ottercli
ottercli completions fish > ~/.config/fish/completions/ottercli.fish
```

***

## Security Considerations

- **Never log credentials** — mask email/password in all tracing output
- **CSRF tokens** are ephemeral and stored only in memory during session
- **Config file permissions** enforced at 0600 on creation
- **Keyring integration** preferred over plaintext credential storage
- **No telemetry** — OtterCLI sends no data anywhere except Otter.ai's own endpoints
- **TLS enforced** — all HTTP requests use HTTPS, WebSocket uses WSS
- **Credential rotation** — `auth refresh` forces new session without requiring password re-entry if keyring has stored credentials

***

## Success Criteria

1. A single `ottercli` binary that runs on macOS, Linux, and Windows without dependencies
2. Every operation possible in the Otter.ai web UI is achievable via CLI commands
3. All commands produce valid, parseable JSON when piped
4. An AI agent (Claude Code, Cursor, etc.) can use `ottercli` commands via tool-use/bash without any interactive prompts
5. Live transcription streaming works reliably over WebSocket with auto-reconnect
6. Watch mode correctly detects and reports new transcripts within one polling interval
7. Bulk operations process 100+ speeches without rate limit failures (automatic backoff)
8. Authentication persists across sessions without re-entering credentials
9. `cargo test` passes with >80% code coverage on non-integration tests
10. Binary size under 15MB, startup time under 50ms

---

## References

1. [otterai-api/README.md at main · gmchad/otterai-api](https://github.com/gmchad/otterai-api/blob/main/README.md) - Unofficial Otter.ai Python API. Contribute to gmchad/otterai-api development by creating an account ...

2. [How to integrate with Otter.ai - Recall.ai](https://www.recall.ai/blog/how-to-integrate-with-otter-ai) - In summary, Otter.ai does not have an official API. However there are other options such as using fa...

3. [Does Otter offer an open API?](https://help.otter.ai/hc/en-us/articles/4412365535895-Does-Otter-offer-an-open-API) - APIs let you extend, expand, and automate your workflows. Unfortunately at this time, Otter does not...

4. [Otter Meeting Agent - AI Notetaker, Transcription, Insights](https://otter.ai) - Otter is the AI Notetaker that builds your knowledge base and powers your workflow with transcriptio...

5. [Otter's Voice Meeting & Real-time Transcription Features](https://otter.ai/features) - Otter has features built to empower users with real-time meeting notes that are shareable, searchabl...

6. [Pull requests · gmchad/otterai-api](https://github.com/gmchad/otterai-api/pulls) - Unofficial Otter.ai Python API. Contribute to gmchad/otterai-api development by creating an account ...

7. [otter.ai-api/README.md at master · omerdn1/otter.ai-api](https://github.com/omerdn1/otter.ai-api/blob/master/README.md) - Unofficial API for Otter.ai. Contribute to omerdn1/otter.ai-api development by creating an account o...

8. [MCP server for Otter.ai transcript search and retrieval - GitHub](https://github.com/DarrenZal/otter-mcp) - Full-text search across all transcripts (not just titles/summaries); Speaker identification in searc...

9. [otter skill by openclaw/skills - playbooks](https://playbooks.com/skills/openclaw/skills/otter) - This skill helps you manage meeting transcripts from Otter.ai by listing, searching, downloading, su...

10. [Otter AI Review: Is It Worth It in 2026? - Char Blog](https://char.com/blog/otter-ai-review/) - Otter AI offers a free tier with significant limitations. Safety is complicated—there's a 2025 lawsu...

11. [Otter AI Review: Is It Worth It in 2025? - Jamie](https://www.meetjamie.ai/blog/otter-ai-review) - Many users have experienced frustration with meeting bots that automatically join calls and create p...

12. [Honest Otter AI Review in 2026: Pros, Cons, and Pricing](https://tldv.io/blog/otter-ai-review/) - If you're testing out the tool but you're in a longer, more important meeting, then Otter will stop ...

13. [Otter AI Free Plan Restrictions 2026: Complete Limitations Guide](https://summarizemeeting.com/en/faq/otter-ai-free-plan-restrictions) - Otter AI's free plan has significant restrictions in 2026: 300 monthly minutes, 30-minute session li...

14. [How to connect Otter ai with Make? - Questions - Make Community](https://community.make.com/t/how-to-connect-otter-ai-with-make/64057) - I am trying to connect Otter ai to Make but it does not have API, any solution for this? I want to s...

15. [Do not join Otter.Ai unless you want your whole company spammed.](https://www.reddit.com/r/projectmanagement/comments/1j0cfei/do_not_join_otterai_unless_you_want_your_whole/) - Otter AI is seriously intrusive and I have no idea who now has access to a private meeting that I en...

16. [Bad otter.ai Pro Plan Changes : r/podcasting - Reddit](https://www.reddit.com/r/podcasting/comments/wrp91c/bad_otterai_pro_plan_changes/) - Otter.ai has announced some (very negative) changes to their free and paid paid Pro plan for those o...

17. [Otter.ai Free Plan Limits: What You Need to Know in 2025](https://summarizemeeting.com/blog/otterai-free-plan-limits-what-you-need-to-know-in-2025) - Expert guide to otter.ai free plan limits: what you need to know in 2025 with practical tips and ins...

18. [5 app ideas pulled from real Reddit complaints - all validated with 10 ...](https://www.reddit.com/r/AppIdeas/comments/1rbpz8h/5_app_ideas_pulled_from_real_reddit_complaints/) - otter added some AI summary features but it's still built around the transcript. it's like the diffe...

19. [Otter for Enterprise: Advanced Agentic AI Chat](https://otter.ai/blog/otter-for-enterprise-advanced-agentic-ai-chat) - Advanced Agentic AI Chat transforms how you interact with your corporate knowledge, bringing autonom...

20. [Otter.ai Complete Guide 2026: Features, Pricing, API, and How to Use](https://aitoolsdevpro.com/ai-tools/otter-ai-guide/) - Learn how to effectively use Otter.ai, explore features like OtterPilot 3.0, API integration, prompt...

21. [Otter MCP | MCP Servers - LobeHub](https://lobehub.com/ko/mcp/darrenzal-otter-mcp) - Otter.ai 전사 검색 및 검색을 위한 MCP 서버입니다. 인증을 위해 OTTER_EMAIL과 OTTER_PASSWORD 환경 변수가 필요합니다.

22. [Otter for Enterprise: Connect AI-to-AI with Otter's MCP](https://otter.ai/blog/otter-for-enterprise-connect-ai-to-ai-with-otters-mcp) - Model Context Protocol (MCP) is an open standard that lets AI assistants securely access external da...

23. [Otter.ai launches Model Context Protocol Server for AI collaboration](https://www.linkedin.com/posts/fusion-fund_aiproductivity-aiinfrastructure-mcp-activity-7388952749159190528-kcRL) - With the launch of the Model Context Protocol (MCP) Server, Otter is enabling secure, AI-to-AI conne...


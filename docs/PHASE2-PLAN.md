# OtterCLI Phase 2 Plan

## Part A: Critical Fixes to Phase 1 (Must Do First)

The code audit and API source verification revealed issues that must be fixed before any new features.

### A1. CSRF Token Extraction (CRITICAL - All POST endpoints broken)

**Problem:** `extract_csrf_from_cookies()` returns `None` always. All POST requests (delete, export, create_speaker) will fail.

**Fix:** After login, extract `csrftoken` from the response cookies. The gmchad source confirms: `self._cookies = response.cookies.get_dict()` then `self._cookies["csrftoken"]`.

**Implementation:**
- `api/client.rs` login method: After successful response, use `resp.cookies()` iterator to find `csrftoken` cookie and store it in `session.csrf_token`
- reqwest's cookie jar with `cookie_store(true)` auto-sends cookies, but we need to manually extract the CSRF value for the `x-csrftoken` header

**File:** `src/api/client.rs`

---

### A2. Login Flow Correction

**Problem:** Our login sends HTTP Basic Auth to `/login`. The gmchad source also sends `username` as a query param: `params={"username": username}`.

**Fix:** Add `("username", email)` query parameter to the login GET request alongside Basic Auth.

**File:** `src/api/client.rs` login method

---

### A3. Memory Leak in list_speeches

**Problem:** `Box::leak(uid.into_boxed_str())` leaks memory every call.

**Fix:** Store userid as an owned String in the params vector. Change params type to `Vec<(&str, String)>` or build the query string differently:
```rust
let mut params: Vec<(String, String)> = vec![("page_size".into(), page_size.to_string())];
if let Some(uid) = client.user_id().await {
    params.push(("userid".into(), uid));
}
```
Then pass to `reqwest` using `.query(&params)` which accepts `Vec<(String, String)>`.

**File:** `src/api/speeches.rs`

---

### A4. All API Calls Missing `userid` Parameter

**Problem:** The gmchad source shows that nearly every endpoint requires `userid` as a query param. Our code only adds it to `list_speeches`.

**Fix:** Add `userid` param to: `get_speech`, `search`, `get_upload_params`, `finish_upload`, `bulk_export`, `move_to_trash`, `speakers`, `create_speaker`, `folders`, `groups`, `notifications`.

**Implementation approach:** Add a helper method to `OtterClient` that builds the base params including userid, or add userid injection at the request level.

**Files:** All files in `src/api/`

---

### A5. bulk_export (Download) Request Body Wrong

**Problem:** Our code sends `otid` and `format` as form fields. The gmchad source sends:
```python
data = {"formats": fileformat, "speech_otid_list": [speech_id]}
```

**Fix:** Change `bulk_export` to send `formats` (not `format`) and `speech_otid_list` as a JSON array. Also: the response is file content, not JSON — write bytes directly.

**File:** `src/api/speeches.rs`, `src/cli/speeches.rs`

---

### A6. S3 Upload Flow Incorrect

**Problem:** Our upload doesn't match the gmchad three-step flow:
1. `speech_upload_params` returns a `data` object with S3 form fields
2. Remove `form_action` field, stringify `success_action_status`
3. POST multipart to S3 with those fields + file
4. Parse XML response for `location`, `bucket`, `key`
5. Call `finish_speech_upload` with `bucket`, `key`, `language`, `country`, `userid`

**Fix:** Rewrite upload to match this exact flow. Key changes:
- Extract fields from `response["data"]`, not top-level
- Remove `form_action` from S3 params
- Convert `success_action_status` to string
- Parse S3 XML response (add `quick-xml` or simple regex)
- Pass `bucket`, `key`, `language`, `country`, `userid` to finish_upload

**Files:** `src/api/speeches.rs`, `src/cli/speeches.rs`

---

### A7. Session Persistence Across Invocations

**Problem:** Cookie jar is in-memory only. Every CLI invocation needs fresh login.

**Fix:** After login, serialize cookies + CSRF token to keyring via `store_session()` (already stubbed). On client creation, try to restore session from keyring. Only re-login if session is invalid.

**Implementation:**
- On login: `auth::store_session(email, json!({"csrf": token, "userid": uid}).to_string())`
- On client init: try `auth::get_session(email)`, restore csrf_token and userid
- For cookies: store the cookie string from response, replay via `Cookie` header

**Files:** `src/api/client.rs`, `src/auth.rs`, `src/main.rs`

---

### A8. Date Filters and Limit Ignored in speeches list

**Problem:** `--after`, `--before`, `--limit` CLI args are captured but discarded (`_`).

**Fix:** Pass them through to the list function. Filter client-side since the API may not support date filtering natively (the gmchad API doesn't show date params — only `folder`, `page_size`, `source`). Implement client-side filtering by `created_at` timestamp.

**Files:** `src/cli/speeches.rs`, `src/api/speeches.rs`

---

### A9. Error Format Detection in main.rs

**Problem:** Error handler uses `OutputFormat::detect(None)` instead of the user's `--output` flag.

**Fix:** Store output format before consuming `cli` in the run call, or restructure to pass format through.

**File:** `src/main.rs`

---

### A10. JSON Parse Errors Misclassified

**Problem:** Deserialization failures mapped to `NetworkError`.

**Fix:** Catch `reqwest::Error::is_decode()` and map to `ApiError` with a descriptive message.

**File:** `src/api/client.rs`

---

## Part B: Phase 2 Features

After Part A fixes, implement these features in order of value:

### B1. Human-Readable Table Output for Key Commands

Make `--output human` (default on TTY) actually render tables.

**Commands to enhance:**
| Command | Table Columns |
|---------|---------------|
| `speeches list` | Title, Duration, Date, Status, ID |
| `speakers list` | Name, ID |
| `folders list` | Name, ID |
| `groups list` | Name, ID |
| `search` | Title, Speaker, Snippet, Timestamp |

**Implementation:** In each CLI handler, when format is `Human`, call `output::table::print_table()` with extracted fields. Keep JSON as-is for `Json` format.

**Files:** `src/cli/speeches.rs`, `src/cli/speakers.rs`, etc.

---

### B2. Watch / Poll Mode

```
ottercli watch [--interval <SECONDS>] [--folder <ID>] [--exec <COMMAND>]
ottercli watch --on-new "ottercli speeches get {id} --summary"
```

**Implementation:**
- New files: `src/cli/watch.rs`, `src/api/watch.rs` (or inline)
- Loop: call `list_speeches`, compare IDs against last-seen set
- On new speech: output JSON to stdout, optionally run `--exec` command with `{id}`, `{title}`, `{date}` placeholder substitution
- Store last-seen speech ID in memory (reset each run)
- Graceful Ctrl+C handling via `tokio::signal`

**Files:** `src/cli/watch.rs`, `src/cli/mod.rs`

---

### B3. Bulk Operations

```
ottercli speeches bulk-download [--folder <ID>] [--after <DATE>] [--format <FMT>] [--output-dir <DIR>] [--concurrency <N>]
ottercli speeches bulk-delete <SPEECH_ID>... [--confirm]
```

**Implementation:**
- `bulk-download`: List speeches (with filters), then download in parallel using `tokio::task::JoinSet` with configurable concurrency (default 4)
- `bulk-delete`: Accept multiple IDs, delete sequentially with progress bar
- Rate limiting: respect backoff between requests

**Files:** `src/cli/speeches.rs`

---

### B4. Live Transcription via WebSocket

```
ottercli live start [--title <TITLE>]
ottercli live stop
ottercli live stream [--format json|text]
ottercli live status
```

**New dependency:** `tokio-tungstenite = { version = "0.24", features = ["native-tls"] }`

**Implementation:**
- `start`: GET `speech_start` → returns JWT token, store in session
- `stream`: Connect WebSocket to `wss://ws.aisense.com/api/v2/client/speech?token=<JWT>`, stream chunks to stdout
- `stop`: POST `speech_finish`
- Auto-reconnect with backoff on disconnect
- JSON mode: `{"speaker": "...", "text": "...", "timestamp": ..., "is_final": true}`
- Text mode: `[Speaker]: text`

**Files:** `src/cli/live.rs`, `src/api/websocket.rs`

---

### B5. AI Chat Interface

```
ottercli chat <QUERY> [--speech-id <ID>] [--context all|recent|speech]
ottercli chat --interactive
```

**Implementation:** This likely uses the same `advanced_search` endpoint or an undocumented chat endpoint. Start with search-based implementation, enhance if we discover the actual chat API.

**Files:** `src/cli/chat.rs`

---

### B6. Export to Markdown

```
ottercli export <SPEECH_ID> --to-markdown [--output <PATH>]
ottercli export <SPEECH_ID> --to-json [--output <PATH>]
ottercli export <SPEECH_ID> --to-stdout
ottercli export recent --format json --after <DATE>
```

**Implementation:**
- Fetch speech with full transcript
- Format as markdown with speaker labels and timestamps:
  ```
  ## Meeting: Title
  **Date:** 2026-03-06 | **Duration:** 45m

  ### Transcript
  **[00:01:32] Speaker A:** Lorem ipsum...
  **[00:02:15] Speaker B:** Dolor sit amet...

  ### Action Items
  - [ ] Item 1 (assigned to: John)

  ### Summary
  ...
  ```
- `--to-json` just writes the raw API response
- `recent` fetches list then exports each

**Files:** `src/cli/export.rs`

---

### B7. CSV Output Format

Add CSV support to the output layer for tabular data (speeches list, speakers list, search results).

**New dependency:** `csv = "1"`

**Files:** `src/output/csv.rs`, `src/output/mod.rs`

---

### B8. Speaker Assignment and Rename

These operations may not have known API endpoints. If we can't reverse-engineer them, mark as unsupported with a clear error message.

**Research needed:** Check if Otter.ai web UI makes API calls for speaker assignment. If discoverable, implement.

**Files:** `src/cli/speakers.rs`, `src/api/speakers.rs`

---

### B9. Folder Create and Move

Same situation as speakers — endpoints not documented in gmchad. Research needed.

**Files:** `src/cli/folders.rs`, `src/api/folders.rs`

---

### B10. Notification Settings Set

Currently only `get` is implemented. Add `set` if the API supports it.

**Files:** `src/cli/notifications.rs`, `src/api/notifications.rs`

---

## Implementation Order

```
Week 1: Part A fixes (A1-A10)
  - A1: CSRF extraction (unblocks all POST ops)
  - A2: Login query param fix
  - A3: Memory leak fix
  - A4: userid on all endpoints
  - A5: bulk_export body fix
  - A6: S3 upload rewrite
  - A7: Session persistence
  - A8: Date filters
  - A9: Error format
  - A10: JSON parse errors
  → TEST against real Otter.ai account

Week 2: Core Phase 2 (B1, B2, B3)
  - B1: Table output
  - B2: Watch mode
  - B3: Bulk operations

Week 3: Advanced (B4, B5, B6, B7)
  - B4: Live transcription (WebSocket)
  - B5: Chat interface
  - B6: Export to Markdown
  - B7: CSV output

Week 4: Polish (B8, B9, B10, tests)
  - B8-B10: Speaker/folder/notification extensions
  - Integration tests with wiremock
  - README and documentation
```

## Testing Strategy for Phase 2

### Fixture-Based Unit Tests
- Capture real API responses as JSON fixtures in `tests/fixtures/`
- Test all serde model deserialization against real shapes
- Test output formatters (table, CSV, JSON envelope)

### Wiremock Integration Tests
- Mock the full auth flow (login → cookie → CSRF)
- Mock speeches list/get with realistic responses
- Mock upload three-step flow
- Mock error responses (401, 404, 429)

### Manual Verification
- Test against real Otter.ai account for each command
- Verify CSRF token handling works for POST endpoints
- Verify upload + download round-trip
- Verify watch mode detects new speeches

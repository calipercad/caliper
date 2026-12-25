// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! AI bridge. Turns natural language into Caliper script via the Claude
//! Messages API. To stay dependency-free we shell out to `curl` (POST) — the
//! one external program, ubiquitous on macOS/Linux — and parse the JSON reply
//! with a tiny std-only reader (no `jq` runtime dependency). This sits behind a
//! [`Transport`] trait so the copilot loop ([`agent`]) can be driven offline by
//! a [`MockTransport`] in tests.
//!
//! The Anthropic API key is never placed on curl's argv (process args are
//! world-readable via `ps`/`/proc`): it is written, with the other request
//! headers, into a private `0600` curl config file (`curl --config <file>`,
//! which reads `header = "..."` lines) that is deleted immediately after the
//! call, even on error. The request body stays on stdin (`-d @-`).
//!
//! Set `ANTHROPIC_API_KEY` in the environment. The model can be overridden with
//! `CAD_AI_MODEL` (default: `claude-sonnet-5-5`), and the API host with
//! `ANTHROPIC_BASE_URL` (optional; default: `https://api.anthropic.com`).

pub mod agent;

use crate::error::{CadError, Result};
use crate::script;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
// Unix-only: owner-only (`0600`) perms on the key-bearing curl config file. The
// kernel is std-only and portable (e.g. wasm32), where this extension trait and
// `OpenOptions::mode` do not exist — gated so non-unix targets still compile.
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_MODEL: &str = "claude-sonnet-5-5";
const DEFAULT_BASE_URL: &str = "https://api.anthropic.com";

/// The Messages API endpoint. The host defaults to [`DEFAULT_BASE_URL`] but can
/// be overridden with `ANTHROPIC_BASE_URL` (a trailing `/` is trimmed so both
/// `https://host` and `https://host/` work).
fn api_url() -> String {
    let base = match std::env::var("ANTHROPIC_BASE_URL") {
        Ok(v) if !v.trim().is_empty() => v,
        _ => DEFAULT_BASE_URL.to_string(),
    };
    format!("{}/v1/messages", base.trim_end_matches('/'))
}

/// One message in a chat conversation.
#[derive(Clone, Debug)]
pub struct Msg {
    pub role: &'static str, // "user" | "assistant"
    pub content: String,
}

impl Msg {
    pub fn user(content: impl Into<String>) -> Msg {
        Msg {
            role: "user",
            content: content.into(),
        }
    }
    pub fn assistant(content: impl Into<String>) -> Msg {
        Msg {
            role: "assistant",
            content: content.into(),
        }
    }
}

/// A chat backend: send a system prompt + conversation, get the assistant's
/// reply text. The real one hits the API; tests use [`MockTransport`].
pub trait Transport {
    fn chat(&self, system: &str, messages: &[Msg]) -> Result<String>;
}

/// The real transport: `curl` to the Anthropic Messages API, parsed in-process.
pub struct CurlTransport;

impl Transport for CurlTransport {
    fn chat(&self, system: &str, messages: &[Msg]) -> Result<String> {
        let key = std::env::var("ANTHROPIC_API_KEY").map_err(|_| {
            CadError::Ai(
                "ANTHROPIC_API_KEY is not set. Export your key to enable AI:\n\
                 \texport ANTHROPIC_API_KEY=sk-ant-..."
                    .into(),
            )
        })?;
        let model = std::env::var("CAD_AI_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string());
        let url = api_url();

        let msgs: Vec<String> = messages
            .iter()
            .map(|m| {
                format!(
                    "{{\"role\":\"{}\",\"content\":{}}}",
                    m.role,
                    json_string(&m.content)
                )
            })
            .collect();
        let body = format!(
            "{{\"model\":\"{model}\",\"max_tokens\":2000,\"system\":{sys},\"messages\":[{msgs}]}}",
            sys = json_string(system),
            msgs = msgs.join(","),
        );

        // The API key and the other headers go into a private 0600 config file
        // — NEVER onto argv, where `ps`/`/proc` would expose the key on a
        // multi-user host. `_config` holds the temp file alive for the duration
        // of the call and deletes it on drop (including every early return).
        let _config = CurlConfig::new(&[
            "content-type: application/json".to_string(),
            format!("x-api-key: {key}"),
            "anthropic-version: 2023-06-01".to_string(),
        ])?;

        let output = Command::new("curl")
            .args(["-sS", "-X", "POST", &url, "--config"])
            .arg(_config.path())
            .args(["-d", "@-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                child.stdin.take().unwrap().write_all(body.as_bytes())?;
                child.wait_with_output()
            })
            .map_err(|e| CadError::Ai(format!("failed to run curl: {e}")))?;

        if !output.status.success() {
            return Err(CadError::Ai(format!(
                "curl failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }

        let response = String::from_utf8_lossy(&output.stdout).to_string();

        match parse_chat_response(&response) {
            // Success: the assistant's reply text (already de-fenced).
            ChatResponse::Text(text) => Ok(text),
            // An API/proxy error message, across the common response shapes.
            ChatResponse::ApiError(err) => {
                let models_url = format!("{}/models", url.trim_end_matches("/messages"));
                Err(CadError::Ai(format!(
                    "API error: {err}{}",
                    model_hint(&err, &model, &models_url)
                )))
            }
            // Non-JSON or an unrecognized shape: show the raw response so the
            // user can see what the host/proxy actually returned.
            ChatResponse::Unrecognized => Err(CadError::Ai(format!(
                "unrecognized API response (check ANTHROPIC_BASE_URL and the model): {}",
                response.chars().take(400).collect::<String>().trim()
            ))),
        }
    }
}

/// A private, `0600`, auto-deleted curl config file holding the request headers
/// (including the API key). Created in the system temp dir; removed on drop so
/// the key never lingers on disk and never appears in curl's argv.
struct CurlConfig {
    path: PathBuf,
}

impl CurlConfig {
    /// Create the config file and write one `header = "..."` line per header.
    fn new(headers: &[String]) -> Result<CurlConfig> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!("caliper-ai-{}-{nanos}-{seq}.conf", std::process::id());
        let path = std::env::temp_dir().join(name);

        // `create_new` (O_EXCL) refuses to follow or clobber an existing path,
        // and `mode(0o600)` keeps it owner-only from creation (unix only).
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        opts.mode(0o600);
        let mut file = opts
            .open(&path)
            .map_err(|e| CadError::Ai(format!("failed to create curl config: {e}")))?;
        // From here on the file exists; bind the guard so any early return deletes it.
        let config = CurlConfig { path };

        let mut body = String::new();
        for h in headers {
            body.push_str("header = \"");
            body.push_str(&curl_conf_escape(h));
            body.push_str("\"\n");
        }
        file.write_all(body.as_bytes())
            .map_err(|e| CadError::Ai(format!("failed to write curl config: {e}")))?;

        Ok(config)
    }

    fn path(&self) -> &PathBuf {
        &self.path
    }
}

impl Drop for CurlConfig {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Escape a header value for a double-quoted curl config value. curl treats `\`
/// and `"` specially inside quotes; our header values are static or an API key
/// (which contains neither), but we escape defensively so no value can break
/// out of the quotes or inject another option.
fn curl_conf_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A scripted, offline transport for tests: returns canned replies in order and
/// records the `(system, messages)` of every call for assertions.
pub struct MockTransport {
    responses: RefCell<VecDeque<String>>,
    seen: RefCell<Vec<(String, Vec<Msg>)>>,
}

impl MockTransport {
    pub fn new(responses: Vec<String>) -> MockTransport {
        MockTransport {
            responses: RefCell::new(responses.into_iter().collect()),
            seen: RefCell::new(Vec::new()),
        }
    }
    /// Number of `chat` calls made so far.
    pub fn calls(&self) -> usize {
        self.seen.borrow().len()
    }
    /// The last user-message content sent on call `i` (0-based), if any.
    pub fn messages_on(&self, call: usize) -> Vec<Msg> {
        self.seen
            .borrow()
            .get(call)
            .map(|(_, m)| m.clone())
            .unwrap_or_default()
    }
}

impl Transport for MockTransport {
    fn chat(&self, system: &str, messages: &[Msg]) -> Result<String> {
        self.seen
            .borrow_mut()
            .push((system.to_string(), messages.to_vec()));
        self.responses
            .borrow_mut()
            .pop_front()
            .ok_or_else(|| CadError::Ai("mock transport exhausted".into()))
    }
}

/// One-shot convenience: generate a script for `request` in a single call
/// (no inspect/repair loop). Kept for callers that want the fast path.
pub fn generate(request: &str) -> Result<String> {
    CurlTransport.chat(&one_shot_system_prompt(), &[Msg::user(request)])
}

/// System prompt for the legacy one-shot [`generate`].
fn one_shot_system_prompt() -> String {
    format!(
        "You are an expert CAD designer driving `Caliper`, a terminal CAD tool.\n\
         Translate the user's request into a Caliper script.\n\
         Output ONLY script lines — no prose, no markdown fences, no explanation.\n\
         Prefer parametric `skill` commands when one fits. Give entities clear names.\n\
         End with a `render` line so the user sees the result.\n\n\
         ==== LANGUAGE REFERENCE ====\n{}",
        script::LANGUAGE_REFERENCE
    )
}

/// The outcome of interpreting a Messages API response body.
#[derive(Debug, PartialEq)]
enum ChatResponse {
    /// The assistant's reply text, with any markdown fences already stripped.
    Text(String),
    /// An error message pulled from the response (caller may add a model hint).
    ApiError(String),
    /// Not JSON, or a JSON shape we don't recognize.
    Unrecognized,
}

/// Interpret a Messages API response body without any subprocess. Mirrors the
/// shapes we used to ask `jq` for:
///   * success  — `.content[0].text` (non-empty) → [`ChatResponse::Text`]
///   * error    — `.error.message`, a bare `.error` string, or `.message`
///     → [`ChatResponse::ApiError`]
///   * anything else → [`ChatResponse::Unrecognized`]
fn parse_chat_response(response: &str) -> ChatResponse {
    let Some(json) = Json::parse(response) else {
        return ChatResponse::Unrecognized;
    };

    // Success path first: a non-empty assistant text block.
    if let Some(text) = json
        .get("content")
        .and_then(|c| c.index(0))
        .and_then(|block| block.get("text"))
        .and_then(Json::as_str)
    {
        if !text.trim().is_empty() {
            return ChatResponse::Text(strip_fences(text));
        }
    }

    // Error shapes, in the same precedence jq used.
    let err = json
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(Json::as_str)
        .or_else(|| json.get("error").and_then(Json::as_str))
        .or_else(|| json.get("message").and_then(Json::as_str));
    if let Some(err) = err {
        let err = err.trim();
        if !err.is_empty() {
            return ChatResponse::ApiError(err.to_string());
        }
    }

    ChatResponse::Unrecognized
}

/// A minimal JSON value. Scalars we never read (null, booleans, numbers) parse
/// to [`Json::Other`]: the reader still consumes them correctly so the
/// surrounding structure is parsed, but we don't store values we don't use.
#[derive(Debug, PartialEq)]
enum Json {
    Str(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
    Other,
}

impl Json {
    /// Parse one complete JSON document; `None` on any malformed input or if
    /// trailing (non-whitespace) bytes remain after the value.
    fn parse(input: &str) -> Option<Json> {
        let mut p = JsonReader {
            chars: input.chars().collect(),
            pos: 0,
        };
        p.skip_ws();
        let v = p.value()?;
        p.skip_ws();
        if p.pos == p.chars.len() {
            Some(v)
        } else {
            None
        }
    }

    /// The value for `key` if this is an object with that key.
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The `i`-th element if this is an array.
    fn index(&self, i: usize) -> Option<&Json> {
        match self {
            Json::Array(items) => items.get(i),
            _ => None,
        }
    }

    /// The string contents if this is a string.
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
}

/// A single-pass recursive-descent JSON reader over a char buffer.
struct JsonReader {
    chars: Vec<char>,
    pos: usize,
}

impl JsonReader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.pos += 1;
        }
    }

    fn value(&mut self) -> Option<Json> {
        self.skip_ws();
        match self.peek()? {
            '{' => self.object(),
            '[' => self.array(),
            '"' => self.string().map(Json::Str),
            't' => self.keyword("true"),
            'f' => self.keyword("false"),
            'n' => self.keyword("null"),
            c if c == '-' || c.is_ascii_digit() => self.number(),
            _ => None,
        }
    }

    /// Match an exact keyword, yielding [`Json::Other`].
    fn keyword(&mut self, kw: &str) -> Option<Json> {
        let end = self.pos + kw.chars().count();
        if end <= self.chars.len() && self.chars[self.pos..end].iter().copied().eq(kw.chars()) {
            self.pos = end;
            Some(Json::Other)
        } else {
            None
        }
    }

    /// Consume a JSON number, yielding [`Json::Other`]. Validates with `f64`.
    fn number(&mut self) -> Option<Json> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let s: String = self.chars[start..self.pos].iter().collect();
        s.parse::<f64>().ok().map(|_| Json::Other)
    }

    /// Consume a JSON string (the opening `"` is at the cursor) with full
    /// escape handling, including `\uXXXX` and surrogate pairs.
    fn string(&mut self) -> Option<String> {
        if self.bump() != Some('"') {
            return None;
        }
        let mut out = String::new();
        loop {
            match self.bump()? {
                '"' => return Some(out),
                '\\' => match self.bump()? {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000C}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let hi = self.hex4()?;
                        let ch = if (0xD800..=0xDBFF).contains(&hi) {
                            // High surrogate: a `\uXXXX` low surrogate must follow.
                            if self.bump() != Some('\\') || self.bump() != Some('u') {
                                return None;
                            }
                            let lo = self.hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&lo) {
                                return None;
                            }
                            0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                        } else if (0xDC00..=0xDFFF).contains(&hi) {
                            return None; // lone low surrogate
                        } else {
                            hi
                        };
                        out.push(char::from_u32(ch)?);
                    }
                    _ => return None,
                },
                // Raw control characters are not allowed in JSON strings.
                c if (c as u32) < 0x20 => return None,
                c => out.push(c),
            }
        }
    }

    /// Read exactly four hex digits as a code unit.
    fn hex4(&mut self) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..4 {
            v = v * 16 + self.bump()?.to_digit(16)?;
        }
        Some(v)
    }

    fn array(&mut self) -> Option<Json> {
        self.bump(); // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(']') {
            self.bump();
            return Some(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_ws();
            match self.bump()? {
                ',' => self.skip_ws(),
                ']' => return Some(Json::Array(items)),
                _ => return None,
            }
        }
    }

    fn object(&mut self) -> Option<Json> {
        self.bump(); // '{'
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek() == Some('}') {
            self.bump();
            return Some(Json::Object(pairs));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some('"') {
                return None;
            }
            let key = self.string()?;
            self.skip_ws();
            if self.bump() != Some(':') {
                return None;
            }
            let val = self.value()?;
            pairs.push((key, val));
            self.skip_ws();
            match self.bump()? {
                ',' => {}
                '}' => return Some(Json::Object(pairs)),
                _ => return None,
            }
        }
    }
}

/// Remove ```-fenced code blocks the model may add despite instructions.
pub(crate) fn strip_fences(s: &str) -> String {
    let mut lines: Vec<&str> = s.lines().collect();
    if lines.first().map(|l| l.trim_start().starts_with("```")) == Some(true) {
        lines.remove(0);
    }
    if lines.last().map(|l| l.trim().starts_with("```")) == Some(true) {
        lines.pop();
    }
    lines.join("\n")
}

/// Encode a Rust string as a JSON string literal (including surrounding quotes).
fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// When an API error looks like an unknown/unavailable model, return a hint
/// pointing at `CAD_AI_MODEL` and the endpoint's model list; empty otherwise.
/// This is the common failure on a proxy/gateway whose model names differ from
/// the default (e.g. it serves `claude-sonnet-4-5` but not `claude-sonnet-5-5`).
fn model_hint(err: &str, model: &str, models_url: &str) -> String {
    let low = err.to_ascii_lowercase();
    let about_model = low.contains("model")
        && (low.contains("not available")
            || low.contains("not found")
            || low.contains("notfound")
            || low.contains("does not exist")
            || low.contains("unknown model"));
    if about_model {
        format!(
            "\n  → the endpoint doesn't serve model '{model}'. Set CAD_AI_MODEL to one it does \
             (list them at {models_url}), e.g. `export CAD_AI_MODEL=<id>`."
        )
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_hint_fires_on_unavailable_model() {
        let h = model_hint(
            "Model claude-sonnet-5-5 is not available.",
            "claude-sonnet-5-5",
            "http://127.0.0.1:3030/v1/models",
        );
        assert!(h.contains("CAD_AI_MODEL"), "hint names the env var: {h}");
        assert!(h.contains("claude-sonnet-5-5"), "hint names the model");
        assert!(h.contains("/v1/models"), "hint points at the model list");
    }

    #[test]
    fn model_hint_silent_on_unrelated_errors() {
        assert!(model_hint("rate limit exceeded", "m", "u").is_empty());
        assert!(model_hint("invalid x-api-key", "m", "u").is_empty());
    }

    // ---- json_string -----------------------------------------------------

    #[test]
    fn json_string_wraps_in_quotes() {
        assert_eq!(json_string("hi"), "\"hi\"");
        assert_eq!(json_string(""), "\"\"");
    }

    #[test]
    fn json_string_escapes_quote_and_backslash() {
        assert_eq!(json_string("a\"b"), "\"a\\\"b\"");
        assert_eq!(json_string("a\\b"), "\"a\\\\b\"");
        // A literal backslash-then-quote must escape each independently.
        assert_eq!(json_string("\\\""), "\"\\\\\\\"\"");
    }

    #[test]
    fn json_string_escapes_whitespace_controls() {
        assert_eq!(json_string("a\nb"), "\"a\\nb\"");
        assert_eq!(json_string("a\rb"), "\"a\\rb\"");
        assert_eq!(json_string("a\tb"), "\"a\\tb\"");
    }

    #[test]
    fn json_string_escapes_other_control_chars_as_u() {
        // NUL, SOH, and the unit separator (0x1f) all become \u00xx.
        assert_eq!(json_string("\u{0}"), "\"\\u0000\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
        assert_eq!(json_string("\u{1f}"), "\"\\u001f\"");
    }

    #[test]
    fn json_string_passes_unicode_through_unescaped() {
        // Printable non-ASCII (>= 0x20) is emitted verbatim (valid JSON).
        assert_eq!(json_string("café"), "\"café\"");
        assert_eq!(json_string("a😀b"), "\"a😀b\"");
    }

    #[test]
    fn json_string_output_roundtrips_through_our_reader() {
        for s in ["plain", "a\"b\\c", "line1\nline2\t\u{1}", "café 😀"] {
            let encoded = json_string(s);
            assert_eq!(
                Json::parse(&encoded),
                Some(Json::Str(s.to_string())),
                "{s:?}"
            );
        }
    }

    // ---- strip_fences ----------------------------------------------------

    #[test]
    fn strip_fences_removes_plain_fence() {
        assert_eq!(strip_fences("```\ncircle 5\n```"), "circle 5");
    }

    #[test]
    fn strip_fences_removes_language_tagged_opening_fence() {
        assert_eq!(strip_fences("```caliper\ncircle 5\n```"), "circle 5");
    }

    #[test]
    fn strip_fences_leaves_unfenced_text_untouched() {
        assert_eq!(strip_fences("circle 5\nrender"), "circle 5\nrender");
    }

    #[test]
    fn strip_fences_handles_only_opening_or_only_closing() {
        assert_eq!(strip_fences("```\ncircle 5"), "circle 5");
        assert_eq!(strip_fences("circle 5\n```"), "circle 5");
    }

    #[test]
    fn strip_fences_tolerates_leading_indent_on_fence() {
        assert_eq!(strip_fences("   ```\ncircle 5\n```"), "circle 5");
    }

    // ---- JSON reader -----------------------------------------------------

    #[test]
    fn reader_parses_nested_structures() {
        let v = Json::parse(r#"{"a":[1,2,{"b":"c"}],"d":null}"#).unwrap();
        assert_eq!(
            v.get("a")
                .and_then(|a| a.index(2))
                .and_then(|o| o.get("b"))
                .and_then(Json::as_str),
            Some("c")
        );
    }

    #[test]
    fn reader_decodes_unicode_and_surrogate_escapes() {
        assert_eq!(
            Json::parse(r#""caf\u00e9""#),
            Some(Json::Str("café".to_string()))
        );
        // A surrogate pair for U+1F600 😀.
        assert_eq!(
            Json::parse(r#""\ud83d\ude00""#),
            Some(Json::Str("😀".to_string()))
        );
    }

    #[test]
    fn reader_rejects_malformed_input() {
        assert_eq!(Json::parse(""), None);
        assert_eq!(Json::parse("{"), None);
        assert_eq!(Json::parse(r#"{"a":}"#), None);
        assert_eq!(Json::parse("[1,2,]"), None);
        assert_eq!(Json::parse(r#""lone\ud83d""#), None); // unpaired surrogate
        assert_eq!(Json::parse(r#"{"a":1} trailing"#), None); // trailing garbage
        assert_eq!(Json::parse("not json at all"), None);
    }

    #[test]
    fn reader_ignores_surrounding_whitespace() {
        assert_eq!(Json::parse("  \n\t{}\n "), Some(Json::Object(vec![])));
    }

    // ---- parse_chat_response --------------------------------------------

    #[test]
    fn parse_response_extracts_assistant_text() {
        let r = parse_chat_response(r#"{"content":[{"type":"text","text":"circle 5"}]}"#);
        assert_eq!(r, ChatResponse::Text("circle 5".to_string()));
    }

    #[test]
    fn parse_response_strips_fences_from_text() {
        let r = parse_chat_response(r#"{"content":[{"text":"```\ncircle 5\n```"}]}"#);
        assert_eq!(r, ChatResponse::Text("circle 5".to_string()));
    }

    #[test]
    fn parse_response_reads_anthropic_error_object() {
        let r = parse_chat_response(r#"{"error":{"type":"x","message":"bad request"}}"#);
        assert_eq!(r, ChatResponse::ApiError("bad request".to_string()));
    }

    #[test]
    fn parse_response_reads_bare_error_string() {
        let r = parse_chat_response(r#"{"error":"upstream down"}"#);
        assert_eq!(r, ChatResponse::ApiError("upstream down".to_string()));
    }

    #[test]
    fn parse_response_reads_top_level_message() {
        let r = parse_chat_response(r#"{"message":"gateway timeout"}"#);
        assert_eq!(r, ChatResponse::ApiError("gateway timeout".to_string()));
    }

    #[test]
    fn parse_response_empty_text_is_not_success() {
        // Blank text falls through; with no error field it's unrecognized.
        let r = parse_chat_response(r#"{"content":[{"text":"   "}]}"#);
        assert_eq!(r, ChatResponse::Unrecognized);
    }

    #[test]
    fn parse_response_garbage_is_unrecognized() {
        assert_eq!(parse_chat_response("not json"), ChatResponse::Unrecognized);
        assert_eq!(parse_chat_response(""), ChatResponse::Unrecognized);
        assert_eq!(parse_chat_response("{}"), ChatResponse::Unrecognized);
    }

    #[test]
    fn parse_response_prefers_text_over_error() {
        // If both are present, a usable reply wins.
        let r = parse_chat_response(r#"{"content":[{"text":"ok"}],"error":{"message":"ignored"}}"#);
        assert_eq!(r, ChatResponse::Text("ok".to_string()));
    }

    // ---- curl config -----------------------------------------------------

    #[test]
    fn curl_conf_escape_neutralizes_quotes_and_backslashes() {
        assert_eq!(curl_conf_escape("plain"), "plain");
        assert_eq!(curl_conf_escape(r#"a"b"#), r#"a\"b"#);
        assert_eq!(curl_conf_escape(r"a\b"), r"a\\b");
    }

    #[test]
    fn curl_config_file_is_private_and_deleted_on_drop() {
        use std::os::unix::fs::PermissionsExt;

        let path;
        {
            let cfg = CurlConfig::new(&["x-api-key: secret-key-value".to_string()]).unwrap();
            path = cfg.path().clone();
            let meta = std::fs::metadata(&path).unwrap();
            assert_eq!(meta.permissions().mode() & 0o777, 0o600, "file is 0600");
            let contents = std::fs::read_to_string(&path).unwrap();
            assert_eq!(contents, "header = \"x-api-key: secret-key-value\"\n");
        }
        // Dropping the guard removes the file.
        assert!(!path.exists(), "config file deleted after drop");
    }
}

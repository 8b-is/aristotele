//! Pure `std::net` HTTP/1.1 parser, response builder, SSE formatter, and OpenAI client.

use crate::json::JsonValue;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

const MAX_HTTP_HEADER_BYTES: usize = 64 * 1024;
const MAX_HTTP_BODY_BYTES: usize = 8 * 1024 * 1024;
const MAX_HTTP_HEADERS: usize = 128;

const STUDIO_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' https://www.gstatic.com https://www.google.com https://www.gstatic.com/recaptcha/ https://apis.google.com https://cdn.jsdelivr.net; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https://*.googleusercontent.com; media-src 'self' blob: data:; worker-src 'self' blob:; connect-src 'self' https://*.googleapis.com https://*.firebaseio.com https://*.firebaseapp.com https://*.gstatic.com https://www.google.com https://router.huggingface.co https://huggingface.co https://cdn.jsdelivr.net https://*.run.app http://127.0.0.1:8085 http://localhost:8085 http://127.0.0.1:8180 http://localhost:8180 http://127.0.0.1:9099 http://localhost:9099 http://127.0.0.1:8880 http://localhost:8880; frame-src https://www.google.com https://www.recaptcha.net https://*.firebaseapp.com https://accounts.google.com; font-src 'self' data:; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub status_text: &'static str,
    pub content_type: &'static str,
    pub extra_headers: Vec<(String, String)>,
    pub cors_origin: Option<String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn json(status: u16, val: &JsonValue) -> Self {
        Self {
            status,
            status_text: reason_phrase(status),
            content_type: "application/json; charset=utf-8",
            extra_headers: Vec::new(),
            cors_origin: None,
            body: val.to_json_string().into_bytes(),
        }
    }

    pub fn html(status: u16, body: &str) -> Self {
        Self {
            status,
            status_text: reason_phrase(status),
            content_type: "text/html; charset=utf-8",
            extra_headers: vec![
                ("Cache-Control".to_string(), "no-cache".to_string()),
                ("Content-Security-Policy".to_string(), STUDIO_CSP.to_string()),
            ],
            cors_origin: None,
            body: body.as_bytes().to_vec(),
        }
    }

    pub fn sse(body: String) -> Self {
        Self {
            status: 200,
            status_text: "OK",
            content_type: "text/event-stream; charset=utf-8",
            extra_headers: vec![("Cache-Control".to_string(), "no-cache".to_string())],
            cors_origin: None,
            body: body.into_bytes(),
        }
    }

    pub fn empty(status: u16) -> Self {
        Self {
            status,
            status_text: reason_phrase(status),
            content_type: "text/plain; charset=utf-8",
            extra_headers: Vec::new(),
            cors_origin: None,
            body: Vec::new(),
        }
    }

    pub fn bytes(status: u16, content_type: &'static str, body: Vec<u8>) -> Self {
        Self {
            status,
            status_text: reason_phrase(status),
            content_type,
            extra_headers: Vec::new(),
            cors_origin: None,
            body,
        }
    }

    pub fn with_cors_origin(mut self, origin: impl Into<String>) -> Self {
        let clean = sanitize_header_value(&origin.into());
        if !clean.is_empty() {
            self.cors_origin = Some(clean);
        }
        self
    }

    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        let k = sanitize_header_value(&name.into());
        let v = sanitize_header_value(&value.into());
        if !k.is_empty() {
            self.extra_headers.push((k, v));
        }
        self
    }

    pub fn write_to_stream(&self, stream: &mut TcpStream) -> io::Result<()> {
        let has_cache_ctl = self
            .extra_headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("cache-control"));
        let mut head = format!(
            "HTTP/1.1 {} {}\r\n\
Content-Type: {}\r\n\
Content-Length: {}\r\n\
X-Content-Type-Options: nosniff\r\n\
X-Frame-Options: DENY\r\n\
Referrer-Policy: no-referrer\r\n",
            self.status,
            self.status_text,
            self.content_type,
            self.body.len(),
        );
        if !has_cache_ctl {
            head.push_str("Cache-Control: no-store\r\n");
        }
        if let Some(ref origin) = self.cors_origin {
            head.push_str("Access-Control-Allow-Origin: ");
            head.push_str(&sanitize_header_value(origin));
            head.push_str("\r\nVary: Origin\r\n\
Access-Control-Allow-Headers: Content-Type, Authorization, X-Aristotele-Token\r\n\
Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n");
        }
        head.push_str("Connection: close\r\n");
        for (k, v) in &self.extra_headers {
            head.push_str(&sanitize_header_value(k));
            head.push_str(": ");
            head.push_str(&sanitize_header_value(v));
            head.push_str("\r\n");
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes())?;
        if !self.body.is_empty() {
            stream.write_all(&self.body)?;
        }
        stream.flush()
    }
}

fn sanitize_header_value(s: &str) -> String {
    s.chars()
        .filter(|&c| c != '\r' && c != '\n' && c != '\0')
        .collect()
}

pub const fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}

/// Read a single bounded HTTP/1.1 request from an accepted TCP stream.
pub fn read_http_request(stream: &mut TcpStream) -> io::Result<HttpRequest> {
    let mut buf = Vec::with_capacity(2048);
    let mut tmp = [0u8; 2048];
    let header_end;

    loop {
        if let Some(idx) = find_crlfcrlf(&buf) {
            header_end = idx;
            break;
        }
        if buf.len() >= MAX_HTTP_HEADER_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HTTP header exceeds limit",
            ));
        }
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "client closed before completing HTTP headers",
            ));
        }
        buf.extend_from_slice(&tmp[..n]);
    }

    let head_str = std::str::from_utf8(&buf[..header_end])
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "non-UTF8 HTTP headers"))?;
    let mut lines = head_str.split("\r\n");
    let req_line = lines
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing HTTP request line"))?;

    let mut req_parts = req_line.split_whitespace();
    let method = req_parts
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing HTTP method"))?
        .to_string();
    let raw_target = req_parts
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing HTTP path"))?;
    let (path, query) = match raw_target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (raw_target.to_string(), String::new()),
    };

    let mut headers = Vec::new();
    let mut content_length: Option<usize> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if headers.len() >= MAX_HTTP_HEADERS {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "too many HTTP headers",
                ));
            }
            let key = k.trim().to_string();
            let val = v.trim().to_string();
            if key.eq_ignore_ascii_case("Transfer-Encoding") {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Transfer-Encoding is not supported",
                ));
            }
            if key.eq_ignore_ascii_case("Content-Length") {
                if content_length.is_some() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "duplicate Content-Length header",
                    ));
                }
                let parsed_len = val.parse::<usize>().map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "invalid Content-Length")
                })?;
                content_length = Some(parsed_len);
            }
            headers.push((key, val));
        }
    }
    let content_length = content_length.unwrap_or(0);

    if content_length > MAX_HTTP_BODY_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Content-Length exceeds 8 MiB limit",
        ));
    }

    let body_start = header_end + 4;
    let mut body = Vec::with_capacity(content_length);
    if buf.len() > body_start {
        let take = content_length.min(buf.len() - body_start);
        body.extend_from_slice(&buf[body_start..body_start + take]);
    }
    while body.len() < content_length {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "truncated HTTP request body",
            ));
        }
        let need = content_length - body.len();
        body.extend_from_slice(&tmp[..need.min(n)]);
    }

    Ok(HttpRequest {
        method,
        path,
        query,
        headers,
        body,
    })
}

fn find_crlfcrlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Format an OpenAI-compatible `text/event-stream` response cleanly in chunks + `[DONE]`.
pub fn format_openai_sse_chunks(
    completion_id: &str,
    model: &str,
    created: u64,
    content: &str,
) -> String {
    let mut out = String::new();
    let chunk_chars = 64usize;
    let mut cur = String::new();
    for ch in content.chars() {
        cur.push(ch);
        if cur.len() >= chunk_chars {
            let frame = sse_chunk_json(completion_id, model, created, Some(&cur), false);
            out.push_str("data: ");
            out.push_str(&frame);
            out.push_str("\n\n");
            cur.clear();
        }
    }
    if !cur.is_empty() || content.is_empty() {
        let frame = sse_chunk_json(completion_id, model, created, Some(&cur), false);
        out.push_str("data: ");
        out.push_str(&frame);
        out.push_str("\n\n");
    }
    let finish = sse_chunk_json(completion_id, model, created, None, true);
    out.push_str("data: ");
    out.push_str(&finish);
    out.push_str("\n\n");
    out.push_str("data: [DONE]\n\n");
    out
}

fn sse_chunk_json(
    completion_id: &str,
    model: &str,
    created: u64,
    delta_content: Option<&str>,
    finished: bool,
) -> String {
    let delta = match delta_content {
        Some(txt) => JsonValue::obj(vec![
            ("role", JsonValue::Str("assistant".to_string())),
            ("content", JsonValue::Str(txt.to_string())),
        ]),
        None => JsonValue::obj(vec![]),
    };
    let finish_reason = if finished {
        JsonValue::Str("stop".to_string())
    } else {
        JsonValue::Null
    };
    let chunk = JsonValue::obj(vec![
        ("id", JsonValue::Str(completion_id.to_string())),
        ("object", JsonValue::Str("chat.completion.chunk".to_string())),
        ("created", JsonValue::Int(created as i64)),
        ("model", JsonValue::Str(model.to_string())),
        (
            "choices",
            JsonValue::Arr(vec![JsonValue::obj(vec![
                ("index", JsonValue::Int(0)),
                ("delta", delta),
                ("finish_reason", finish_reason),
            ])]),
        ),
    ]);
    chunk.to_json_string()
}

/// Pure-std HTTP/1.1 client for OpenAI-compatible local/LAN endpoints
/// (Osaurus `127.0.0.1:1337`, Ollama `127.0.0.1:11434`, llama.cpp, `a6000.8b.is`).
pub struct CoopOpenAiClient {
    host: String,
    port: u16,
    base_path: String,
    api_key: Option<String>,
    timeout: Duration,
}

impl CoopOpenAiClient {
    /// Parse an HTTP base URL like `http://127.0.0.1:11434/v1` or `http://192.168.1.50:8000`.
    pub fn from_base_url(base_url: &str, api_key: Option<String>) -> Result<Self, String> {
        let trimmed = base_url.trim().trim_end_matches('/');
        if trimmed.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
            return Err("invalid control character in OpenAI base URL".to_string());
        }
        if let Some(ref k) = api_key
            && k.chars().any(|c| matches!(c, '\r' | '\n' | '\0'))
        {
            return Err("invalid control character in API key".to_string());
        }
        if trimmed.starts_with("https://") {
            return Err("zero-dep OpenAI HTTP client supports plaintext http:// endpoints (e.g. Ollama, Osaurus, LAN a6000.8b.is, or local TLS proxy)".to_string());
        }
        let rest = trimmed
            .strip_prefix("http://")
            .ok_or_else(|| format!("expected http:// URL, got {base_url}"))?;

        let (authority, base_path) = match rest.split_once('/') {
            Some((auth, path)) => (auth, format!("/{}", path.trim_matches('/'))),
            None => (rest, "/v1".to_string()),
        };
        let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
            let port = p
                .parse::<u16>()
                .map_err(|_| format!("invalid port in URL: {authority}"))?;
            (h.to_string(), port)
        } else {
            (authority.to_string(), 80)
        };
        if host.is_empty() || host.chars().any(|c| c.is_whitespace()) {
            return Err("invalid or empty host in OpenAI URL".to_string());
        }

        Ok(Self {
            host,
            port,
            base_path,
            api_key,
            timeout: Duration::from_secs(30),
        })
    }

    pub fn chat_completion(&self, model: &str, prompt: &str) -> Result<String, String> {
        self.chat_completion_messages(model, "", &[], prompt)
    }

    pub fn chat_completion_messages(
        &self,
        model: &str,
        system_context: &str,
        history: &[(String, String)],
        prompt: &str,
    ) -> Result<String, String> {
        let mut msgs = Vec::new();
        if !system_context.trim().is_empty() {
            msgs.push(JsonValue::obj(vec![
                ("role", JsonValue::Str("system".to_string())),
                ("content", JsonValue::Str(system_context.to_string())),
            ]));
        }
        for (role, content) in history {
            if !content.trim().is_empty() {
                let norm_role = if role == "assistant" {
                    "assistant"
                } else {
                    "user"
                };
                msgs.push(JsonValue::obj(vec![
                    ("role", JsonValue::Str(norm_role.to_string())),
                    ("content", JsonValue::Str(content.clone())),
                ]));
            }
        }
        msgs.push(JsonValue::obj(vec![
            ("role", JsonValue::Str("user".to_string())),
            ("content", JsonValue::Str(prompt.to_string())),
        ]));

        let payload = JsonValue::obj(vec![
            ("model", JsonValue::Str(model.to_string())),
            ("stream", JsonValue::Bool(false)),
            ("messages", JsonValue::Arr(msgs)),
        ]);
        let body = payload.to_json_string();
        let path = format!("{}/chat/completions", self.base_path.trim_end_matches('/'));
        let resp = self.post_json(&path, &body)?;
        let parsed = JsonValue::parse(&resp)
            .map_err(|e| format!("invalid OpenAI JSON response: {e}"))?;

        if let Some(content) = parsed
            .get("choices")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|c0| c0.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|v| v.as_str())
        {
            Ok(content.to_string())
        } else if let Some(err_msg) = parsed
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|v| v.as_str())
        {
            Err(format!("upstream LLM error: {err_msg}"))
        } else {
            Err("OpenAI response missing choices[0].message.content".to_string())
        }
    }

    pub fn post_json(&self, path: &str, json_body: &str) -> Result<String, String> {
        let (_status, decoded) = self.post_raw_bytes(path, json_body)?;
        String::from_utf8(decoded).map_err(|_| "non-UTF8 HTTP response body".to_string())
    }

    /// POST JSON to an HTTP/1.1 endpoint and return `(status_code, decoded_body_bytes)`.
    pub fn post_raw_bytes(&self, path: &str, json_body: &str) -> Result<(u16, Vec<u8>), String> {
        if path.chars().any(|c| matches!(c, '\r' | '\n' | '\0') || c.is_whitespace()) {
            return Err("invalid HTTP request path".to_string());
        }
        let addr = format!("{}:{}", self.host, self.port);
        let mut stream = TcpStream::connect(&addr)
            .map_err(|e| format!("failed connecting to {addr}: {e}"))?;
        let _ = stream.set_read_timeout(Some(self.timeout));
        let _ = stream.set_write_timeout(Some(self.timeout));

        let mut req = format!(
            "POST {path} HTTP/1.1\r\n\
Host: {addr}\r\n\
Content-Type: application/json\r\n\
X-Aristotele-Internal: 1\r\n\
Content-Length: {}\r\n\
Connection: close\r\n",
            json_body.len()
        );
        if let Some(key) = &self.api_key {
            req.push_str("Authorization: Bearer ");
            req.push_str(&sanitize_header_value(key));
            req.push_str("\r\n");
        }
        req.push_str("\r\n");
        req.push_str(json_body);

        stream
            .write_all(req.as_bytes())
            .map_err(|e| format!("failed sending request to {addr}: {e}"))?;
        let _ = stream.flush();

        let mut raw = Vec::new();
        stream
            .take((MAX_HTTP_BODY_BYTES + MAX_HTTP_HEADER_BYTES) as u64)
            .read_to_end(&mut raw)
            .map_err(|e| format!("failed reading response from {addr}: {e}"))?;

        let header_end = find_crlfcrlf(&raw)
            .ok_or_else(|| "malformed HTTP response (missing header separator)".to_string())?;
        let head = std::str::from_utf8(&raw[..header_end])
            .map_err(|_| "non-UTF8 HTTP response headers".to_string())?;
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(500);
        let body_bytes = &raw[header_end + 4..];

        let is_chunked = head.lines().any(|line| {
            line.to_ascii_lowercase().contains("transfer-encoding")
                && line.to_ascii_lowercase().contains("chunked")
        });
        let decoded = if is_chunked {
            decode_chunked_body(body_bytes)?
        } else {
            body_bytes.to_vec()
        };
        Ok((status, decoded))
    }
}

fn decode_chunked_body(mut bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    while let Some(pos) = bytes.windows(2).position(|w| w == b"\r\n") {
        let size_line = std::str::from_utf8(&bytes[..pos])
            .map_err(|_| "invalid chunk size encoding".to_string())?;
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len = usize::from_str_radix(hex_part, 16)
            .map_err(|_| format!("invalid chunk length '{hex_part}'"))?;
        bytes = &bytes[pos + 2..];
        if chunk_len == 0 {
            break;
        }
        if bytes.len() < chunk_len {
            return Err("truncated chunked HTTP response".to_string());
        }
        out.extend_from_slice(&bytes[..chunk_len]);
        bytes = &bytes[chunk_len..];
        if bytes.starts_with(b"\r\n") {
            bytes = &bytes[2..];
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_decoder_and_sse_formatter() {
        let chunked = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        let decoded = decode_chunked_body(chunked).unwrap();
        assert_eq!(decoded, b"hello world");

        let sse = format_openai_sse_chunks("chatcmpl-1", "aristotele-beehive", 100, "hi!");
        assert!(sse.contains("data: {\"id\":\"chatcmpl-1\""));
        assert!(sse.contains("data: [DONE]"));
    }

    #[test]
    fn http_hardening_rejects_smuggling_crlf_and_emits_security_headers() {
        assert!(CoopOpenAiClient::from_base_url("http://127.0.0.1:11434/v1\r\nEvil: 1", None).is_err());
        assert!(CoopOpenAiClient::from_base_url("http://127.0.0.1:11434/v1", Some("bad\nkey".to_string())).is_err());

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let t1 = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let err = read_http_request(&mut s).unwrap_err();
            assert!(err.to_string().contains("duplicate Content-Length"));

            let (mut s2, _) = listener.accept().unwrap();
            let err2 = read_http_request(&mut s2).unwrap_err();
            assert!(err2.to_string().contains("Transfer-Encoding"));

            let (mut s3, _) = listener.accept().unwrap();
            let _ = read_http_request(&mut s3).unwrap();
            let resp = HttpResponse::html(200, "<html></html>")
                .with_cors_origin("http://127.0.0.1:1337")
                .with_header("X-Custom", "ok\r\nInjected: bad");
            resp.write_to_stream(&mut s3).unwrap();
        });

        let mut c1 = TcpStream::connect(addr).unwrap();
        c1.write_all(b"POST /v1/chat HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 2\r\nContent-Length: 4\r\n\r\nhi").unwrap();
        drop(c1);

        let mut c2 = TcpStream::connect(addr).unwrap();
        c2.write_all(b"POST /v1/chat HTTP/1.1\r\nHost: 127.0.0.1\r\nTransfer-Encoding: chunked\r\n\r\n").unwrap();
        drop(c2);

        let mut c3 = TcpStream::connect(addr).unwrap();
        c3.write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut raw_resp = String::new();
        c3.read_to_string(&mut raw_resp).unwrap();
        assert!(raw_resp.contains("X-Content-Type-Options: nosniff"));
        assert!(raw_resp.contains("X-Frame-Options: DENY"));
        assert!(raw_resp.contains("Referrer-Policy: no-referrer"));
        assert!(raw_resp.contains("Content-Security-Policy:"));
        assert!(raw_resp.contains("Access-Control-Allow-Origin: http://127.0.0.1:1337"));
        assert!(!raw_resp.contains("Access-Control-Allow-Origin: *"));
        assert!(!raw_resp.contains("\r\nInjected: bad"));

        t1.join().unwrap();
    }
}

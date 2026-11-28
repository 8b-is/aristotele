//! Bidirectional Model Context Protocol (MCP) JSON-RPC 2.0 server & stdio client.

use crate::json::JsonValue;
use crate::runtime::{AristoteleRuntime, hex_encode};
use crate::tools::BUILTIN_TOOLS;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Dispatch a single MCP JSON-RPC 2.0 request against [`AristoteleRuntime`].
/// Returns `None` for notifications that carry no `id`.
pub fn handle_mcp_request(runtime: &AristoteleRuntime, req: &JsonValue) -> Option<JsonValue> {
    let id = req.get("id").cloned();
    let method = match req.get("method").and_then(|m| m.as_str()) {
        Some(m) => m,
        None => {
            return id.map(|req_id| rpc_error(req_id, -32600, "missing JSON-RPC method"));
        }
    };
    let params = req.get("params");

    // Notifications without `id` require no response per JSON-RPC 2.0.
    if method.starts_with("notifications/") && id.is_none() {
        return None;
    }

    let req_id = id?;
    let resp = match method {
        "initialize" => rpc_ok(
            req_id,
            JsonValue::obj(vec![
                (
                    "protocolVersion",
                    JsonValue::Str(MCP_PROTOCOL_VERSION.to_string()),
                ),
                (
                    "capabilities",
                    JsonValue::obj(vec![
                        ("tools", JsonValue::obj(vec![])),
                        ("resources", JsonValue::obj(vec![])),
                    ]),
                ),
                (
                    "serverInfo",
                    JsonValue::obj(vec![
                        ("name", JsonValue::Str("aristotele".to_string())),
                        ("version", JsonValue::Str(env!("CARGO_PKG_VERSION").to_string())),
                    ]),
                ),
            ]),
        ),
        "ping" => rpc_ok(req_id, JsonValue::obj(vec![])),
        "tools/list" => {
            let mut tools = Vec::with_capacity(BUILTIN_TOOLS.len());
            for spec in BUILTIN_TOOLS {
                let schema = JsonValue::parse(spec.input_schema_json)
                    .unwrap_or_else(|_| JsonValue::obj(vec![]));
                tools.push(JsonValue::obj(vec![
                    ("name", JsonValue::Str(spec.name.to_string())),
                    (
                        "description",
                        JsonValue::Str(format!(
                            "[{}] {}",
                            spec.required_rung.as_str(),
                            spec.description
                        )),
                    ),
                    ("inputSchema", schema),
                ]));
            }
            rpc_ok(req_id, JsonValue::obj(vec![("tools", JsonValue::Arr(tools))]))
        }
        "tools/call" => {
            let p = match params {
                Some(v) => v,
                None => return Some(rpc_error(req_id, -32602, "missing tools/call params")),
            };
            let name = match p.get("name").and_then(|v| v.as_str()) {
                Some(n) => n,
                None => return Some(rpc_error(req_id, -32602, "missing tool name")),
            };
            let empty_args = JsonValue::obj(vec![]);
            let args = p.get("arguments").unwrap_or(&empty_args);
            match runtime.invoke_tool(name, args, None) {
                Ok(res) => rpc_ok(
                    req_id,
                    JsonValue::obj(vec![
                        (
                            "content",
                            JsonValue::Arr(vec![JsonValue::obj(vec![
                                ("type", JsonValue::Str("text".to_string())),
                                ("text", JsonValue::Str(res.output)),
                            ])]),
                        ),
                        ("isError", JsonValue::Bool(!res.allowed)),
                        (
                            "_meta",
                            JsonValue::obj(vec![
                                (
                                    "witness_seal",
                                    JsonValue::Str(hex_encode(&res.witness_seal)),
                                ),
                                ("audit_head", JsonValue::Str(hex_encode(&res.audit_head))),
                                (
                                    "world_state_hash",
                                    JsonValue::Str(hex_encode(&res.world_state_hash)),
                                ),
                            ]),
                        ),
                    ]),
                ),
                Err(err) => rpc_error(req_id, -32000, &err),
            }
        }
        "resources/list" => {
            let resources = JsonValue::Arr(vec![
                JsonValue::obj(vec![
                    ("uri", JsonValue::Str("sphist://ledger".to_string())),
                    ("name", JsonValue::Str("SPHIST/1 Audit Summary".to_string())),
                    ("mimeType", JsonValue::Str("application/json".to_string())),
                ]),
                JsonValue::obj(vec![
                    ("uri", JsonValue::Str("engram://table".to_string())),
                    ("name", JsonValue::Str("O(1) Engram Table".to_string())),
                    ("mimeType", JsonValue::Str("application/json".to_string())),
                ]),
                JsonValue::obj(vec![
                    ("uri", JsonValue::Str("memory://MEMORY.md".to_string())),
                    ("name", JsonValue::Str("Default Persistent Memory".to_string())),
                    ("mimeType", JsonValue::Str("text/markdown".to_string())),
                ]),
                JsonValue::obj(vec![
                    ("uri", JsonValue::Str("memory://USER.md".to_string())),
                    ("name", JsonValue::Str("User Profile".to_string())),
                    ("mimeType", JsonValue::Str("text/markdown".to_string())),
                ]),
                JsonValue::obj(vec![
                    ("uri", JsonValue::Str("memory://SOUL.md".to_string())),
                    ("name", JsonValue::Str("Aristotele Identity".to_string())),
                    ("mimeType", JsonValue::Str("text/markdown".to_string())),
                ]),
            ]);
            rpc_ok(req_id, JsonValue::obj(vec![("resources", resources)]))
        }
        "resources/read" => {
            let uri = params
                .and_then(|p| p.get("uri"))
                .and_then(|u| u.as_str())
                .unwrap_or("");
            match uri {
                "sphist://ledger" => match runtime.sphist_summary() {
                    Ok(sum) => {
                        let txt = JsonValue::obj(vec![
                            ("events", JsonValue::Int(sum.events as i64)),
                            ("committed_ops", JsonValue::Int(sum.committed_ops as i64)),
                            ("refused_ops", JsonValue::Int(sum.refused_ops as i64)),
                            ("collapse_count", JsonValue::Int(sum.collapse_count as i64)),
                            ("audit_head", JsonValue::Str(hex_encode(&sum.audit_head))),
                            (
                                "world_state_hash",
                                JsonValue::Str(hex_encode(&sum.world_state_hash)),
                            ),
                        ])
                        .to_json_string();
                        rpc_ok(
                            req_id,
                            JsonValue::obj(vec![(
                                "contents",
                                JsonValue::Arr(vec![JsonValue::obj(vec![
                                    ("uri", JsonValue::Str(uri.to_string())),
                                    ("mimeType", JsonValue::Str("application/json".to_string())),
                                    ("text", JsonValue::Str(txt)),
                                ])]),
                            )]),
                        )
                    }
                    Err(e) => rpc_error(req_id, -32000, &e),
                },
                "engram://table" => {
                    let txt = runtime.list_engrams_json().to_json_string();
                    rpc_ok(
                        req_id,
                        JsonValue::obj(vec![(
                            "contents",
                            JsonValue::Arr(vec![JsonValue::obj(vec![
                                ("uri", JsonValue::Str(uri.to_string())),
                                ("mimeType", JsonValue::Str("application/json".to_string())),
                                ("text", JsonValue::Str(txt)),
                            ])]),
                        )]),
                    )
                }
                "memory://MEMORY.md" | "memory://USER.md" | "memory://SOUL.md" => {
                    let doc = uri.trim_start_matches("memory://");
                    match runtime.read_memory_doc(doc) {
                        Ok(txt) => rpc_ok(
                            req_id,
                            JsonValue::obj(vec![(
                                "contents",
                                JsonValue::Arr(vec![JsonValue::obj(vec![
                                    ("uri", JsonValue::Str(uri.to_string())),
                                    ("mimeType", JsonValue::Str("text/markdown".to_string())),
                                    ("text", JsonValue::Str(txt)),
                                ])]),
                            )]),
                        ),
                        Err(e) => rpc_error(req_id, -32000, &e),
                    }
                }
                _ => rpc_error(req_id, -32602, &format!("unknown resource URI '{uri}'")),
            }
        }
        other => rpc_error(req_id, -32601, &format!("method not found: {other}")),
    };

    Some(resp)
}

/// Serve newline-delimited JSON-RPC 2.0 MCP over `stdin`/`stdout`.
pub fn run_mcp_stdio(runtime: &AristoteleRuntime) -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line_res in stdin.lock().lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match JsonValue::parse(trimmed) {
            Ok(req) => {
                if let Some(resp) = handle_mcp_request(runtime, &req) {
                    writeln!(out, "{}", resp.to_json_string())?;
                    out.flush()?;
                }
            }
            Err(err) => {
                let resp = rpc_error(JsonValue::Null, -32700, &format!("parse error: {err}"));
                writeln!(out, "{}", resp.to_json_string())?;
                out.flush()?;
            }
        }
    }
    Ok(())
}

/// Stdio MCP client for connecting Aristotele to external MCP servers (`smart-tree`, etc.).
pub struct McpStdioClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl McpStdioClient {
    pub fn connect(program: &str, args: &[String]) -> Result<Self, String> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("failed spawning MCP server '{program}': {e}"))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "failed opening child stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "failed opening child stdout".to_string())?;

        let mut client = Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        };

        let init_params = JsonValue::obj(vec![
            (
                "protocolVersion",
                JsonValue::Str(MCP_PROTOCOL_VERSION.to_string()),
            ),
            ("capabilities", JsonValue::obj(vec![])),
            (
                "clientInfo",
                JsonValue::obj(vec![
                    ("name", JsonValue::Str("aristotele-mcp-client".to_string())),
                    ("version", JsonValue::Str("0.1.0".to_string())),
                ]),
            ),
        ]);
        let _ = client.request("initialize", Some(init_params))?;
        client.notify("notifications/initialized")?;
        Ok(client)
    }

    pub fn notify(&mut self, method: &str) -> Result<(), String> {
        let msg = JsonValue::obj(vec![
            ("jsonrpc", JsonValue::Str("2.0".to_string())),
            ("method", JsonValue::Str(method.to_string())),
        ]);
        writeln!(self.stdin, "{}", msg.to_json_string())
            .map_err(|e| format!("MCP notify write failed: {e}"))?;
        self.stdin
            .flush()
            .map_err(|e| format!("MCP notify flush failed: {e}"))
    }

    pub fn request(&mut self, method: &str, params: Option<JsonValue>) -> Result<JsonValue, String> {
        let id = self.next_id;
        self.next_id += 1;
        let mut fields = vec![
            ("jsonrpc", JsonValue::Str("2.0".to_string())),
            ("id", JsonValue::Int(id)),
            ("method", JsonValue::Str(method.to_string())),
        ];
        if let Some(p) = params {
            fields.push(("params", p));
        }
        let msg = JsonValue::obj(fields);
        writeln!(self.stdin, "{}", msg.to_json_string())
            .map_err(|e| format!("MCP request write failed: {e}"))?;
        self.stdin
            .flush()
            .map_err(|e| format!("MCP request flush failed: {e}"))?;

        let mut line = String::new();
        let n = self
            .stdout
            .read_line(&mut line)
            .map_err(|e| format!("MCP response read failed: {e}"))?;
        if n == 0 {
            return Err("MCP server closed stdout unexpectedly".to_string());
        }
        let parsed = JsonValue::parse(line.trim())
            .map_err(|e| format!("invalid JSON-RPC response from server: {e}"))?;
        if let Some(err) = parsed.get("error") {
            return Err(format!("MCP server returned error: {}", err.to_json_string()));
        }
        Ok(parsed.get("result").cloned().unwrap_or(JsonValue::Null))
    }

    pub fn list_tools(&mut self) -> Result<JsonValue, String> {
        self.request("tools/list", None)
    }

    pub fn call_tool(&mut self, name: &str, arguments: JsonValue) -> Result<JsonValue, String> {
        let params = JsonValue::obj(vec![
            ("name", JsonValue::Str(name.to_string())),
            ("arguments", arguments),
        ]);
        self.request("tools/call", Some(params))
    }
}

impl Drop for McpStdioClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn rpc_ok(id: JsonValue, result: JsonValue) -> JsonValue {
    JsonValue::obj(vec![
        ("jsonrpc", JsonValue::Str("2.0".to_string())),
        ("id", id),
        ("result", result),
    ])
}

fn rpc_error(id: JsonValue, code: i64, message: &str) -> JsonValue {
    JsonValue::obj(vec![
        ("jsonrpc", JsonValue::Str("2.0".to_string())),
        ("id", id),
        (
            "error",
            JsonValue::obj(vec![
                ("code", JsonValue::Int(code)),
                ("message", JsonValue::Str(message.to_string())),
            ]),
        ),
    ])
}

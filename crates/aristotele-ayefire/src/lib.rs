//! `aristotele-ayefire`: OS-agnostic sovereign ingress, OpenAI-compatible HTTP/SSE server &
//! client, bidirectional MCP JSON-RPC 2.0, jailed workspace tools, and `SPHIST/1` runtime.

pub mod http;
pub mod json;
pub mod mcp;
pub mod runtime;
pub mod server;
pub mod tools;

pub use http::*;
pub use json::*;
pub use mcp::*;
pub use runtime::*;
pub use server::*;
pub use tools::*;

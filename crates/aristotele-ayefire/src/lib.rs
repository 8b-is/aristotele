//! `aristotele-ayefire`: OS-agnostic sovereign ingress, multi-protocol HTTP/SSE daemon
//! (OpenAI, Anthropic `/v1/messages`, MCP 2.0, A2A, Web Console), universal 22+ provider
//! router, persistent default memory (`MEMORY.md`/`USER.md`/`SOUL.md`), `8b-is` ecosystem
//! discovery, jailed workspace tools, and `SPHIST/1` runtime.

pub mod ecosystem;
pub mod http;
pub mod json;
pub mod mcp;
pub mod memory;
pub mod providers;
pub mod runtime;
pub mod server;
pub mod tools;

pub use ecosystem::*;
pub use http::*;
pub use json::*;
pub use mcp::*;
pub use memory::*;
pub use providers::*;
pub use runtime::*;
pub use server::*;
pub use tools::*;

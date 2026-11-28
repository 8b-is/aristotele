//! `aristotele-ayefire`: OS-agnostic sovereign ingress, multi-protocol HTTP/SSE daemon
//! (OpenAI, Anthropic `/v1/messages`, MCP 2.0, A2A, WebApp), universal 23+ provider
//! router, persistent default memory + connectors, `8b-is` ecosystem discovery, jailed
//! workspace tools, and `SPHIST/1` runtime.

pub mod ecosystem;
pub mod harness;
pub mod http;
pub mod json;
pub mod mcp;
pub mod memory;
pub mod palace;
pub mod providers;
pub mod runtime;
pub mod server;
pub mod sessions;
pub mod tools;
pub mod webapp;

pub use ecosystem::*;
pub use harness::*;
pub use http::*;
pub use json::*;
pub use mcp::*;
pub use memory::*;
pub use palace::*;
pub use providers::*;
pub use runtime::*;
pub use server::*;
pub use sessions::*;
pub use tools::*;
pub use webapp::*;

//! `riffle-mcp`: the MCP server (08). In M1 it holds only what M1 needs: the local endpoint,
//! opened **only** through `riffle_platform::PlatformServices` (REQ-PLT-03, 15 D6), and the
//! `riffle/status` request `riffle doctor` sends to the running app (REQ-PLT-23).
//!
//! This crate never depends on `riffle-send`, directly or transitively, and cannot construct
//! a `HumanCaller` (D32, D119, REQ-PLT-24); `tests/never_send.rs` and `tests/compile_fail/`
//! check both.

use std::path::Path;

use riffle_platform::{IpcListener, IpcStream, PlatformServices};

pub mod status;

// MCP tools reach mail only through riffle-provider's `Provider`, which has no send method.
use riffle_provider as _;

/// Opens the MCP socket (named pipe on Windows) at `path` through the platform layer.
pub fn listen(platform: &dyn PlatformServices, path: &Path) -> riffle_platform::Result<Box<dyn IpcListener>> {
    platform.ipc_listen(path)
}

/// Connects to a running Riffle's socket (the `riffle` CLI relay and `riffle doctor`).
pub fn connect(platform: &dyn PlatformServices, path: &Path) -> riffle_platform::Result<Box<dyn IpcStream>> {
    platform.ipc_connect(path)
}

//! `fini-mcp`: the MCP server (08). In M1 it holds only what M1 needs: the local endpoint,
//! opened **only** through `fini_platform::PlatformServices` (REQ-PLT-03, 15 D6), and the
//! `fini/status` request `fini doctor` sends to the running app (REQ-PLT-23).
//!
//! This crate never depends on `fini-send`, directly or transitively, and cannot construct
//! a `HumanCaller` (D32, D119, REQ-PLT-24); `tests/never_send.rs` and `tests/compile_fail/`
//! check both.

use std::path::Path;

use fini_platform::{IpcListener, IpcStream, PlatformServices};

pub mod status;

// MCP tools reach mail only through fini-provider's `Provider`, which has no send method.
use fini_provider as _;

/// Opens the MCP socket (named pipe on Windows) at `path` through the platform layer.
pub fn listen(platform: &dyn PlatformServices, path: &Path) -> fini_platform::Result<Box<dyn IpcListener>> {
    platform.ipc_listen(path)
}

/// Connects to a running Fini's socket (the `fini` CLI relay and `fini doctor`).
pub fn connect(platform: &dyn PlatformServices, path: &Path) -> fini_platform::Result<Box<dyn IpcStream>> {
    platform.ipc_connect(path)
}

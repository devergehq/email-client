//! riffle-render: the HTML sanitising and rendering pipeline, remote-content
//! blocking and dark-mode adaptation (04-reading-rendering; S1 spike in
//! docs/spikes/html-rendering.md).

pub mod css;
pub mod resources;
pub mod sanitize;
pub mod fetch;
pub mod net;
pub mod remote;
pub mod render;
pub mod darkmode;
pub mod links;
pub mod reader;
pub mod simplified;
pub mod export;
pub mod quarantine;
pub mod rawcache;
pub mod readstate;
pub mod thread;

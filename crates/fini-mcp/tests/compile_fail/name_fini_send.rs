// REQ-AGT-10 (c): fini-send is not in fini-mcp's dependency graph, so its send path cannot
// even be named.
use fini_send::GmailSendProvider;

fn main() {
    let _ = std::mem::size_of::<GmailSendProvider>();
}

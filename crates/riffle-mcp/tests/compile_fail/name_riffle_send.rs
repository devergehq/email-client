// REQ-AGT-10 (c): riffle-send is not in riffle-mcp's dependency graph, so its send path cannot
// even be named.
use riffle_send::GmailSendProvider;

fn main() {
    let _ = std::mem::size_of::<GmailSendProvider>();
}

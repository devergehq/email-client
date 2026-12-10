// REQ-AGT-10 (d): the Provider trait used by sync, labels and drafts has no send method.
fn attempt(provider: &dyn riffle_provider::Provider, msg: riffle_core::OutgoingMessage) {
    let _ = provider.send(msg);
}

fn main() {}

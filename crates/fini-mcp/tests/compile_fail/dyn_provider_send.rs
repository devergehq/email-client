// REQ-AGT-10 (d): the Provider trait used by sync, labels and drafts has no send method.
fn attempt(provider: &dyn fini_provider::Provider, msg: fini_core::OutgoingMessage) {
    let _ = provider.send(msg);
}

fn main() {}

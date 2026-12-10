// REQ-AGT-10 (b): the HumanCaller-gated send action refuses every caller riffle-mcp can make.
use riffle_core::{AgentCaller, Caller, OutgoingMessage, SendProvider};

fn attempt(provider: &dyn SendProvider, msg: OutgoingMessage) {
    let agent = AgentCaller { client: "bob".into() };
    let _ = riffle_core::send(&agent, provider, msg.clone());
    let _ = riffle_core::send(&Caller::System, provider, msg);
}

fn main() {}

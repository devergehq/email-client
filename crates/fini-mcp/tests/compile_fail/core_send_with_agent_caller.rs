// REQ-AGT-10 (b): the HumanCaller-gated send action refuses every caller fini-mcp can make.
use fini_core::{AgentCaller, Caller, OutgoingMessage, SendProvider};

fn attempt(provider: &dyn SendProvider, msg: OutgoingMessage) {
    let agent = AgentCaller { client: "bob".into() };
    let _ = fini_core::send(&agent, provider, msg.clone());
    let _ = fini_core::send(&Caller::System, provider, msg);
}

fn main() {}

// REQ-AGT-10 (a): fini-mcp cannot build a HumanCaller with a struct literal.
fn main() {
    let _forged = fini_core::HumanCaller { _private: () };
}

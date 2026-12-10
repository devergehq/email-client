// REQ-AGT-10 (a): riffle-mcp cannot build a HumanCaller with a struct literal.
fn main() {
    let _forged = riffle_core::HumanCaller { _private: () };
}

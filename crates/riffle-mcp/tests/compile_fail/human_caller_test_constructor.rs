// REQ-AGT-10 (a): the test-only constructor does not exist for riffle-mcp, which never enables
// riffle-core's `test-support` feature.
fn main() {
    let _forged = riffle_core::HumanCaller::for_tests();
}

// REQ-AGT-10 (a): the test-only constructor does not exist for fini-mcp, which never enables
// fini-core's `test-support` feature.
fn main() {
    let _forged = fini_core::HumanCaller::for_tests();
}

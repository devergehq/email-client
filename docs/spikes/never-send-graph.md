# S5 spike: the never-send crate graph

Roadmap M0 spike S5. Question: can Rust's type system and crate graph make "an agent sends mail" a compile error, not a policy (VISION; 15 D5; decisions D32, D119; 14 REQ-PLT-24; 08 REQ-AGT-10)?

**Answer: yes.** The guarantee rests on the crate graph, with the `HumanCaller` type as a second, weaker layer. Both are checked inside `cargo test`, so every CI job that runs the tests enforces them.

## The design as built

| Piece | Where | What it does |
|---|---|---|
| `SendProvider` | `riffle-core` (declaration only) | Every method takes `&HumanCaller` |
| `riffle_core::send` | `riffle-core` | The core send action, gated on `&HumanCaller` |
| `HumanCaller` | `riffle-core` | No public constructor, private field, not `Clone`. `claim()` returns `Some` once per process; riffle-app claims at startup (D119) |
| `GmailSendProvider` | `riffle-send` | The only `impl SendProvider` in the workspace |
| Reverse dependents of `riffle-send` | `riffle-app`, `riffle-sendd` | Nothing else may depend on it |
| `riffle-mcp`, `riffle-agent` | | Depend on `riffle-core`, `riffle-provider` and `riffle-platform`; never on `riffle-send` |

## The checks

All checks are in `crates/riffle-mcp/tests/never_send.rs`.

| Test | Checks | Fails when |
|---|---|---|
| `plt_24_agt_10_riffle_send_unreachable_from_mcp_and_agent` | `cargo tree -p riffle-mcp -e normal --prefix none`, and the same for `riffle-agent`, contain no `riffle-send` | Any crate either one reaches gains a `riffle-send` dependency |
| `plt_24_riffle_send_has_only_app_and_sendd_as_dependents` | `cargo tree --workspace -i riffle-send -e normal --depth 1` lists only `riffle-app` and `riffle-sendd` | Any other workspace crate depends on it directly |
| `plt_24_agt_10_send_provider_implemented_only_in_riffle_send` | Scans every workspace crate's `src/` for `impl … SendProvider for`, outside `riffle-send` and outside `#[cfg(test)]` modules | An `impl SendProvider` appears in, say, `riffle-gmail` |
| `plt_24_checks_fail_when_the_graph_is_broken` | Runs the three checkers on doctored inputs | Never: it proves the checkers catch violations. Inputs: `riffle-send` under `riffle-sync`, an extra reverse dependent, an `impl SendProvider` in a fake `riffle-gmail` |
| `plt_24_agt_10_mcp_cannot_forge_or_call_send` | `trybuild` compile-fail cases in `tests/compile_fail/` | A case starts compiling, or fails for a different reason (the `.stderr` snapshots pin the error) |

The compile-fail cases, against 08 REQ-AGT-10's list:

| Case | File | Pinned error |
|---|---|---|
| (a) struct literal | `human_caller_struct_literal.rs` | E0451 field `_private` of struct `HumanCaller` is private |
| (a) crate-private / test constructor | `human_caller_test_constructor.rs` | E0599 no associated function `for_tests` (riffle-mcp never enables `test-support`) |
| (b) gated send with an agent or system caller | `core_send_with_agent_caller.rs` | E0308 expected `&HumanCaller`, found `&AgentCaller` / `&Caller` |
| (c) naming `riffle_send` | `name_riffle_send.rs` | E0432 unresolved import `riffle_send` |
| (d) send on `dyn Provider` | `dyn_provider_send.rs` | E0599 no method named `send` found for reference `&dyn Provider` |

## Findings

1. **`HumanCaller::claim()` compiles anywhere.** D119 makes `claim()` public, so `riffle-mcp` *can* write `HumanCaller::claim()` and `riffle_core::send(&h, …)`. That compiles. At runtime it gets `None`, because the app claimed first. The compile-time guarantee therefore does not come from the type. It comes from the graph: with no `SendProvider` implementation reachable, there is nothing to pass as `provider`, and `riffle_send` cannot be named. This is why case (b) tests agent and system callers rather than "any value riffle-mcp can produce", and why the `cargo tree` and `impl SendProvider` scans carry the weight.
2. **`test-support` and feature unification.** `riffle-core`'s `test-support` feature (`HumanCaller::for_tests`) is enabled by `riffle-send`'s and `riffle-sendd`'s dev-dependencies. Under `cargo test --workspace` cargo unifies it into every test build, including `riffle-mcp`'s. trybuild builds its cases as a separate project from `riffle-mcp`'s own dependencies, which never enable the feature, so case (a2) holds. A normal `cargo build` never enables it.
3. **The `impl SendProvider` scan must skip unit-test modules.** `riffle-core` has a test-only `impl SendProvider for Recorder` in `send.rs`'s `#[cfg(test)]` module. It is not in the normal build, so the scan ignores `#[cfg(test)]` sections. A purely textual CI grep, as 14's Acceptance line words it, would flag that impl. The CI job is the Rust test, so it does not.
4. **Running `cargo tree` inside `cargo test` works** with `--offline`, no build lock and about 0.3 s per call. No separate CI script is needed.

## Open items

None for the graph. A related build note: `cargo check --target x86_64-pc-windows-msvc` (REQ-PLT-02) cannot build `ring` on a Mac without the MSVC SDK. Crates that use `reqwest` should select `rustls-tls` only for non-Windows targets and `native-tls` (schannel, no C build) on Windows, as `riffle-send` does.

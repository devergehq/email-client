Reviewer-session: 7ddc0869-41b6-4da8-9af2-7ce5d2202a8f
Reviewed: 07dfa073d644f6fbc9d1c9c967b1ae73b5e55102
Prior review: 93f07f6c-fccb-4ec6-8cb7-02a0ef2f5e50 at 709a430d1ddd74f8c0fc3577a8c76e9c5695a0fc
## Findings
- Status: closed — Brief coverage gap: principle 12 "A complete mail client, not a triage toy" plus REQ-USR-21 to REQ-USR-25, each with an Acceptance line naming its owning file (04, 05, 13, 06, 02).
- Status: closed — Agent scope: principle 8 and REQ-USR-11 now forbid send, forward, delete, filters, forwarding addresses, delegates and settings, define human-scheduled send as a human action ("automation" removed), and the Acceptance checks the MCP tool list, `tokeninfo` for no `gmail.settings.*` scope and no `users.settings.*` writer.
- Status: closed — REQ-USR-15 now forbids only achievement badges, streaks, scores and celebration animations and explicitly allows sidebar counts and the Dock badge (REQ-TRI-28, REQ-TRI-29).
- Status: open — REQ-USR-10: test conditions are now pinned (remote images blocked, no link clicked, no agent) and avatars, Gravatar, BIMI and favicons are prohibited (D18), but the allowed-host list still ends with "the update-feed host named in `14-platform-architecture.md`", and 14 names no host (it specifies Sparkle 2 and an EdDSA-signed appcast over HTTPS only; see REQ-PLT-14). The Acceptance cannot be run until one file names the exact appcast host; name it in 14 (or here) and cite it.
- Status: closed — REQ-USR-17 Acceptance now runs `cargo check --workspace --target x86_64-pc-windows-msvc` with stub Windows implementations of each platform trait and confines macOS-only crates to the macOS platform crate via `cargo tree`.
- Status: closed — Speed budgets: principle 5 cites REQ-USR-26 (cold launch ≤ 1.0 s), REQ-USR-27 (open thread ≤ 100 ms), REQ-USR-28 (palette ≤ 50 ms, search 200 ms local / 1.5 s server), each on a 50,000-message mailbox at p95 with its owning file named.
- Status: closed — Persona honesty: the identity table flags M365 client mail as outside the MVP; Limitations has rows for Gmail-only MVP and for a client admin refusing trust or consent, each with effect and fallback; REQ-USR-19 Acceptance names "Client A", a Google Workspace client with Trusted status and written consent.
- Status: closed — Limitations row 1 no longer promises a daily check; it now describes 03's possibly-critical scan, count line and Dock badge (REQ-TRI-38 to REQ-TRI-40), which 03 specifies.
## Verdict
Verdict: CHANGES

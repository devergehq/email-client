## What and why

<!-- One paragraph: what changes for Patrick, and why. -->

## Design gate

- [ ] `cargo test -p fini-app --test app parity` passes (structural parity)
- [ ] `bash scripts/design-gate.sh` passes (pixel gate), or CI's macos job does

> [!IMPORTANT]
> **Review flag: design gate files.** If this PR touches
> `docs/design/parity/thresholds.json` or `docs/design/parity/waivers.json`,
> it loosens or tightens the design gate. Say which entries change and why,
> and get a reviewer's explicit approval for each one. CI posts a warning on
> the PR when either file changes. Every waiver names the decision it waits
> on and when it expires; a threshold only goes up with a reason.

- [ ] This PR does not touch thresholds.json or waivers.json
- [ ] It does, and each changed entry is listed and justified below

## Checks

- [ ] `bash scripts/m1-check.sh` → RESULT=PASS
- [ ] `bash scripts/spec-check.sh` → PASS

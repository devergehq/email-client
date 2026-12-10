# Build ownership ledger (orchestrator)

| Worker (session) | Crates | Ids |
|---|---|---|
| build-core-store (bbea1689) | riffle-core, riffle-store | SEC (M1), google-half SEC-01/02/13, PLT-15, S3 spike |
| build-gmail-sync (0f468e9c) | riffle-provider, riffle-gmail, riffle-sync | PRV (M1), google-half PRV-07/08/09/17/19/20/34, PLT-16, PLT-18 |
| build-mime-render (52827da1) | riffle-mime, riffle-render | RDR (M1), google-half RDR-21, S1 spike; reader-view ids reported for the app wave |
| build-platform-send (324bd824) | riffle-platform, riffle-send, riffle-sendd, riffle-cli, riffle-mcp, riffle-agent, .github/ | PLT (M1) except 04/05/15/16/18, S5 spike |
| wave 2: triage-rules | riffle-triage, riffle-rules | TRI, AGT-23/24/25 |
| wave 2: app workers | riffle-app (split by module) | KEY, WIN, MNU, SET, APP, CMP, SRC, ATT, USR, PLT-04, PLT-05, reader views |

Manual evidence approved: 11 of 30. PLT-13, 27, 19, 20, 21, 22, 05 (VoiceOver part), 14, 06, 07, 11.

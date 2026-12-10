# Spike S3 — FTS5 inside SQLCipher

Roadmap M0 spike S3 (16-roadmap), decisions D39 and D60. Question: can the local search index live as SQLite FTS5 tables inside the SQLCipher store, encrypted with it, fast enough for M1?

**Answer: yes.** It is now riffle-store's search tables (`crates/riffle-store/src/search.rs`, schema v1 in `schema.rs`).

## What was built

- `rusqlite 0.43` with `bundled-sqlcipher`. On macOS the bundled SQLCipher uses **CommonCrypto** (`PRAGMA cipher_provider` = `commoncrypto`), so there is no OpenSSL dependency. Versions: SQLCipher 4.20.0 community, SQLite 3.54.1, `ENABLE_FTS5` compiled in (test `s3_spike_reports_cipher_provider_and_fts5`).
- Keying: a 256-bit random root key in the `SecretStore` (Keychain); the SQLCipher key is HKDF-SHA256-derived from it and passed as a raw key (`PRAGMA key = "x'…'"`), so SQLCipher's PBKDF2 step is skipped. WAL mode, `synchronous=NORMAL`, `secure_delete=ON`.
- `message_fts`: FTS5 over subject, from, to/cc, body text and extracted attachment text, `unicode61 remove_diacritics 2`. Its rowid is the message row's rowid, so a reindex or delete is a keyed lookup. It is written in the **same transaction** as the message row.
- `address_trigram`: FTS5 with the `trigram` tokenizer for recipient autocomplete (substring match, 3+ characters), deduplicated through a plain `addresses (account_id, address)` table.
- User text is quoted into FTS5 phrase terms, so `OR`, `NEAR(`, `"` in a query are inert.

## Results

Release build, Apple M2 Ultra, `cargo run --release -p riffle-store --example s3_bench -- 50000` (synthetic messages, ~600-byte bodies, 500 per transaction, everything encrypted as shipped):

| Messages | Index time | Per message | `riffle.db` | "invoice" (50 hits) | Two-word query | No match |
|---|---|---|---|---|---|---|
| 5,000 | 0.20 s | 40 µs | 7.7 MB | 2.4 ms | 1.0 ms | 0.04 ms |
| 50,000 | 2.5 s | 50 µs | 70 MB | 7.5 ms | 5.0–5.3 ms | 0.15 ms |

The 14 performance fixture is 50,000 cached messages, so search stays well inside interactive budgets on this machine. The CI-gated budgets (REQ-PLT-19/21/22) still need the `riffle-bench-m1` runner (M1, 8 GB), which this spike did not have.

## Pitfalls found

1. **An equality lookup on an FTS5 column is a full scan.** The first version deduplicated autocomplete addresses with `SELECT … FROM address_trigram WHERE address = ?` and deleted old index rows with `WHERE account_id = ? AND message_id = ?` (both UNINDEXED or tokenized columns). Indexing became quadratic: 5,000 messages did not finish in nine minutes. Keying `message_fts` by rowid and deduplicating through a normal table fixed it (40 µs per message).
2. **One transaction per message is fsync-bound.** Sync must write a page of messages per transaction (`Store::upsert_messages`). With WAL, `synchronous=NORMAL` is durable across app crashes; a power cut can lose the last commits, which sync re-fetches.
3. Wiping an account deletes `message_fts` rows by `account_id`, a full scan of the index; acceptable for a rare operation, followed by `VACUUM`.

## Security checks (tests in `crates/riffle-store/src/tests.rs`)

- `sec_05_store_is_sqlcipher_and_key_never_on_disk`: plain `sqlite3 riffle.db .tables` fails with "file is not a database"; no subject or body word appears in any file under the data directory; neither the root key nor the derived key (raw or hex) is on disk.
- `sec_38_plt_26_fts5_inside_sqlcipher`: MATCH finds subject, body and attachment text; after close, no indexed word appears in `riffle.db`, `-wal`, `-shm` or anywhere under the data and cache directories, and the data directory holds only `riffle.db*` and `writer.lock` (no index directory).
- `sec_28_29_30_wipe_account_and_report`: after a wipe, `MATCH` for a word only that account had returns nothing.

## Not covered

- Windows: `bundled-sqlcipher` there needs OpenSSL (`bundled-sqlcipher-vendored-openssl`); the REQ-PLT-02 Windows job will have to pick that feature by target.
- Ranking beyond bm25 and Gmail-style operators (`from:`, `has:attachment`) belong to 07's query layer.

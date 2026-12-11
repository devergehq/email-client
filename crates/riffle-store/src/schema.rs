//! Keyed connections and embedded migrations (14 REQ-PLT-15).

use crate::keys::StoreKeys;
use crate::StoreError;
use rusqlite::Connection;
use std::path::Path;

/// Migrations, applied in order; `PRAGMA user_version` records how many
/// have run. Append only: never edit a shipped migration.
pub const MIGRATIONS: &[&str] = &[
    // v1
    r#"
    CREATE TABLE accounts (
        id            TEXT PRIMARY KEY,
        email         TEXT NOT NULL,
        display_name  TEXT NOT NULL,
        provider      TEXT NOT NULL,
        ownership     TEXT NOT NULL CHECK (ownership IN ('mine','administered','client')),
        state_storage TEXT NOT NULL,
        screener_on   INTEGER NOT NULL
    );
    CREATE TABLE threads (
        account_id     TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        id             TEXT NOT NULL,
        subject        TEXT NOT NULL,
        class_override INTEGER,
        last_date_ms   INTEGER NOT NULL,
        PRIMARY KEY (account_id, id)
    );
    CREATE TABLE messages (
        account_id  TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        id          TEXT NOT NULL,
        thread_id   TEXT NOT NULL,
        rfc822_id   TEXT,
        from_addr   TEXT NOT NULL,
        reply_to    TEXT NOT NULL,
        to_addrs    TEXT NOT NULL,
        cc_addrs    TEXT NOT NULL,
        subject     TEXT NOT NULL,
        snippet     TEXT NOT NULL,
        date_ms     INTEGER NOT NULL,
        history_id  INTEGER,
        -- Authentication verdict computed at sync time (15 D4, REQ-SEC-14), JSON.
        auth        TEXT,
        PRIMARY KEY (account_id, id)
    );
    CREATE INDEX messages_thread ON messages(account_id, thread_id);
    CREATE INDEX messages_date ON messages(date_ms);
    CREATE TABLE message_labels (
        account_id TEXT NOT NULL,
        message_id TEXT NOT NULL,
        label      TEXT NOT NULL,
        PRIMARY KEY (account_id, message_id, label),
        FOREIGN KEY (account_id, message_id) REFERENCES messages(account_id, id) ON DELETE CASCADE
    );
    CREATE INDEX message_labels_label ON message_labels(label);
    CREATE TABLE snoozes (
        account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        thread_id  TEXT NOT NULL,
        until_ms   INTEGER NOT NULL,
        PRIMARY KEY (account_id, thread_id)
    );
    -- Durable outbox of idempotent label operations (14 REQ-PLT-16). The
    -- payload is riffle-sync's encoding of one operation.
    CREATE TABLE outbox (
        seq        INTEGER PRIMARY KEY AUTOINCREMENT,
        account_id TEXT NOT NULL,
        payload    BLOB NOT NULL,
        created_ms INTEGER NOT NULL
    );
    CREATE INDEX outbox_account ON outbox(account_id, seq);
    -- Per-account sync state (cursor, full-sync progress, send-as list,
    -- label names, …) as opaque values keyed by name.
    CREATE TABLE account_state (
        account_id TEXT NOT NULL,
        key        TEXT NOT NULL,
        value      BLOB NOT NULL,
        PRIMARY KEY (account_id, key)
    );
    -- Scheduled sends (05 send-later, decisions D33/D85), read by riffle-sendd.
    CREATE TABLE scheduled_sends (
        id          TEXT PRIMARY KEY,
        account_id  TEXT NOT NULL,
        provider    TEXT NOT NULL,
        draft_id    TEXT,
        thread_id   TEXT,
        rfc822      BLOB NOT NULL,
        due_at_ms   INTEGER NOT NULL,
        status      TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','sent','failed','overdue')),
        detail      TEXT,
        updated_ms  INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX scheduled_due ON scheduled_sends(status, due_at_ms);
    -- Event log entries written by riffle-sendd and the app.
    CREATE TABLE events (
        seq        INTEGER PRIMARY KEY AUTOINCREMENT,
        ts_ms      INTEGER NOT NULL,
        account_id TEXT,
        kind       TEXT NOT NULL,
        detail     TEXT NOT NULL
    );
    -- Remote-content allow choices (15 REQ-SEC-09).
    CREATE TABLE remote_content_allow (
        kind  TEXT NOT NULL CHECK (kind IN ('message','sender','domain')),
        value TEXT NOT NULL,
        PRIMARY KEY (kind, value)
    );
    -- Consent records for client accounts (15 REQ-SEC-25), JSON body.
    CREATE TABLE consent_records (
        account_id TEXT PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
        record     TEXT NOT NULL
    );
    -- Agent drafts queue (05 D8).
    CREATE TABLE agent_drafts (
        id         TEXT PRIMARY KEY,
        account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        client     TEXT NOT NULL,
        body       BLOB NOT NULL,
        created_ms INTEGER NOT NULL
    );
    -- Audit log (08, 15 REQ-SEC-23/31). account_id is kept, content and ids
    -- are redacted on wipe (REQ-SEC-29).
    CREATE TABLE audit (
        seq         INTEGER PRIMARY KEY AUTOINCREMENT,
        ts_ms       INTEGER NOT NULL,
        client      TEXT NOT NULL,
        tool        TEXT NOT NULL,
        account_id  TEXT,
        message_ids TEXT NOT NULL,
        before      TEXT NOT NULL,
        after       TEXT NOT NULL,
        outcome     TEXT NOT NULL,
        prev_hash   TEXT NOT NULL,
        hash        TEXT NOT NULL,
        redacted    INTEGER NOT NULL DEFAULT 0
    );
    -- Full-text index (07, decisions D39/D60): inside this encrypted file.
    -- rowid = messages.rowid, so reindex and delete are keyed lookups.
    CREATE VIRTUAL TABLE message_fts USING fts5(
        subject, from_text, to_text, body, attachment_text,
        account_id UNINDEXED, message_id UNINDEXED,
        tokenize = 'unicode61 remove_diacritics 2'
    );
    -- Known addresses per account; dedups the trigram table (an equality
    -- lookup on an FTS5 table is a full scan).
    CREATE TABLE addresses (
        account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        address    TEXT NOT NULL,
        PRIMARY KEY (account_id, address)
    );
    -- Trigram autocomplete over addresses (07).
    CREATE VIRTUAL TABLE address_trigram USING fts5(
        address, display_name, account_id UNINDEXED,
        tokenize = 'trigram'
    );
    "#,
    // v2: attachment metadata (06 "Model"), recorded at sync from the
    // message structure so the library and search work before download.
    r#"
    CREATE TABLE attachments (
        id            TEXT PRIMARY KEY,
        account_id    TEXT NOT NULL,
        message_id    TEXT NOT NULL,
        thread_id     TEXT NOT NULL,
        part_id       TEXT NOT NULL,
        filename      TEXT NOT NULL,
        declared_type TEXT NOT NULL,
        sniffed_type  TEXT,
        size          INTEGER NOT NULL,
        sha256        TEXT,
        disposition   TEXT NOT NULL
                      CHECK (disposition IN ('attachment','inline','cloud_link','extracted')),
        content_id    TEXT,
        sender        TEXT NOT NULL,
        date_ms       INTEGER NOT NULL,
        subject       TEXT NOT NULL,
        state         TEXT NOT NULL
                      CHECK (state IN ('metadata_only','downloading','cached','pinned','failed')),
        risk          TEXT NOT NULL CHECK (risk IN ('none','caution','dangerous')),
        pinned        INTEGER NOT NULL DEFAULT 0,
        last_used_ms  INTEGER
    );
    CREATE INDEX attachments_message ON attachments(account_id, message_id);
    CREATE INDEX attachments_date ON attachments(date_ms);
    "#,
];

/// Open `path` as a SQLCipher database keyed with the derived raw key,
/// in WAL mode with foreign keys on. Fails with [`StoreError::WrongKey`] if
/// the key does not open an existing file.
pub(crate) fn open_keyed(path: &Path, keys: &StoreKeys) -> Result<Connection, StoreError> {
    let conn = Connection::open(path)?;
    // Refuse to run without SQLCipher: a plain SQLite build would accept
    // `PRAGMA key` silently and write plaintext (REQ-SEC-05).
    let cipher: Option<String> = conn.query_row("PRAGMA cipher_version", [], |r| r.get(0)).ok();
    if cipher.is_none() {
        return Err(StoreError::Other("this build has no SQLCipher; refusing to open the store unencrypted".into()));
    }
    let pragma = keys.sqlcipher_pragma_value();
    conn.pragma_update(None, "key", &*pragma as &str)?;
    // A wrong key surfaces on the first read.
    if let Err(e) = conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)) {
        return Err(if e.to_string().contains("not a database") { StoreError::WrongKey } else { e.into() });
    }
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.pragma_update(None, "secure_delete", true)?;
    // NORMAL is durable across app crashes in WAL mode; it skips the fsync
    // per commit that FULL does (a power loss may drop the last commits,
    // which sync re-fetches).
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(StoreError::Other(format!("journal_mode is {mode}, expected wal")));
    }
    Ok(conn)
}

/// Run pending migrations in one transaction. Returns the new version.
pub(crate) fn migrate(conn: &mut Connection) -> Result<u32, StoreError> {
    migrate_with(conn, MIGRATIONS)
}

/// Run `migrations[user_version..]`; used by [`migrate`] and by the
/// upgrade test, which adds a v2 step.
pub(crate) fn migrate_with(conn: &mut Connection, migrations: &[&str]) -> Result<u32, StoreError> {
    let current: u32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let target = migrations.len() as u32;
    if current > target {
        return Err(StoreError::Other(format!("store version {current} is newer than this build ({target})")));
    }
    let tx = conn.transaction()?;
    for sql in &migrations[current as usize..] {
        tx.execute_batch(sql)?;
    }
    tx.pragma_update(None, "user_version", target)?;
    tx.commit()?;
    Ok(target)
}

//! S3 spike measurement: index N synthetic messages into the SQLCipher
//! store with FTS5, then time searches. `cargo run --release -p riffle-store --example s3_bench -- 50000`
use riffle_core::account::{Account, Ownership, ProviderKind};
use riffle_core::mail::Message;
use riffle_core::secret::MemorySecretStore;
use riffle_store::{Store, StorePaths};
use std::time::Instant;

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(50_000);
    let tmp = std::env::temp_dir().join(format!("riffle-s3-{}", std::process::id()));
    let paths = StorePaths { data_dir: tmp.join("data"), cache_dir: tmp.join("cache") };
    let secrets = MemorySecretStore::new();
    let s = Store::open(paths.clone(), &secrets).unwrap();
    s.upsert_account(&Account::new("a".into(), "me@gmail.com", ProviderKind::Gmail, Ownership::Mine)).unwrap();
    let words = ["invoice", "deploy", "contract", "lunch", "review", "payment", "meeting", "release", "security", "alert", "newsletter", "receipt"];
    let t = Instant::now();
    let mut batch = Vec::with_capacity(500);
    for i in 0..n {
        let mut m = Message::fixture(&format!("m{i}"), &format!("t{}", i / 3), "a");
        m.subject = format!("{} {} number {i}", words[i % 12], words[(i / 12) % 12]);
        m.date_ms = i as i64;
        let body = format!("Hello, this is message {i} about {} and {}. {}", words[(i * 7) % 12], words[(i * 5) % 12], "Lorem ipsum dolor sit amet ".repeat(20));
        batch.push((m, body, String::new()));
        if batch.len() == 500 {
            s.upsert_messages(std::mem::take(&mut batch)).unwrap();
        }
    }
    s.upsert_messages(batch).unwrap();
    let index = t.elapsed();
    let mut times = vec![];
    for q in ["invoice", "security alert", "number 4242", "zzznothing", "contract payment"] {
        let t = Instant::now();
        let hits = s.search(q, &[], 50).unwrap();
        times.push((q, hits.len(), t.elapsed()));
    }
    drop(s);
    let size: u64 = std::fs::read_dir(&paths.data_dir).unwrap().flatten().map(|e| e.metadata().unwrap().len()).sum();
    println!("messages={n} index_total={index:?} per_msg={:?} db_bytes={size}", index / n as u32);
    for (q, h, d) in times {
        println!("query {q:?}: {h} hits in {d:?}");
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

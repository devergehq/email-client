//! `riffle-sendd`: see the library docs. Started by launchd every 60 s while a Gmail scheduled
//! send exists (D85).
//!
//! Exit codes: 0 after a run (or when the app is running), 2 on a setup or queue error.

use std::process::ExitCode;
use std::sync::Arc;

use riffle_core::HumanCaller;
use riffle_platform::lock::WriterLock;
use riffle_sendd::{GoogleTokens, RunOutcome, StoreQueue};
use riffle_store::StorePaths;

fn main() -> ExitCode {
    let Some(dir) = riffle_sendd::store_dir() else {
        eprintln!("riffle-sendd: no home directory");
        return ExitCode::from(2);
    };
    // The lock check comes before anything else, so a run while the app is up exits at once
    // and never touches the store (or writes a log).
    match WriterLock::try_acquire(&dir) {
        Ok(Some(lock)) => drop(lock), // `run` takes it again and holds it for the whole run
        Ok(None) => {
            eprintln!("riffle-sendd: Riffle is running and sends due messages itself; exiting");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("riffle-sendd: writer.lock: {e}");
            return ExitCode::from(2);
        }
    }
    if let Some(logs) = riffle_platform::log::default_dir() {
        let _ = riffle_platform::log::init(&logs.join("sendd"));
    }
    let Some(cache) = riffle_sendd::cache_dir() else {
        eprintln!("riffle-sendd: no home directory");
        return ExitCode::from(2);
    };
    let platform = riffle_platform::host();
    let secrets = match platform.secret_store() {
        Ok(s) => s,
        Err(e) => {
            tracing::error!(error = %e, "no secret store");
            eprintln!("riffle-sendd: secret store: {e}");
            return ExitCode::from(2);
        }
    };
    // riffle-sendd exists only to carry out sends a human scheduled by pressing Send
    // (REQ-USR-11), so it holds the one human-caller capability of its process.
    let Some(human) = HumanCaller::claim() else {
        eprintln!("riffle-sendd: human-caller capability already claimed");
        return ExitCode::from(2);
    };
    let provider = riffle_sendd::gmail_provider(Arc::new(GoogleTokens::new(secrets.clone())));
    let paths = StorePaths { data_dir: dir.clone(), cache_dir: cache };
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("riffle-sendd: runtime: {e}");
            return ExitCode::from(2);
        }
    };
    let outcome = rt.block_on(riffle_sendd::run(
        &dir,
        |lock| StoreQueue::open(paths, &*secrets, lock),
        &human,
        &provider,
        &*platform,
        now_ms,
    ));
    match outcome {
        Ok(RunOutcome::AppRunning) => {
            eprintln!("riffle-sendd: Riffle is running and sends due messages itself; exiting");
            ExitCode::SUCCESS
        }
        Ok(RunOutcome::Ran { sent, overdue, failed, retry, remaining }) => {
            tracing::info!(sent = sent.len(), overdue = overdue.len(), failed = failed.len(), retry = retry.len(), remaining, "riffle-sendd run");
            ExitCode::SUCCESS
        }
        Err(e) => {
            tracing::error!(error = %e, "riffle-sendd run failed");
            eprintln!("riffle-sendd: {e}");
            ExitCode::from(2)
        }
    }
}

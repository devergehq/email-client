//! `riffle-sendd`: see the library docs. Started by launchd every 60 s while a Gmail scheduled
//! send exists (D85).

use std::process::ExitCode;

use riffle_platform::lock::WriterLock;

fn main() -> ExitCode {
    let Some(dir) = riffle_sendd::store_dir() else {
        eprintln!("riffle-sendd: no home directory");
        return ExitCode::from(2);
    };
    // The lock check comes before anything else, so a run while the app is up exits at once
    // and never touches the store.
    let lock = match WriterLock::try_acquire(&dir) {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            eprintln!("riffle-sendd: Riffle is running and sends due messages itself; exiting");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("riffle-sendd: writer.lock: {e}");
            return ExitCode::from(2);
        }
    };
    if let Some(logs) = riffle_platform::log::default_dir() {
        let _ = riffle_platform::log::init(&logs.join("sendd"));
    }
    // The store's scheduled-send queue (riffle-store) is opened here once that crate exposes
    // it; until then this build reports that it cannot send and leaves the queue to the app.
    drop(lock);
    tracing::error!("scheduled-send queue is not available in this build; leaving sends to Riffle");
    eprintln!("riffle-sendd: scheduled-send queue not available in this build");
    ExitCode::from(3)
}

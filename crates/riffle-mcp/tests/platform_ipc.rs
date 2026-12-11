//! REQ-PLT-03: riffle-mcp reaches local IPC only through PlatformServices. With the stub
//! implementation (what Linux CI gets) the endpoint is Unsupported; with the host
//! implementation on macOS a same-user client is accepted.

use riffle_platform::stub::StubPlatform;
use riffle_platform::PlatformError;

#[test]
fn plt_03_mcp_listen_with_stub_platform_is_unsupported() {
    let dir = tempfile::tempdir().unwrap();
    match riffle_mcp::listen(&StubPlatform, &dir.path().join("mcp.sock")) {
        Err(PlatformError::Unsupported(what)) => assert_eq!(what, "local IPC"),
        other => panic!("expected Unsupported, got {:?}", other.map(|_| ())),
    }
    assert!(matches!(riffle_mcp::connect(&StubPlatform, &dir.path().join("mcp.sock")), Err(PlatformError::Unsupported(_))));
}

#[cfg(target_os = "macos")]
#[test]
fn plt_03_mcp_status_round_trip_over_platform_socket() {
    use std::io::{BufRead, BufReader, Write};
    use riffle_mcp::status::{self, AccountStatus, StatusReport};

    let dir = tempfile::Builder::new().prefix("rm").tempdir_in(if cfg!(windows) { std::env::temp_dir() } else { "/tmp".into() }).unwrap();
    let path = dir.path().join("mcp.sock");
    let platform = riffle_platform::host();
    let listener = riffle_mcp::listen(platform.as_ref(), &path).unwrap();
    let report = StatusReport {
        version: "0.1.0".into(),
        accounts: vec![AccountStatus { id: "a1".into(), provider: "gmail".into(), state: "up to date".into(), last_sync: None }],
    };
    let r2 = report.clone();
    let server = std::thread::spawn(move || {
        let mut s = listener.accept().unwrap();
        let mut line = String::new();
        BufReader::new(&mut s).read_line(&mut line).unwrap();
        assert!(status::is_status_request(&line));
        s.write_all(status::response_line(&r2).as_bytes()).unwrap();
    });
    let mut client = riffle_mcp::connect(platform.as_ref(), &path).unwrap();
    assert_eq!(status::query(client.as_mut()).unwrap(), report);
    server.join().unwrap();
}

#[test]
fn plt_03_os_integration_lives_only_in_riffle_platform() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let re = ["objc2", "windows::", "getpeereid", "CreateNamedPipe"];
    let mut offenders = Vec::new();
    for entry in walk(crates) {
        let rel = entry.strip_prefix(crates).unwrap();
        if rel.starts_with("riffle-platform") || entry.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        // This test file names the patterns it searches for.
        if entry.ends_with("riffle-mcp/tests/platform_ipc.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&entry).unwrap();
        if re.iter().any(|p| text.contains(p)) {
            offenders.push(rel.display().to_string());
        }
    }
    assert!(offenders.is_empty(), "OS integration outside riffle-platform: {offenders:?}");
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

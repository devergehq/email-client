//! `riffle`: see the crate description.

use std::process::ExitCode;

mod doctor;

const USAGE: &str = "usage: riffle doctor | riffle open <mailto:URL>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("doctor") => {
            let env = doctor::Env::from_process();
            let report = doctor::run(&env, riffle_platform::host().as_ref());
            print!("{report}");
            ExitCode::SUCCESS
        }
        Some("open") => match args.get(1) {
            Some(url) => open(url),
            None => {
                eprintln!("{USAGE}");
                ExitCode::from(2)
            }
        },
        Some("mcp") => {
            eprintln!("riffle mcp: the MCP relay arrives in M2");
            ExitCode::from(2)
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// `riffle open <mailto>`: validates the URL and hands it to the installed app, which
/// receives it through `App::on_open_urls` (REQ-PLT-10).
fn open(url: &str) -> ExitCode {
    if let Err(e) = riffle_platform::mailto::Mailto::parse(url) {
        eprintln!("riffle open: not a valid mailto: URL ({e:?})");
        return ExitCode::from(2);
    }
    let status = std::process::Command::new("/usr/bin/open")
        .args(["-b", riffle_platform::identity::BUNDLE_ID, url])
        .status();
    match status {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        _ => {
            eprintln!("riffle open: could not open Riffle");
            ExitCode::from(1)
        }
    }
}

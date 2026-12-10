#![forbid(unsafe_code)]
use dav_connect::{Journal, Remote, Scope, Snapshot, State, reconcile};
use std::{collections::BTreeMap, process::ExitCode};
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [a] if a == "--version" => {
            println!(
                "dav-connect {} (internal build.1; unreleased)",
                env!("CARGO_PKG_VERSION")
            );
            Ok(())
        }
        [a] if a == "--help" => {
            println!(
                "dav-connect --version | doctor | demo\nOffline synthetic development commands only. No network, real records or credentials."
            );
            Ok(())
        }
        [a] if a == "doctor" => {
            println!(
                "mode=offline-development\nnetwork=disabled\nprovider=unimplemented\njournal=synthetic-only\nrelease=unreleased"
            );
            Ok(())
        }
        [a] if a == "demo" => {
            let scope = Scope {
                account: "demo".into(),
                collection: "synthetic".into(),
                epoch: "fixture1".into(),
            };
            let base = Snapshot {
                scope: scope.clone(),
                complete: true,
                records: BTreeMap::new(),
            };
            let local = Snapshot {
                scope: scope.clone(),
                complete: true,
                records: BTreeMap::from([("fixture".into(), b"synthetic record".to_vec())]),
            };
            let remote: Snapshot<Remote> = Snapshot {
                scope: scope.clone(),
                complete: true,
                records: BTreeMap::new(),
            };
            let p = reconcile(&base, &local, &remote).map_err(|_| "preview blocked")?;
            let mut journal = Journal::open(
                rusqlite::Connection::open_in_memory()
                    .map_err(|_| "fixture database unavailable")?,
            )
            .map_err(|_| "fixture journal unavailable")?;
            journal
                .prepare(&scope, "op1", "fixture", b"synthetic record")
                .map_err(|_| "fixture prepare failed")?;
            journal
                .transition(&scope, "op1", State::Prepared, State::Uncertain)
                .map_err(|_| "fixture transition failed")?;
            println!(
                "mode=synthetic-preview\nactions={}\nreview={}\njournal=uncertain\nremote_writes=0",
                p.actions.len(),
                p.requires_review
            );
            Ok(())
        }
        _ => Err("Usage: dav-connect --help".into()),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

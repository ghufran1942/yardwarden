//! Outbound modules and sleeps: ST-50, ST-51.

use std::{error::Error, path::Path};

use yw_archtest::scan;

/// Crates that open a connection to a server of HTTP, mail, Web Push or
/// WebSocket.
const CLIENTS: &[&str] = &[
    "reqwest",
    "hyper",
    "hyper_util",
    "ureq",
    "lettre",
    "web_push",
    "tungstenite",
    "tokio_tungstenite",
];

/// "Outbound modules" in `architecture.md`, and the client of the service kit
/// that all other modules call.
const OUTBOUND: &[&str] = &[
    "crates/kit/src/http.rs",
    "services/alert/src/push.rs",
    "services/alert/src/email.rs",
    "services/alert/src/respond.rs",
    "services/alert/src/second_check.rs",
    "services/enrichment/src/summary.rs",
    "services/coordinator/src/outside.rs",
    "services/models/src/fetch.rs",
    "crates/agent/src/update.rs",
];

fn direct_clients(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let folders = ["crates", "services"];
    let mut found = Vec::new();
    for (file, source) in scan::files(root, &folders, &[".rs"])? {
        if OUTBOUND.contains(&file.as_str()) || file.contains("/tests/") {
            continue;
        }
        for (line, path) in scan::paths(&scan::product(&scan::tokens(&source))) {
            if CLIENTS.contains(&path.split("::").next().unwrap_or_default()) {
                found.push(format!("{file}:{line}: {path}"));
            }
        }
    }
    Ok(found)
}

fn sleeps(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let folders = ["crates", "services"];
    let mut found = Vec::new();
    for (file, source) in scan::files(root, &folders, &[".rs"])? {
        if !file.contains("/tests/") {
            continue;
        }
        for (line, word) in scan::without_t3(&scan::tokens(&source)) {
            if word == "sleep" || word == "sleep_until" {
                found.push(format!("{file}:{line}: {word}"));
            }
        }
    }
    Ok(found)
}

#[test]
fn only_outbound_modules_use_a_client_library() -> Result<(), Box<dyn Error>> {
    let found = direct_clients(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-50: {found:#?}");
    Ok(())
}

#[test]
fn tests_do_not_sleep() -> Result<(), Box<dyn Error>> {
    let found = sleeps(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-51: {found:#?}");
    Ok(())
}

#[test]
fn each_client_library_is_found_outside_the_outbound_modules() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("clients");
    let each = "use reqwest::Client;\nuse hyper::Server;\nuse hyper_util::rt;\nuse ureq;
use lettre::Message;\nuse web_push::Urgency;\nuse tungstenite::connect;
use tokio_tungstenite as ws;\nuse hyperlink::a;
#[cfg(test)]\nuse reqwest::Test;";
    let call = "fn f() { reqwest::get(); }";
    let mut files = vec![
        ("crates/a/src/lib.rs", each),
        ("crates/a/tests/t.rs", call),
        ("services/b/src/lib.rs", call),
        (
            "services/c/src/lib.rs",
            "use std::fs;\nfn f() { ureq::get(); }",
        ),
        ("services/d/src/lib.rs", "use std::fs;\nuse serde::Value;"),
    ];
    files.extend(
        [
            "crates/kit/src/http.rs",
            "services/alert/src/push.rs",
            "services/alert/src/email.rs",
            "services/alert/src/respond.rs",
            "services/alert/src/second_check.rs",
            "services/enrichment/src/summary.rs",
            "services/coordinator/src/outside.rs",
            "services/models/src/fetch.rs",
            "crates/agent/src/update.rs",
        ]
        .map(|outbound| (outbound, call)),
    );
    yw_archtest::sample(&root, &files)?;
    assert_eq!(
        direct_clients(&root)?,
        [
            "crates/a/src/lib.rs:1: reqwest::Client",
            "crates/a/src/lib.rs:2: hyper::Server",
            "crates/a/src/lib.rs:3: hyper_util::rt",
            "crates/a/src/lib.rs:4: ureq",
            "crates/a/src/lib.rs:5: lettre::Message",
            "crates/a/src/lib.rs:6: web_push::Urgency",
            "crates/a/src/lib.rs:7: tungstenite::connect",
            "crates/a/src/lib.rs:8: tokio_tungstenite",
            "services/b/src/lib.rs:1: reqwest::get",
            "services/c/src/lib.rs:2: ureq::get",
        ]
    );
    Ok(())
}

#[test]
fn a_sleep_in_a_test_is_found() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sleeps");
    yw_archtest::sample(
        &root,
        &[
            (
                "crates/a/tests/t.rs",
                "fn a() { sleep(); sleep_until(); sleeper(); }\nfn t3_b() { sleep(); }",
            ),
            ("crates/a/src/lib.rs", "fn f() { sleep(); }"),
            ("services/b/tests/t.rs", "use std::thread::sleep;"),
            ("services/c/tests/t.rs", "fn c() {}\nfn d() {}"),
        ],
    )?;
    assert_eq!(
        sleeps(&root)?,
        [
            "crates/a/tests/t.rs:1: sleep",
            "crates/a/tests/t.rs:1: sleep_until",
            "services/b/tests/t.rs:1: sleep",
        ]
    );
    Ok(())
}

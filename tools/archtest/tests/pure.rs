//! Pure modules and random numbers: ST-21, ST-22, ST-41.

use std::{error::Error, path::Path};

use yw_archtest::scan;

/// The Rust paths of "Pure modules" in `architecture.md`.
const PURE: &[&str] = &[
    "crates/types/src",
    "crates/rules/src",
    "crates/families/src",
    "services/recorder/src/plan.rs",
    "services/recorder/src/space.rs",
    "services/motion/src/level.rs",
    "services/motion/src/regions.rs",
    "services/motion/src/rate.rs",
    "services/motion/src/tamper.rs",
    "services/detection/src/group.rs",
    "services/detection/src/share.rs",
    "services/coordinator/src/balance.rs",
    "services/coordinator/src/survive.rs",
    "services/coordinator/src/estimate.rs",
    "services/alert/src/decide.rs",
    "services/playback/src/bars.rs",
    "services/models/src/score.rs",
];

/// Modules and crates that a pure module does not import.
const EFFECTS: &[&str] = &[
    "std::fs",
    "std::net",
    "std::env",
    "std::process",
    "std::thread",
    "std::time::SystemTime",
    "std::time::Instant",
    "tokio",
    "rand",
    "sqlx",
    "rumqttc",
    "reqwest",
    "axum",
];

/// Imports that hide which of those a module uses.
const WIDE: &[&str] = &["std::*", "std::time", "std::time::*"];

/// Types with shared mutable state. `Atomic*` is matched by its start.
const SHARED: &[&str] = &["Cell", "RefCell", "Mutex", "RwLock", "OnceLock", "LazyLock"];

fn effects(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    for (file, source) in scan::files(root, PURE, &[".rs"])? {
        let tokens = scan::product(&scan::tokens(&source));
        for (line, path) in scan::paths(&tokens) {
            let under = |m: &&str| {
                path.strip_prefix(*m)
                    .is_some_and(|r| r.is_empty() || r.starts_with("::"))
            };
            if EFFECTS.iter().any(under) || WIDE.contains(&path.as_str()) {
                found.push(format!("ST-21 {file}:{line}: {path}"));
            }
        }
        for (i, (line, word)) in tokens.iter().enumerate() {
            let static_mut = word == "static"
                && scan::text(&tokens, i + 1) == "mut"
                && i.checked_sub(1)
                    .is_none_or(|j| scan::text(&tokens, j) != "'");
            if static_mut || SHARED.contains(&word.as_str()) || word.starts_with("Atomic") {
                found.push(format!("ST-22 {file}:{line}: {word}"));
            }
        }
    }
    Ok(found)
}

fn unseeded(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    for (file, source) in scan::files(root, &["crates", "services", "tools", "tests"], &[".rs"])? {
        let tokens = scan::tokens(&source);
        let keys = file == "crates/kit/src/crypto.rs";
        for (line, word) in &tokens {
            if word == "thread_rng" || (word == "getrandom" && !keys) {
                found.push(format!("{file}:{line}: {word}"));
            }
        }
        for (line, path) in scan::paths(&tokens) {
            if path == "rand::rng" {
                found.push(format!("{file}:{line}: {path}"));
            }
        }
    }
    let other = ["web/src", "worker/src", "worker/tests"];
    for (file, source) in scan::files(root, &other, &[".ts", ".tsx", ".py"])? {
        for name in ["random.random", "Math.random"] {
            if source.contains(name) {
                found.push(format!("{file}: {name}"));
            }
        }
    }
    Ok(found)
}

#[test]
fn pure_modules_have_no_effect() -> Result<(), Box<dyn Error>> {
    let found = effects(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "{found:#?}");
    Ok(())
}

#[test]
fn random_numbers_take_a_seed() -> Result<(), Box<dyn Error>> {
    let found = unseeded(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-41: {found:#?}");
    Ok(())
}

#[test]
fn each_effect_in_each_pure_module_is_found() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("effects");
    // (line, what the rule reports for it)
    let lines = [
        ("static mut A: u8 = 0;", "static"),
        ("use std::fs::File;", "std::fs::File"),
        ("use std::net;", "std::net"),
        ("use std::env;", "std::env"),
        ("use std::process;", "std::process"),
        ("use std::thread;", "std::thread"),
        ("use std::time::SystemTime;", "std::time::SystemTime"),
        ("use std::time::Instant;", "std::time::Instant"),
        ("use tokio;", "tokio"),
        ("use rand;", "rand"),
        ("use sqlx;", "sqlx"),
        ("use rumqttc;", "rumqttc"),
        ("use reqwest;", "reqwest"),
        ("use axum;", "axum"),
        ("use std::*;", "std::*"),
        ("use std::time;", "std::time"),
        ("use std::time::*;", "std::time::*"),
        ("x: Cell<u8>,", "Cell"),
        ("x: RefCell<u8>,", "RefCell"),
        ("x: Mutex<u8>,", "Mutex"),
        ("x: RwLock<u8>,", "RwLock"),
        ("x: OnceLock<u8>,", "OnceLock"),
        ("x: LazyLock<u8>,", "LazyLock"),
        ("x: AtomicU64,", "AtomicU64"),
        ("use std::time::Duration;", ""),
        ("use std::fsx;", ""),
        ("use std::fsx::a;", ""),
        ("x: NonAtomic,", ""),
        ("x: &'static mut u8,", ""),
        ("static B: u8 = 0;", ""),
        ("let mut c = 0;", ""),
        ("#[cfg(test)]\nuse tokio::Test;", ""),
    ];
    let source = lines.map(|l| l.0).join("\n");
    let modules = [
        "crates/families/src/lib.rs",
        "crates/rules/src/lib.rs",
        "crates/types/src/lib.rs",
        "services/alert/src/decide.rs",
        "services/coordinator/src/balance.rs",
        "services/coordinator/src/estimate.rs",
        "services/coordinator/src/survive.rs",
        "services/detection/src/group.rs",
        "services/detection/src/share.rs",
        "services/models/src/score.rs",
        "services/motion/src/level.rs",
        "services/motion/src/rate.rs",
        "services/motion/src/regions.rs",
        "services/motion/src/tamper.rs",
        "services/playback/src/bars.rs",
        "services/recorder/src/plan.rs",
        "services/recorder/src/space.rs",
    ];
    let mut files = modules.map(|m| (m, "use tokio;")).to_vec();
    files.push(("crates/a/src/lib.rs", "use tokio;"));
    files.push(("crates/types/src/all.rs", &source));
    yw_archtest::sample(&root, &files)?;
    let mut expected = Vec::new();
    for module in &modules[..2] {
        expected.push(format!("ST-21 {module}:1: tokio"));
    }
    let all = lines.iter().enumerate().filter(|(_, l)| !l.1.is_empty());
    for (rule, is_path) in [("ST-21", true), ("ST-22", false)] {
        for (i, (text, reported)) in all.clone() {
            if text.starts_with("use ") == is_path {
                expected.push(format!(
                    "{rule} crates/types/src/all.rs:{}: {reported}",
                    i + 1
                ));
            }
        }
    }
    for module in &modules[2..] {
        expected.push(format!("ST-21 {module}:1: tokio"));
    }
    assert_eq!(effects(&root)?, expected);
    Ok(())
}

#[test]
fn each_random_number_with_no_seed_is_found() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("unseeded");
    let rust = "thread_rng();\ngetrandom(&mut a);\nrand::rng();\nrand::rngs::StdRng;";
    let mut files = [
        "crates/kit/src/crypto.rs",
        "services/a/src/lib.rs",
        "tests/b/src/lib.rs",
        "tools/c/src/lib.rs",
    ]
    .map(|f| (f, rust))
    .to_vec();
    files.push(("web/src/a.ts", "Math.random();"));
    files.push(("web/src/b.tsx", "Math.random();"));
    files.push(("worker/src/c.py", "random.random()"));
    files.push(("worker/tests/d.py", "random.random()"));
    files.push(("web/src/good.ts", "Math.floor(1);"));
    files.push(("worker/src/e.py", "Math.random random.random"));
    yw_archtest::sample(&root, &files)?;
    let mut expected = Vec::new();
    for (file, _) in &files[..4] {
        expected.push(format!("{file}:1: thread_rng"));
        if *file != "crates/kit/src/crypto.rs" {
            expected.push(format!("{file}:2: getrandom"));
        }
        expected.push(format!("{file}:3: rand::rng"));
    }
    expected.extend(["web/src/a.ts: Math.random", "web/src/b.tsx: Math.random"].map(String::from));
    expected.extend(
        [
            "worker/src/c.py: random.random",
            "worker/src/e.py: random.random",
            "worker/src/e.py: Math.random",
            "worker/tests/d.py: random.random",
        ]
        .map(String::from),
    );
    assert_eq!(unseeded(&root)?, expected);
    Ok(())
}

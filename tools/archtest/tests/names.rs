//! Vendor names, time types and SHA-1: ST-19, ST-38, ST-61.

use std::{error::Error, path::Path};

use yw_archtest::scan;

/// Device and vendor names, as words of a string literal in lower case.
const VENDORS: &[&str] = &[
    "nvidia", "cuda", "tensorrt", "nvdec", "intel", "openvino", "apple", "coreml", "jetson", "amd",
    "rocm", "migraphx", "coral", "edgetpu", "hailo", "rockchip", "rknn",
];

/// The files that may use `jiff`: local time exists only there.
const LOCAL_TIME: &[&str] = &[
    "crates/rules/src/schedule.rs",
    "crates/types/src/time.rs",
    "services/playback/src/burnin.rs",
];

/// The ONVIF sign-in, the only place of SHA-1.
/// Its test computes the digest that a camera expects.
const SIGN_IN: &[&str] = &[
    "services/stream/src/discover.rs",
    "services/stream/tests/onvif_sign_in.rs",
];

const RUST: &[&str] = &["crates", "services", "tools", "tests"];

fn vendor_names(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let folders = ["crates", "services"];
    let mut found = Vec::new();
    for (file, source) in scan::files(root, &folders, &[".rs"])? {
        if file.starts_with("crates/adapters/")
            || file == "crates/types/src/model.rs"
            || file.contains("/tests/")
        {
            continue;
        }
        for (line, token) in scan::product(&scan::tokens(&source)) {
            let lower = token.to_lowercase();
            let mut words = lower.split(|c: char| !c.is_alphanumeric());
            if token.starts_with('"') && words.any(|w| VENDORS.contains(&w)) {
                found.push(format!("{file}:{line}: {token}\""));
            }
        }
    }
    Ok(found)
}

fn local_time(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    for (file, source) in scan::files(root, RUST, &[".rs"])? {
        if LOCAL_TIME.contains(&file.as_str()) {
            continue;
        }
        for (line, _) in scan::tokens(&source).iter().filter(|t| t.1 == "jiff") {
            found.push(format!("{file}:{line}"));
        }
    }
    Ok(found)
}

fn is_sha1(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("sha1") || lower.contains("sha-1") || lower.contains("sha_1")
}

#[test]
fn each_spelling_of_sha1_is_found() {
    for text in ["Sha1", "SHA-1", "sha_1"] {
        assert!(is_sha1(text), "{text}");
    }
    assert!(!is_sha1("sha256 SHA-2"));
}

fn sha1(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    for (file, source) in scan::files(root, RUST, &[".rs"])? {
        if !SIGN_IN.contains(&file.as_str()) && scan::tokens(&source).iter().any(|t| is_sha1(&t.1))
        {
            found.push(file);
        }
    }
    let other = ["web/src", "worker/src", "worker/tests"];
    for (file, source) in scan::files(root, &other, &[".ts", ".tsx", ".py"])? {
        if is_sha1(&source) {
            found.push(file);
        }
    }
    Ok(found)
}

#[test]
fn core_code_compares_no_vendor_name() -> Result<(), Box<dyn Error>> {
    let found = vendor_names(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-19: {found:#?}");
    Ok(())
}

#[test]
fn local_time_stays_in_its_modules() -> Result<(), Box<dyn Error>> {
    let found = local_time(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-38: `jiff` in {found:#?}");
    Ok(())
}

#[test]
fn sha1_is_only_in_the_sign_in() -> Result<(), Box<dyn Error>> {
    let found = sha1(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-61: SHA-1 in {found:#?}");
    Ok(())
}

#[test]
fn each_vendor_name_in_a_string_is_found() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vendor_names");
    let names = [
        "NVIDIA",
        "cuda",
        "tensorrt",
        "nvdec",
        "intel",
        "openvino",
        "apple",
        "coreml",
        "jetson-nano",
        "amd",
        "rocm",
        "migraphx",
        "coral",
        "edgetpu",
        "hailo",
        "rockchip",
        "the rknn",
        "amdahl",
        "pineapple",
    ];
    let source = names.map(|n| format!("\"{n}\";\n")).concat()
        + "let nvidia = 1;\n#[cfg(test)]\nconst A: &str = \"cuda\";";
    let one = "const B: &str = \"sort\"; const A: &str = \"cuda_0\";";
    yw_archtest::sample(
        &root,
        &[
            ("crates/a/src/lib.rs", &source),
            ("crates/adapters/b/src/lib.rs", one),
            ("crates/types/src/model.rs", one),
            ("crates/a/tests/t.rs", one),
            ("services/c/src/lib.rs", one),
            (
                "services/d/src/lib.rs",
                "const C: [&str; 2] = [\"a\", \"b\"];",
            ),
            ("services/crates/adapters/e/src/lib.rs", one),
        ],
    )?;
    let lines = names.iter().take(17).enumerate();
    let mut expected: Vec<String> = lines
        .map(|(i, n)| format!("crates/a/src/lib.rs:{}: \"{n}\"", i + 1))
        .collect();
    expected.extend(
        ["services/c", "services/crates/adapters/e"]
            .map(|c| format!("{c}/src/lib.rs:1: \"cuda_0\"")),
    );
    assert_eq!(vendor_names(&root)?, expected);
    Ok(())
}

#[test]
fn jiff_and_sha1_are_found_outside_their_files() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("local_time_and_sha1");
    let both = "use jiff::Zoned;\nuse sha1::Sha1;";
    let mut files: Vec<(&str, &str)> = [
        "crates/a/src/lib.rs",
        "services/b/src/lib.rs",
        "tools/c/src/lib.rs",
        "tests/d/src/lib.rs",
    ]
    .map(|f| (f, both))
    .to_vec();
    let time = [
        "crates/rules/src/schedule.rs",
        "crates/types/src/time.rs",
        "services/playback/src/burnin.rs",
    ];
    let sign_in = [
        "services/stream/src/discover.rs",
        "services/stream/tests/onvif_sign_in.rs",
    ];
    files.extend(time.map(|f| (f, "use jiff::Zoned;")));
    files.extend(sign_in.map(|f| (f, "use sha1::Sha1;")));
    files.extend(
        [
            "web/src/a.ts",
            "web/src/b.tsx",
            "worker/src/c.py",
            "worker/tests/d.py",
        ]
        .map(|f| (f, "// sha1")),
    );
    files.push(("web/src/notes.md", "sha1"));
    files.push((
        "crates/e/src/lib.rs",
        "use sha2::Sha256;\njiff::a();\njiff::b();",
    ));
    files.push(("web/src/good.ts", "// sha256"));
    yw_archtest::sample(&root, &files)?;
    assert_eq!(
        local_time(&root)?,
        [
            "crates/a/src/lib.rs:1",
            "crates/e/src/lib.rs:2",
            "crates/e/src/lib.rs:3",
            "services/b/src/lib.rs:1",
            "tests/d/src/lib.rs:1",
            "tools/c/src/lib.rs:1",
        ]
    );
    assert_eq!(
        sha1(&root)?,
        [
            "crates/a/src/lib.rs",
            "services/b/src/lib.rs",
            "tests/d/src/lib.rs",
            "tools/c/src/lib.rs",
            "web/src/a.ts",
            "web/src/b.tsx",
            "worker/src/c.py",
            "worker/tests/d.py",
        ]
    );
    Ok(())
}

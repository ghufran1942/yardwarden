//! Dependency directions and features: ST-18, ST-20, ST-21, ST-52 (R-651).

use std::{error::Error, fs, path::Path};

use serde_json::{Value, json};

/// A part of a crate name, between `-` or `_`, that marks a vendor crate.
const VENDOR_PARTS: &[&str] = &[
    "cuda",
    "cudarc",
    "cust",
    "rustacuda",
    "nvml",
    "nvidia",
    "tensorrt",
    "openvino",
    "coreml",
    "rocm",
    "migraphx",
    "hip",
    "edgetpu",
    "tflite",
    "tflitec",
    "hailo",
    "hailort",
    "rknn",
    "rknpu2",
    "ort",
];

/// Vendor crates that no part of the name marks.
const VENDOR_CRATES: &[&str] = &["objc2-core-ml"];

/// Text that shows that a source file links or loads a vendor library.
const VENDOR_SYMBOLS: &[&str] = &[
    "#[link(",
    "libcuda",
    "libnvcuvid",
    "libtensorrt",
    "libopenvino",
    "libamdhip64",
    "libmigraphx",
    "libedgetpu",
    "libhailort",
    "librknnrt",
    "CoreML.framework",
    "cuInit",
    "nvmlInit",
    "hipInit",
    "ov_core_create",
    "edgetpu_create",
    "hailo_create_",
    "rknn_init",
];

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map_or(&[], Vec::as_slice)
}

fn is_vendor(name: &str) -> bool {
    VENDOR_CRATES.contains(&name) || name.split(['-', '_']).any(|p| VENDOR_PARTS.contains(&p))
}

#[test]
fn a_vendor_part_or_name_marks_a_vendor_crate() {
    for name in [
        "ort",
        "cuda-sys",
        "cudarc",
        "cust",
        "rustacuda",
        "nvml_wrapper",
        "nvidia-sdk",
        "tensorrt-sys",
        "openvino-sys",
        "coreml-rs",
        "rocm-rs",
        "migraphx-sys",
        "hip-sys",
        "edgetpu-sys",
        "tflite",
        "tflitec",
        "hailo-sys",
        "hailort",
        "rknn-rs",
        "rknpu2",
        "objc2-core-ml",
    ] {
        assert!(is_vendor(name), "{name}");
    }
    for name in ["sort", "serde", "objc2"] {
        assert!(!is_vendor(name), "{name}");
    }
}

/// The folder of a package below the root, such as `services/api`.
fn folder(package: &Value, root: &Path) -> String {
    let manifest = Path::new(text(package, "manifest_path"));
    let folder = manifest.parent().and_then(|p| p.strip_prefix(root).ok());
    folder.map_or_else(String::new, |p| p.to_string_lossy().into_owned())
}

/// A package outside `crates/adapters/` with a vendor crate that is not ours.
fn vendor_dependencies(root: &Path, members: &[Value]) -> Vec<String> {
    let ours: Vec<&str> = members.iter().map(|p| text(p, "name")).collect();
    let mut found = Vec::new();
    for package in members {
        let folder = folder(package, root);
        if folder.starts_with("crates/adapters/") {
            continue;
        }
        for dependency in list(package, "dependencies") {
            let name = text(dependency, "name");
            if !ours.contains(&name) && is_vendor(name) {
                found.push(format!("{folder} depends on the vendor crate {name}"));
            }
        }
    }
    found
}

/// The packages that link `ort` at build time.
fn linked_ort(members: &[Value]) -> Vec<&str> {
    let mut found = Vec::new();
    for package in members {
        for dependency in list(package, "dependencies") {
            let features = list(dependency, "features");
            let has = |feature: &str| features.iter().any(|f| f == feature);
            if text(dependency, "name") == "ort"
                && (dependency["uses_default_features"] != false
                    || !has("load-dynamic")
                    || has("download-binaries"))
            {
                found.push(text(package, "name"));
            }
        }
    }
    found
}

/// The names of the crates in `services/`.
fn services<'a>(root: &Path, members: &'a [Value]) -> Vec<&'a str> {
    members
        .iter()
        .filter(|p| folder(p, root).starts_with("services/"))
        .map(|p| text(p, "name"))
        .collect()
}

/// Each dependency of a service on another service.
fn service_edges(root: &Path, members: &[Value]) -> Vec<String> {
    let services = services(root, members);
    let mut found = Vec::new();
    for package in members {
        let from = text(package, "name");
        if !services.contains(&from) {
            continue;
        }
        for dependency in list(package, "dependencies") {
            let to = text(dependency, "name");
            if to != from && services.contains(&to) {
                found.push(format!("{from} depends on {to}"));
            }
        }
    }
    found
}

/// True when the build turns on the feature `std` of a `jiff`; `None` with no
/// `jiff`.
fn jiff_has_std(metadata: &Value) -> Option<bool> {
    let ids: Vec<&str> = list(metadata, "packages")
        .iter()
        .filter(|p| text(p, "name") == "jiff")
        .map(|p| text(p, "id"))
        .collect();
    let nodes: Vec<&Value> = list(&metadata["resolve"], "nodes")
        .iter()
        .filter(|n| ids.contains(&text(n, "id")))
        .collect();
    let std = |n: &&Value| list(n, "features").iter().any(|f| f == "std");
    (!nodes.is_empty()).then(|| nodes.iter().any(std))
}

#[test]
fn only_adapters_depend_on_vendor_crates() -> Result<(), Box<dyn Error>> {
    let found = vendor_dependencies(&yw_archtest::root()?, &yw_archtest::members()?);
    assert!(found.is_empty(), "ST-18: {found:#?}");
    Ok(())
}

#[test]
fn onnx_runtime_loads_at_run_time() -> Result<(), Box<dyn Error>> {
    let members = yw_archtest::members()?;
    let found = linked_ort(&members);
    assert!(
        found.is_empty(),
        "ST-20: `ort` links at build time in {found:?}"
    );
    Ok(())
}

#[test]
fn no_service_depends_on_a_service() -> Result<(), Box<dyn Error>> {
    let (root, members) = (yw_archtest::root()?, yw_archtest::members()?);
    assert!(
        !services(&root, &members).is_empty(),
        "no crate in services/"
    );
    let found = service_edges(&root, &members);
    assert!(found.is_empty(), "ST-52: {found:#?}");
    Ok(())
}

/// The features come from `resolve`, so they include those that another crate
/// turns on.
#[test]
fn jiff_cannot_read_the_clock() -> Result<(), Box<dyn Error>> {
    let has_std = jiff_has_std(&yw_archtest::metadata(&[])?);
    let has_std = has_std.ok_or("no `jiff` in the dependency graph")?;
    assert!(!has_std, "ST-21: `jiff` has the feature `std`");
    Ok(())
}

/// A package of `cargo metadata` in the folder `path` of the root `/r`.
fn package(name: &str, path: &str, dependencies: &[&str]) -> Value {
    let dependencies: Vec<Value> = dependencies.iter().map(|d| json!({"name": d})).collect();
    json!({
        "name": name,
        "manifest_path": format!("/r/{path}/Cargo.toml"),
        "dependencies": dependencies,
    })
}

#[test]
fn a_wrong_dependency_direction_is_found() {
    let root = Path::new("/r");
    let members = [
        package("a", "services/a", &["a", "b", "ort", "serde", "yw-cuda"]),
        package("b", "services/b", &[]),
        package("yw-cuda", "crates/c", &["a"]),
        package("d", "crates/adapters/d", &["cudarc"]),
        package("e", "crates/services/e", &[]),
        package("f", "tools/crates/adapters/f", &["cudarc"]),
        package("g", "services/g", &["e"]),
        package("h", "services/h", &["cust", "b", "a", "hip"]),
    ];
    assert_eq!(
        vendor_dependencies(root, &members),
        [
            "services/a depends on the vendor crate ort",
            "tools/crates/adapters/f depends on the vendor crate cudarc",
            "services/h depends on the vendor crate cust",
            "services/h depends on the vendor crate hip",
        ]
    );
    assert_eq!(
        service_edges(root, &members),
        ["a depends on b", "h depends on b", "h depends on a"]
    );
    assert_eq!(vendor_dependencies(root, &[]).len(), 0);
    assert_eq!(service_edges(root, &[]).len(), 0);
}

#[test]
fn an_ort_that_links_at_build_time_is_found() {
    let ort = |name: &str, default: bool, features: &[&str]| {
        json!({"name": name, "dependencies": [
            {"name": "ort", "uses_default_features": default, "features": features},
            {"name": "serde", "uses_default_features": true, "features": []},
        ]})
    };
    let members = [
        ort("good", false, &["load-dynamic"]),
        ort("default", true, &["load-dynamic"]),
        ort("static", false, &[]),
        ort("download", false, &["load-dynamic", "download-binaries"]),
    ];
    assert_eq!(linked_ort(&members), ["default", "static", "download"]);
    // Two entries of `ort`, as for two targets, after another dependency.
    let ort = |features: &[&str]| json!({"name": "ort", "uses_default_features": false, "features": features});
    let (good, bad) = (ort(&["std", "load-dynamic"]), ort(&["std"]));
    let two = [
        json!({"name": "good_bad", "dependencies": [{"name": "serde"}, good, bad]}),
        json!({"name": "bad_good", "dependencies": [bad, good]}),
        json!({"name": "good_good", "dependencies": [good, good]}),
        json!({"name": "none", "dependencies": []}),
    ];
    assert_eq!(linked_ort(&two), ["good_bad", "bad_good"]);
    assert_eq!(linked_ort(&[]).len(), 0);
}

#[test]
fn a_jiff_with_the_clock_is_found() {
    let graph = |other: &[&str], features: &[&str]| {
        json!({
            "packages": [
                {"name": "jiff", "id": "j"},
                {"name": "jiff", "id": "j2"},
                {"name": "other", "id": "o"},
            ],
            "resolve": {"nodes": [
                {"id": "o", "features": ["std"]},
                {"id": "j2", "features": other},
                {"id": "j", "features": features},
            ]},
        })
    };
    assert_eq!(jiff_has_std(&graph(&[], &["alloc", "std"])), Some(true));
    assert_eq!(jiff_has_std(&graph(&["std", "tz"], &[])), Some(true));
    assert_eq!(jiff_has_std(&graph(&["std"], &["std"])), Some(true));
    assert_eq!(jiff_has_std(&graph(&[], &["tz"])), Some(false));
    assert_eq!(jiff_has_std(&json!({})), None);
}

/// Adds "file: symbol" for each vendor symbol in the Rust files below `folder`.
fn scan(root: &Path, folder: &Path, found: &mut Vec<String>) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let relative = path.strip_prefix(root)?;
        // This folder holds the list itself.
        if relative.starts_with("crates/adapters") || relative.starts_with("tools/archtest") {
            continue;
        }
        if path.is_dir() {
            scan(root, &path, found)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            let source = fs::read_to_string(&path)?;
            for symbol in VENDOR_SYMBOLS.iter().filter(|s| source.contains(**s)) {
                found.push(format!("{}: {symbol}", relative.display()));
            }
        }
    }
    Ok(())
}

/// Each vendor symbol of the Rust files of the repository below `root`.
fn vendor_symbols(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    for folder in ["crates", "services", "tools", "tests"] {
        scan(root, &root.join(folder), &mut found)?;
    }
    found.sort();
    Ok(found)
}

#[test]
fn the_symbol_scan_leaves_out_only_the_adapters() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vendor_symbols");
    let symbols = [
        "#[link(",
        "libcuda",
        "libnvcuvid",
        "libtensorrt",
        "libopenvino",
        "libamdhip64",
        "libmigraphx",
        "libedgetpu",
        "libhailort",
        "librknnrt",
        "CoreML.framework",
        "cuInit",
        "nvmlInit",
        "hipInit",
        "ov_core_create",
        "edgetpu_create",
        "hailo_create_",
        "rknn_init",
    ];
    let each = symbols.join("\n");
    yw_archtest::sample(
        &root,
        &[
            ("crates/a/lib.rs", &each),
            ("crates/a/notes.md", "cuInit"),
            ("crates/a/Makefile", "cuInit"),
            ("tests/f/crates/adapters/lib.rs", "cuInit();"),
            ("tests/f/tools/archtest/lib.rs", "cuInit();"),
            ("crates/adapters/b/lib.rs", "cuInit();"),
            ("services/c/lib.rs", "cuInit();"),
            ("tools/d/lib.rs", "cuInit();"),
            ("tools/archtest/lib.rs", "cuInit();"),
            ("tests/e/lib.rs", "cuInit();"),
            ("services/c/good.rs", "fn a() {}"),
        ],
    )?;
    let mut expected = symbols.map(|s| format!("crates/a/lib.rs: {s}")).to_vec();
    expected.extend(
        [
            "services/c",
            "tests/e",
            "tests/f/crates/adapters",
            "tests/f/tools/archtest",
            "tools/d",
        ]
        .map(|c| format!("{c}/lib.rs: cuInit")),
    );
    expected.sort();
    assert_eq!(vendor_symbols(&root)?, expected);
    Ok(())
}

#[test]
fn only_adapters_use_vendor_symbols() -> Result<(), Box<dyn Error>> {
    let found = vendor_symbols(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-18: {found:#?}");
    Ok(())
}

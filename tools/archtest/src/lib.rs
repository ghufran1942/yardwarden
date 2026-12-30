//! Shared code of the architecture tests. The tests are in `tests/`.

pub mod scan;

use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use serde_json::Value;

/// The folder of the workspace that the test runs in.
///
/// It is read at run time: a path from the compile step is wrong when a build
/// folder moves or is copied with its checkout.
///
/// # Errors
///
/// `CARGO_MANIFEST_DIR` is not set, or the folder does not exist.
pub fn root() -> Result<PathBuf, Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    Ok(manifest_dir.join("../..").canonicalize()?)
}

/// The `packages` of `cargo metadata`: the workspace members only.
///
/// # Errors
///
/// `cargo metadata` fails, for example when `Cargo.lock` is not up to date.
pub fn members() -> Result<Vec<Value>, Box<dyn Error>> {
    match metadata(&["--no-deps"])?
        .get_mut("packages")
        .map(Value::take)
    {
        Some(Value::Array(packages)) => Ok(packages),
        _ => Err("`cargo metadata` gave no packages".into()),
    }
}

/// The output of `cargo metadata`. With no flags, it has all packages of the
/// dependency graph and, in `resolve`, the features that the build turns on.
///
/// # Errors
///
/// `cargo metadata` fails, for example when `Cargo.lock` is not up to date.
pub fn metadata(flags: &[&str]) -> Result<Value, Box<dyn Error>> {
    let output = Command::new(env::var("CARGO")?)
        .args(["metadata", "--format-version=1", "--locked"])
        .args(flags)
        .current_dir(root()?)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

/// Writes a new tree of `files`, as (path, text), below `root`: the samples of
/// the tests.
///
/// # Errors
///
/// A folder or a file cannot be removed or written.
pub fn sample(root: &Path, files: &[(&str, &str)]) -> io::Result<()> {
    match fs::remove_dir_all(root) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    for (path, text) in files {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap_or(root))?;
        fs::write(file, text)?;
    }
    Ok(())
}

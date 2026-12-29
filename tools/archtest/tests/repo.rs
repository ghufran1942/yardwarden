//! Repository files: one version, locked builds, no weights or video,
//! migrations that do not change, licence notices and the project guide.

use std::{collections::BTreeSet, error::Error, fs, path::Path, process::Command};

use serde_json::Value;
use yw_archtest::{members, root};

type Outcome = Result<(), Box<dyn Error>>;
/// (licence, package name)
type Listed = BTreeSet<(String, String)>;

const FIXTURES: &str = "tests/fixtures/";
const FIXTURE_LIMIT: u64 = 256 * 1024;
/// ST-47
const WEIGHTS_AND_VIDEO: [&str; 6] = [".onnx", ".pt", ".mp4", ".mkv", ".h264", ".h265"];

fn read(root: &Path, path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))?)
}

/// The files that git tracks or would add, as paths below the root.
fn files(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(String::from_utf8(output.stdout)?
        .split_terminator('\0')
        .filter(|path| root.join(path).exists())
        .map(String::from)
        .collect())
}

/// The first `version = "..."` line of a TOML text.
fn toml_version(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
}

/// Each part with another version than `Cargo.toml`.
fn other_versions(root: &Path, members: &[Value]) -> Result<Vec<String>, Box<dyn Error>> {
    let cargo = read(root, "Cargo.toml")?;
    let version = toml_version(&cargo).ok_or("Cargo.toml has no version")?;
    let web: Value = serde_json::from_str(&read(root, "web/package.json")?)?;
    let worker = read(root, "worker/pyproject.toml")?;
    let mut found = vec![
        (
            "web/package.json".into(),
            web.get("version").and_then(Value::as_str),
        ),
        ("worker/pyproject.toml".into(), toml_version(&worker)),
    ];
    for package in members {
        let name = package["name"].as_str().unwrap_or_default().to_string();
        found.push((name, package["version"].as_str()));
    }
    Ok(found
        .iter()
        .filter(|(_, v)| *v != Some(version))
        .map(|(part, _)| format!("{part}: not version {version}"))
        .collect())
}

#[test]
fn all_parts_have_one_version() -> Outcome {
    let wrong = other_versions(&root()?, &members()?)?;
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

fn weights_and_fixtures(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut wrong = Vec::new();
    for path in files(root)? {
        if !path.starts_with(FIXTURES) {
            if WEIGHTS_AND_VIDEO.iter().any(|s| path.ends_with(s)) {
                wrong.push(format!("{path}: weights or video outside {FIXTURES}"));
            }
        } else if fs::metadata(root.join(&path))?.len() >= FIXTURE_LIMIT {
            wrong.push(format!("{path}: 256 KiB or more"));
        }
    }
    Ok(wrong)
}

#[test]
fn no_weights_or_video_and_small_fixtures() -> Outcome {
    let wrong = weights_and_fixtures(&root()?)?;
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

fn changed_migrations(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut wrong = Vec::new();
    let files = files(root)?;
    let migrations = files
        .iter()
        .filter_map(|p| p.strip_prefix("crates/store/migrations/"));
    for name in migrations {
        let path = format!("crates/store/migrations/{name}");
        if let Some(sql) = path.strip_suffix(".sha256") {
            if !files.iter().any(|f| f == sql) {
                wrong.push(format!("{sql} was removed"));
            }
            continue;
        }
        let output = Command::new("shasum")
            .args(["-a", "256", &path])
            .current_dir(root)
            .output()?;
        let hash = String::from_utf8(output.stdout)?;
        let recorded = read(root, &format!("{path}.sha256"))?;
        if !output.status.success() || hash.get(..64) != recorded.get(..64) {
            wrong.push(format!("{path} does not agree with its .sha256 file"));
        }
    }
    Ok(wrong)
}

#[test]
fn migrations_do_not_change() -> Outcome {
    let wrong = changed_migrations(&root()?)?;
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

fn unlocked_builds(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let files = files(root)?;
    let mut wrong = Vec::new();
    for lock in ["Cargo.lock", "web/package-lock.json", "worker/uv.lock"] {
        if !files.iter().any(|f| f == lock) {
            wrong.push(format!("{lock} is not in the repository"));
        }
    }
    let scanned = files.iter().filter(|p| {
        ["ci/", ".github/workflows/", "deploy/"]
            .iter()
            .any(|d| p.starts_with(d))
    });
    for path in scanned {
        // A command can continue on the next line.
        let text = read(root, path)?.replace("\\\n", " ");
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            let cargo = ["build", "test", "clippy", "nextest", "run", "metadata"]
                .iter()
                .any(|c| line.contains(&format!("cargo {c}")));
            let unlocked = (cargo && !line.contains("--locked"))
                || line.contains("npm install")
                || (line.contains("uv sync") && !line.contains("--frozen"));
            // An image of this repository has the prefix of the packages.
            let image = line.strip_prefix("image:").map(str::trim);
            let unpinned = image.is_some_and(|i| !i.contains("@sha256:") && !i.starts_with("yw-"));
            if unlocked || (path.starts_with("deploy/") && unpinned) {
                wrong.push(format!("{path}: {line}"));
            }
        }
    }
    Ok(wrong)
}

#[test]
fn builds_use_the_lock_files() -> Outcome {
    let wrong = unlocked_builds(&root()?)?;
    assert!(wrong.is_empty(), "not locked (ST-46): {wrong:#?}");
    Ok(())
}

/// The table rows of one section of the notices.
fn listed(notices: &str, section: &str) -> Result<Listed, Box<dyn Error>> {
    let (_, rest) = notices
        .split_once(&format!("\n## {section}"))
        .ok_or_else(|| format!("THIRD-PARTY-NOTICES.md has no section {section}"))?;
    let text = rest.split("\n## ").next().unwrap_or_default();
    let mut found = Listed::new();
    let rows = text
        .lines()
        .filter_map(|l| l.strip_prefix("| ")?.strip_suffix(" |")?.split_once(" | "));
    for (licence, names) in rows.filter(|(l, _)| !["Licence", "---"].contains(l)) {
        for name in names.split(", ") {
            found.insert((licence.into(), name.into()));
        }
    }
    Ok(found)
}

fn names(listed: &Listed) -> BTreeSet<String> {
    listed.iter().map(|(_, name)| name.clone()).collect()
}

/// The names of the packages of a `Cargo.lock` or `uv.lock` that come from a registry.
fn locked(root: &Path, path: &str) -> Result<BTreeSet<String>, Box<dyn Error>> {
    Ok(read(root, path)?
        .split("[[package]]")
        .filter(|block| {
            block.lines().any(|l| {
                l.starts_with("source = \"registry+") || l.starts_with("source = { registry")
            })
        })
        .filter_map(|block| {
            block
                .lines()
                .find_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'))
        })
        .map(String::from)
        .collect())
}

/// (licence, name) of each package of the npm lock file, which records both.
fn npm_locked(root: &Path) -> Result<Listed, Box<dyn Error>> {
    let lock: Value = serde_json::from_str(&read(root, "web/package-lock.json")?)?;
    let packages = lock.get("packages").and_then(Value::as_object);
    let packages = packages.ok_or("no packages")?;
    Ok(packages
        .iter()
        .filter(|(path, _)| !path.is_empty())
        .map(|(path, package)| {
            let folder = path.rsplit("node_modules/").next().unwrap_or(path);
            let name = package["name"].as_str().unwrap_or(folder);
            let licence = package["license"].as_str().unwrap_or("no licence");
            (licence.into(), name.into())
        })
        .collect())
}

/// Each fault of `LICENSE` and of the sections of `THIRD-PARTY-NOTICES.md`.
fn wrong_notices(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut wrong = Vec::new();
    let licence = read(root, "LICENSE")?;
    let head: Vec<_> = licence.lines().take(2).map(str::trim).collect();
    if head
        != [
            "GNU AFFERO GENERAL PUBLIC LICENSE",
            "Version 3, 19 November 2007",
        ]
    {
        wrong.push("LICENSE".to_owned());
    }
    let notices = read(root, "THIRD-PARTY-NOTICES.md")?;
    let programs: BTreeSet<String> = read(root, "ci/tools.lock")?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(String::from)
        .collect();
    if names(&listed(&notices, "Programs")?) != programs {
        wrong.push("Programs".to_owned());
    }
    for (section, lock) in [("Rust", "Cargo.lock"), ("Python", "worker/uv.lock")] {
        if names(&listed(&notices, section)?) != locked(root, lock)? {
            wrong.push(section.to_owned());
        }
    }
    if listed(&notices, "npm")? != npm_locked(root)? {
        wrong.push("npm".to_owned());
    }
    Ok(wrong)
}

#[test]
fn the_licence_is_agpl_and_the_notices_list_each_dependency() -> Outcome {
    let wrong = wrong_notices(&root()?)?;
    assert!(wrong.is_empty(), "not as the lock files: {wrong:?}");
    Ok(())
}

fn has_todo(root: &Path) -> Result<bool, Box<dyn Error>> {
    Ok(read(root, "CLAUDE.md")?.contains("TODO"))
}

#[test]
fn the_project_guide_is_complete() -> Outcome {
    assert!(!has_todo(&root()?)?, "CLAUDE.md has a TODO (G-34)");
    Ok(())
}

/// A repository with sample files. Git does not track them: the rules take the
/// files that it would add.
fn repository(name: &str, files: &[(&str, &str)]) -> Result<std::path::PathBuf, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    yw_archtest::sample(&root, files)?;
    let status = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&root)
        .status()?;
    assert!(status.success(), "git init");
    Ok(root)
}

#[test]
fn weights_and_large_fixtures_are_found() -> Outcome {
    let large = "x".repeat(256 * 1024);
    let root = repository(
        "weights",
        &[
            ("a.onnx", ""),
            ("b.pt", ""),
            ("c.mp4", ""),
            ("d.mkv", ""),
            ("e.h264", ""),
            ("f.h265", ""),
            ("g.pts", ""),
            ("a/tests/fixtures/i.mp4", ""),
            (".gitignore", "ignored.onnx"),
            ("ignored.onnx", ""),
            ("tests/fixtures/large", &large),
            ("tests/fixtures/small.mp4", &large[1..]),
        ],
    )?;
    assert_eq!(
        weights_and_fixtures(&root)?,
        [
            "a.onnx: weights or video outside tests/fixtures/",
            "a/tests/fixtures/i.mp4: weights or video outside tests/fixtures/",
            "b.pt: weights or video outside tests/fixtures/",
            "c.mp4: weights or video outside tests/fixtures/",
            "d.mkv: weights or video outside tests/fixtures/",
            "e.h264: weights or video outside tests/fixtures/",
            "f.h265: weights or video outside tests/fixtures/",
            "tests/fixtures/large: 256 KiB or more",
        ]
    );
    // A git that fails must not give an empty list: no rule would see a file.
    // A broken file ".git" stops git: it does not look in the folders above.
    fs::remove_dir_all(root.join(".git"))?;
    fs::write(root.join(".git"), "broken")?;
    assert!(files(&root).is_err());
    Ok(())
}

#[test]
fn a_changed_or_removed_migration_is_found() -> Outcome {
    // The SHA-256 sum of no bytes.
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let root = repository(
        "migrations",
        &[
            ("crates/store/migrations/1.sql", ""),
            ("crates/store/migrations/1.sql.sha256", empty),
            ("crates/store/migrations/2.sql", "x"),
            ("crates/store/migrations/2.sql.sha256", empty),
            ("crates/store/migrations/3.sql", ""),
            ("crates/store/migrations/3.sql.sha256", empty),
            ("crates/store/migrations/4.sql.sha256", ""),
        ],
    )?;
    // Git tracks 3.sql, and then it is removed. shasum cannot read 4.sql.
    let migrations = root.join("crates/store/migrations");
    std::os::unix::fs::symlink(".", migrations.join("4.sql"))?;
    let status = Command::new("git")
        .args(["add", "."])
        .current_dir(&root)
        .status()?;
    assert!(status.success(), "git add");
    fs::remove_file(migrations.join("3.sql"))?;
    assert_eq!(
        changed_migrations(&root)?,
        [
            "crates/store/migrations/2.sql does not agree with its .sha256 file",
            "crates/store/migrations/3.sql was removed",
            "crates/store/migrations/4.sql does not agree with its .sha256 file",
        ]
    );
    Ok(())
}

#[test]
fn a_build_that_is_not_locked_is_found() -> Outcome {
    let ci = "cargo build\ncargo test\ncargo clippy\ncargo nextest run\ncargo run\ncargo metadata
npm install\nuv sync\ncargo build \\\n  --release\n# cargo build\ncargo test --locked
uv sync --frozen\ncargo fmt\nimage: a/b\n  # npm install\nnpm install # now";
    let deploy = "services:\nimage: a/b\nimage: a/b@sha256:0\nimage: yw-api\n  image: x/yw-api";
    let root = repository(
        "unlocked",
        &[
            ("ci/a.sh", ci),
            (".github/workflows/b.yml", "- run: npm install"),
            ("deploy/c.yml", deploy),
            ("docs/ci/d.md", "npm install"),
            ("ci/deploy/e.yml", "image: a/b"),
        ],
    )?;
    let mut expected = ["Cargo.lock", "web/package-lock.json", "worker/uv.lock"]
        .map(|lock| format!("{lock} is not in the repository"))
        .to_vec();
    expected.push(".github/workflows/b.yml: - run: npm install".to_owned());
    expected.extend(
        [
            "cargo build",
            "cargo test",
            "cargo clippy",
            "cargo nextest run",
            "cargo run",
            "cargo metadata",
            "npm install",
            "uv sync",
            "cargo build    --release",
            "npm install # now",
        ]
        .map(|line| format!("ci/a.sh: {line}")),
    );
    expected.extend(["image: a/b", "image: x/yw-api"].map(|line| format!("deploy/c.yml: {line}")));
    assert_eq!(unlocked_builds(&root)?, expected);
    Ok(())
}

#[test]
fn an_empty_repository_has_only_no_lock_files() -> Outcome {
    let root = repository("empty", &[("a.txt", "")])?;
    assert_eq!(weights_and_fixtures(&root)?.len(), 0);
    assert_eq!(changed_migrations(&root)?.len(), 0);
    assert_eq!(unlocked_builds(&root)?.len(), 3);
    let locks = [
        ("Cargo.lock", ""),
        ("web/package-lock.json", ""),
        ("worker/uv.lock", ""),
        ("ci/a.sh", "cargo test --locked\nuv sync --frozen"),
    ];
    let root = repository("locked", &locks)?;
    assert_eq!(unlocked_builds(&root)?.len(), 0);
    Ok(())
}

#[test]
fn another_version_is_found() -> Outcome {
    let root = repository(
        "versions",
        &[
            ("Cargo.toml", "version = \"1.0.0\""),
            ("web/package.json", r#"{"version": "1.0.1"}"#),
            ("worker/pyproject.toml", "version = \"0.9.0\""),
        ],
    )?;
    let members = [
        serde_json::json!({"name": "a", "version": "1.0.0"}),
        serde_json::json!({"name": "b", "version": "1.1.0"}),
    ];
    assert_eq!(
        other_versions(&root, &members)?,
        [
            "web/package.json: not version 1.0.0",
            "worker/pyproject.toml: not version 1.0.0",
            "b: not version 1.0.0",
        ]
    );
    assert_eq!(other_versions(&root, &[])?.len(), 2);
    let same = [
        ("Cargo.toml", "version = \"1.0.0\""),
        ("web/package.json", r#"{"version": "1.0.0"}"#),
        ("worker/pyproject.toml", "version = \"1.0.0\""),
    ];
    let root = repository("versions_same", &same)?;
    assert_eq!(other_versions(&root, &members[..1])?.len(), 0);
    Ok(())
}

#[test]
fn wrong_notices_and_a_todo_are_found() -> Outcome {
    let notices = "
## Programs\n| Licence | Name |\n| --- | --- |\n| MIT | tool |
## Rust\n| MIT | a, b |\n## Python\n| MIT | c, d |\n## npm\n| MIT | e, @f/g |\n| no licence | h |\n";
    let npm = r#"{"packages": {"": {}, "node_modules/e": {"license": "MIT"},
        "node_modules/x/node_modules/@f/g": {"license": "MIT"},
        "node_modules/i": {"name": "h"}}}"#;
    let cargo = "[[package]]\nname = \"a\"\nsource = \"registry+x\"\n[[package]]\nname = \"b\"\nsource = \"registry+x\"\n[[package]]\nname = \"ours\"\n# source = \"registry+\n";
    let uv = "[[package]]\nname = \"c\"\nsource = { registry = \"x\" }\n[[package]]\nname = \"d\"\nsource = { registry = \"x\" }\n[[package]]\nname = \"ours\"\nsource = { editable = \".\" }\n# source = { registry\n";
    let head = "  GNU AFFERO GENERAL PUBLIC LICENSE\n  Version 3, 19 November 2007\n";
    let good = [
        ("LICENSE", head),
        ("THIRD-PARTY-NOTICES.md", notices),
        ("ci/tools.lock", "# a comment\ntool 1 x # pinned\n"),
        ("Cargo.lock", cargo),
        ("worker/uv.lock", uv),
        ("web/package-lock.json", npm),
        ("CLAUDE.md", "done"),
    ];
    let root = repository("notices", &good)?;
    assert_eq!(wrong_notices(&root)?, Vec::<String>::new());
    assert!(!has_todo(&root)?);
    let bad = [
        ("LICENSE", "MIT License\n"),
        ("THIRD-PARTY-NOTICES.md", notices),
        ("ci/tools.lock", "tool 1 x\nmore 1 x\n"),
        ("Cargo.lock", ""),
        ("worker/uv.lock", ""),
        (
            "web/package-lock.json",
            r#"{"packages": {"node_modules/e": {"license": "GPL"}}}"#,
        ),
        ("CLAUDE.md", "TODO"),
    ];
    let root = repository("notices_wrong", &bad)?;
    assert_eq!(
        wrong_notices(&root)?,
        ["LICENSE", "Programs", "Rust", "Python", "npm"]
    );
    assert!(has_todo(&root)?);
    Ok(())
}

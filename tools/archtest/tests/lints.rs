//! The lint tables, their copies and the lint settings files: ST-58 (G-02, G-03).

use std::{collections::BTreeMap, error::Error, fs, path::Path};

use serde_json::{Value, json};
use yw_archtest::{members, root};

type Outcome = Result<(), Box<dyn Error>>;

/// Dotted key to value, such as `lints.clippy.all.level` to `"warn"`.
type Table = BTreeMap<String, String>;

/// The lint settings files that may exist.
const SETTINGS: [&str; 2] = ["clippy.toml", "crates/store/clippy.toml"];

/// The lists of `crates/store/clippy.toml` with the paths that ST-17 names.
const ST_17: [(&str, &[&str]); 3] = [
    ("disallowed-macros", &["std::format"]),
    (
        "disallowed-methods",
        &[
            "sqlx::raw_sql",
            "sqlx::AssertSqlSafe",
            "sqlx::QueryBuilder::new",
            "sqlx::QueryBuilder::push",
            "sqlx::QueryBuilder::with_arguments",
            "sqlx::QueryBuilder::separated",
            "sqlx::QueryBuilder::push_values",
            "sqlx::query_builder::Separated::push",
            "sqlx::query_builder::Separated::push_unseparated",
            "std::string::String::leak",
            "std::boxed::Box::leak",
            "std::vec::Vec::leak",
            "std::ffi::OsString::leak",
            "std::path::PathBuf::leak",
        ],
    ),
    (
        "disallowed-types",
        &[
            "sqlx::AssertSqlSafe",
            "sqlx::QueryBuilder",
            "std::sync::LazyLock",
            "std::sync::OnceLock",
            "tokio::sync::OnceCell",
        ],
    ),
];

/// The parts of TOML text between each `separator` that is not in a string or in
/// brackets, without comments and without blanks outside strings.
fn split(text: &str, separator: char) -> Vec<String> {
    let mut parts = vec![String::new()];
    let (mut quote, mut escaped, mut comment, mut depth) = (None, false, false, 0_usize);
    for c in text.chars() {
        comment &= c != '\n';
        if comment {
            continue;
        }
        if quote.is_none() {
            if c == separator && depth == 0 {
                parts.push(String::new());
                continue;
            }
            match c {
                '#' => comment = true,
                '"' | '\'' => quote = Some(c),
                '[' | '{' => depth += 1,
                ']' | '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            if comment || c.is_whitespace() {
                continue;
            }
        } else if !escaped && quote == Some(c) {
            quote = None;
        }
        escaped = !escaped && c == '\\' && quote == Some('"');
        if let Some(part) = parts.last_mut() {
            // A comma after the last item does not change an array.
            if c == ']' && quote.is_none() && part.ends_with(',') {
                part.pop();
            }
            part.push(c);
        }
    }
    parts.retain(|p| !p.is_empty());
    parts
}

/// Adds `key=value` below `prefix`; an inline table gives one entry for each key.
fn add(table: &mut Table, prefix: &str, entry: &str) {
    let Some((key, value)) = entry.split_once('=') else {
        return;
    };
    let key = format!("{prefix}{key}");
    match value.strip_prefix('{').and_then(|v| v.strip_suffix('}')) {
        Some(inner) => {
            for entry in split(inner, ',') {
                add(table, &format!("{key}."), &entry);
            }
        }
        None => {
            table.insert(key, value.to_owned());
        }
    }
}

/// All keys of a TOML file. Only the parts of TOML that the two file types use.
fn read(path: &Path) -> Result<Table, Box<dyn Error>> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (mut table, mut prefix) = (Table::new(), String::new());
    for line in split(&text, '\n') {
        if line.starts_with('[') {
            prefix = format!("{}.", line.trim_matches(['[', ']']));
        } else {
            add(&mut table, &prefix, &line);
        }
    }
    Ok(table)
}

/// The keys of the two tables that do not have the same value.
fn differences<'a>(one: &'a Table, other: &'a Table) -> Vec<&'a String> {
    let mut keys: Vec<&String> = one.keys().chain(other.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.retain(|&k| one.get(k) != other.get(k));
    keys
}

#[test]
fn differences_gives_each_key_with_another_value() {
    let table = |pairs: [(&str, &str); 3]| -> Table {
        let owned = pairs.map(|(k, v)| (k.to_owned(), v.to_owned()));
        owned.into_iter().collect()
    };
    let one = table([("a", "1"), ("b", "2"), ("c", "3")]);
    let other = table([("a", "1"), ("b", "0"), ("d", "4")]);
    assert_eq!(differences(&one, &other), ["b", "c", "d"]);
    assert_eq!(differences(&one, &one).len(), 0);
    assert_eq!(differences(&Table::new(), &Table::new()).len(), 0);
}

/// The `lints` tables of the workspace.
fn workspace_lints(root: &Path) -> Result<Table, Box<dyn Error>> {
    Ok(read(&root.join("Cargo.toml"))?
        .into_iter()
        .filter_map(|(k, v)| Some((k.strip_prefix("workspace.")?.to_owned(), v)))
        .filter(|(k, _)| k.starts_with("lints."))
        .collect())
}

/// Each member with lints that are not those of the workspace.
fn other_lints(root: &Path, members: &[Value]) -> Result<Vec<String>, Box<dyn Error>> {
    let mut tables = workspace_lints(root)?;
    let inherits = Table::from([("lints.workspace".to_owned(), "true".to_owned())]);
    // ST-05: a copy may differ in this key only.
    let unsafe_code = "lints.rust.unsafe_code";
    tables.remove(unsafe_code);
    let mut wrong = Vec::new();
    for package in members {
        let manifest = package["manifest_path"]
            .as_str()
            .ok_or("no manifest_path")?;
        let manifest = Path::new(manifest);
        let folder = manifest.parent().ok_or("no folder")?.strip_prefix(root)?;
        let mut lints = read(manifest)?;
        lints.retain(|k, _| k.starts_with("lints."));
        if lints == inherits {
            continue;
        }
        let folder_name = folder.display();
        if folder == Path::new("crates/framebus") || folder.starts_with("crates/adapters") {
            lints.remove(unsafe_code);
            let keys = differences(&tables, &lints);
            if !keys.is_empty() {
                wrong.push(format!("{folder_name}: the copy differs in {keys:?}"));
            }
        } else {
            wrong.push(format!("{folder_name}: no `[lints] workspace = true`"));
        }
    }
    Ok(wrong)
}

#[test]
fn each_crate_has_the_workspace_lints() -> Outcome {
    let root = root()?;
    assert!(
        !workspace_lints(&root)?.is_empty(),
        "no [workspace.lints] in Cargo.toml"
    );
    let members = members()?;
    assert!(!members.is_empty(), "no workspace member");
    let wrong = other_lints(&root, &members)?;
    assert!(wrong.is_empty(), "ST-58: {wrong:#?}");
    Ok(())
}

/// Clippy reads `crates/store/clippy.toml` in place of the root file.
/// The root keys that `crates/store/clippy.toml` does not copy.
fn keys_not_copied(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let ours = read(&root.join("clippy.toml"))?;
    assert!(!ours.is_empty(), "no key in clippy.toml");
    let store = read(&root.join("crates/store/clippy.toml"))?;
    let mut keys = differences(&ours, &store);
    // The store has more keys of its own.
    keys.retain(|&k| ours.contains_key(k));
    Ok(keys.into_iter().cloned().collect())
}

#[test]
fn store_clippy_toml_has_the_root_keys() -> Outcome {
    let keys = keys_not_copied(&root()?)?;
    assert!(
        keys.is_empty(),
        "ST-58: crates/store/clippy.toml differs from clippy.toml in {keys:?}"
    );
    Ok(())
}

/// Clippy reads the nearest file, so one more file turns off the root keys or
/// the store bans for the crates below it.
fn settings_files(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut open = vec![root.to_path_buf()];
    let mut found = Vec::new();
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // Build output, installed packages and other worktrees.
            if [".git", ".devteam", ".venv", "node_modules", "target"].contains(&&*name) {
                continue;
            }
            if entry.file_type()?.is_dir() {
                open.push(entry.path());
            } else if name == "clippy.toml" || name == ".clippy.toml" {
                found.push(entry.path().strip_prefix(root)?.display().to_string());
            }
        }
    }
    found.sort();
    Ok(found)
}

#[test]
fn no_other_clippy_toml_exists() -> Outcome {
    let found = settings_files(&root()?)?;
    assert_eq!(found, SETTINGS, "ST-58: the lint settings files");
    Ok(())
}

/// The `path` of each item of a list in a `clippy.toml`.
fn paths(list: &str) -> Vec<String> {
    let inner = list.strip_prefix('[').and_then(|v| v.strip_suffix(']'));
    split(inner.unwrap_or_default(), ',')
        .into_iter()
        .filter_map(|item| {
            let mut table = Table::new();
            add(&mut table, "", &format!("item={item}"));
            let path = table.remove("item.path").or_else(|| table.remove("item"))?;
            Some(path.trim_matches(['"', '\'']).to_owned())
        })
        .collect()
}

/// "list: path" for each path of ST-17 that the settings do not have.
fn missing_st_17(store: &Table) -> Vec<String> {
    let mut missing = Vec::new();
    for (list, expected) in ST_17 {
        let found = paths(store.get(list).map_or("", String::as_str));
        for path in expected {
            if !found.iter().any(|p| p == path) {
                missing.push(format!("{list}: {path}"));
            }
        }
    }
    missing
}

#[test]
fn store_clippy_toml_has_each_st_17_path() -> Outcome {
    let missing = missing_st_17(&read(&root()?.join("crates/store/clippy.toml"))?);
    assert!(
        missing.is_empty(),
        "ST-17: crates/store/clippy.toml does not have {missing:#?}"
    );
    Ok(())
}

#[test]
fn a_toml_text_is_read_by_its_keys() -> Outcome {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("toml_keys");
    let text = r#"# a = 1, "[
a = [ "x # y", 'z', ] # b = 2
[t.u]
b = { c = "d , e", f = [1, 2] }
g = "\" # h"
i = 'j\'
k = "l\\"
m = 1
n = ",]"
"#;
    yw_archtest::sample(&root, &[("x.toml", text)])?;
    let expected = [
        ("a", r#"["x # y",'z']"#),
        ("t.u.b.c", r#""d , e""#),
        ("t.u.b.f", "[1,2]"),
        ("t.u.g", r#""\" # h""#),
        ("t.u.i", r"'j\'"),
        ("t.u.k", r#""l\\""#),
        ("t.u.m", "1"),
        ("t.u.n", r#"",]""#),
    ];
    let expected: Table = expected
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .into_iter()
        .collect();
    assert_eq!(read(&root.join("x.toml"))?, expected);
    assert_eq!(
        paths(r#"["a::b", { path = 'c::d', reason = "e" }]"#),
        ["a::b", "c::d"]
    );
    assert_eq!(missing_st_17(&Table::new()).len(), 20);
    for (macros, missing) in [
        (r#"["x"]"#, 20),
        (r#"["x", "std::format"]"#, 19),
        (r#"["std::format", "x"]"#, 19),
    ] {
        let store = Table::from([("disallowed-macros".to_owned(), macros.to_owned())]);
        assert_eq!(missing_st_17(&store).len(), missing, "{macros}");
    }
    assert_eq!(paths("[]").len(), 0);
    Ok(())
}

#[test]
fn other_lint_settings_are_found() -> Outcome {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("lint_settings");
    let workspace = "[workspace.lints.rust]\nunsafe_code = 'forbid'\nx = 'deny'\n[workspace.package]\ny = 1\n[workspace.metadata.lints]\nz = 1";
    let inherits = "[lints]\nworkspace = true\n[package.metadata.lints]\nz = 1";
    let copy = "[lints.rust]\nunsafe_code = 'allow'\nx = 'deny'";
    let other = "[lints.rust]\nx = 'allow'";
    let mut files = vec![
        ("Cargo.toml", workspace),
        ("clippy.toml", "a = 1\nb = 2\nd = 1\ne = 5"),
        ("crates/store/clippy.toml", "a = 1\nb = 3\nc = 4\ne = 5"),
        ("crates/a/Cargo.toml", inherits),
        ("crates/framebus/Cargo.toml", copy),
        ("crates/adapters/b/Cargo.toml", copy),
        ("crates/adapters/c/Cargo.toml", other),
        ("crates/d/Cargo.toml", copy),
        ("crates/d/.clippy.toml", ""),
    ];
    let left_out = [".git", ".devteam", ".venv", "node_modules", "target"]
        .map(|folder| format!("{folder}/clippy.toml"));
    files.extend(left_out.iter().map(|f| (f.as_str(), "")));
    yw_archtest::sample(&root, &files)?;
    let members = [
        "crates/a",
        "crates/framebus",
        "crates/adapters/b",
        "crates/adapters/c",
        "crates/d",
    ]
    .map(|c| json!({"manifest_path": root.join(c).join("Cargo.toml")}));
    assert_eq!(
        other_lints(&root, &members)?,
        [
            r#"crates/adapters/c: the copy differs in ["lints.rust.x"]"#,
            "crates/d: no `[lints] workspace = true`",
        ]
    );
    assert_eq!(other_lints(&root, &[])?.len(), 0);
    assert_eq!(keys_not_copied(&root)?, ["b", "d"]);
    assert_eq!(
        settings_files(&root)?,
        [
            "clippy.toml",
            "crates/d/.clippy.toml",
            "crates/store/clippy.toml"
        ]
    );
    Ok(())
}

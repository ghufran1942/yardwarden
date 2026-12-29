//! The required tests of `required-tests.toml` (G-13): a source file with code
//! has its test file, and that file has code too.

use std::{collections::BTreeSet, error::Error, fs, io::ErrorKind, path::Path};

use yw_archtest::{root, scan::tokens};

type Outcome = Result<(), Box<dyn Error>>;

/// The rules that G-13 names.
const RULES: [&str; 9] = [
    "ST-16", "ST-30", "ST-32", "ST-33", "ST-34", "ST-43", "ST-49", "ST-54", "ST-57",
];

/// (rule, source, test) of each line. Only the part of TOML that the list uses.
fn entries(list: &str) -> Result<Vec<(&str, &str, &str)>, String> {
    let mut rule = "";
    let mut found = Vec::new();
    for line in list.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            rule = name;
            continue;
        }
        let pair = line
            .strip_prefix('"')
            .and_then(|l| l.strip_suffix('"'))
            .and_then(|l| l.split_once("\" = \""));
        let (source, test) = pair.ok_or_else(|| format!("not a line of the list: {line}"))?;
        found.push((rule, source, test));
    }
    Ok(found)
}

/// True when the file exists and has more than blank lines and comments.
fn has_code(path: &Path) -> Result<bool, Box<dyn Error>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(format!("{}: {e}", path.display()).into()),
    };
    if path.extension().is_some_and(|e| e == "py") {
        let mut lines = text.lines().map(str::trim);
        return Ok(lines.any(|l| !l.is_empty() && !l.starts_with('#')));
    }
    Ok(!tokens(&text).is_empty())
}

/// Each line with a source that has code and a test that has none.
fn without_test(
    root: &Path,
    entries: &[(&str, &str, &str)],
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut wrong = Vec::new();
    for (rule, source, test) in entries {
        if has_code(&root.join(source))? && !has_code(&root.join(test))? {
            wrong.push(format!(
                "{rule}: {source} has code, so {test} must have code"
            ));
        }
    }
    Ok(wrong)
}

#[test]
fn a_source_with_code_and_no_test_is_found() -> Outcome {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("required_list");
    yw_archtest::sample(
        &root,
        &[
            ("a.rs", "fn a() {}"),
            ("a_test.rs", "// later"),
            ("b.rs", "// later"),
            ("c.rs", "fn c() {}"),
            ("c_test.rs", "fn t() {}"),
            ("d.rs", "fn d() {}"),
        ],
    )?;
    let list = "# a\n\n[ST-1]\n\"a.rs\" = \"a_test.rs\"\n\"b.rs\" = \"b_test.rs\"\n\"c.rs\" = \"c_test.rs\"\n  # b\n\"d.rs\" = \"d_test.rs\"";
    assert_eq!(
        without_test(&root, &entries(list)?)?,
        [
            "ST-1: a.rs has code, so a_test.rs must have code",
            "ST-1: d.rs has code, so d_test.rs must have code",
        ]
    );
    assert_eq!(entries("")?.len(), 0);
    assert_eq!(without_test(&root, &[])?.len(), 0);
    assert!(entries("a.rs = b.rs").is_err());
    assert!(entries("\"a.rs\" = \"b.rs\" # c").is_err());
    Ok(())
}

#[test]
fn no_file_or_comments_only_is_no_code() -> Outcome {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for (name, text, code) in [
        ("required_comments.rs", "// a\n/* b */\n", false),
        ("required_code.rs", "// a\nfn a() {}\n", true),
        ("required_comments.py", "  \n  # a\n", false),
        ("required_code.py", "# a\nx = 1  # b\n", true),
        ("required_plain", "# a\n", true),
    ] {
        fs::write(folder.join(name), text)?;
        assert_eq!(has_code(&folder.join(name))?, code, "{name}");
    }
    assert!(!has_code(&folder.join("required_absent.rs"))?);
    Ok(())
}

#[test]
fn source_with_code_has_its_test() -> Outcome {
    let root = root()?;
    let list = fs::read_to_string(root.join("tools/archtest/required-tests.toml"))?;
    let entries = entries(&list)?;
    let rules: BTreeSet<_> = entries.iter().map(|(rule, ..)| *rule).collect();
    assert_eq!(rules, BTreeSet::from(RULES), "the rules of the list");
    let wrong = without_test(&root, &entries)?;
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

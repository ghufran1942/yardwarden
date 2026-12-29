//! Secret types: ST-29.

use std::{error::Error, path::Path};

use yw_archtest::scan::{self, Token, text};

const SECRET_NAMES: &[&str] = &["password", "token", "secret", "private_key"];

/// `Secret<_>` or a type with a name that ends in `Hash`, also in an `Option`.
fn is_safe(kind: &str) -> bool {
    let kind = kind.strip_prefix("Option<").unwrap_or(kind);
    let outer = kind.split(['<', '>']).next().unwrap_or_default();
    let last = outer.rsplit("::").next().unwrap_or_default();
    last == "Secret" || last.ends_with("Hash")
}

/// The type that starts at `i`, up to the end of its field.
fn field_type(tokens: &[Token], i: usize) -> String {
    let mut depth = 0_i32;
    let mut kind = String::new();
    for (_, token) in tokens.iter().skip(i) {
        match token.as_str() {
            "<" | "(" | "[" => depth += 1,
            ">" | ")" | "]" => depth -= 1,
            "," | "}" if depth == 0 => break,
            _ => {}
        }
        kind.push_str(token);
    }
    kind
}

/// "line: name" for each field with a secret name and a plain type.
fn plain_secrets(tokens: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    for (start, (_, word)) in tokens.iter().enumerate() {
        if word != "struct" && word != "enum" {
            continue;
        }
        // A struct with no `{` before its `;` has no named field.
        let end = scan::item_end(tokens, start);
        let Some(open) = (start..end).find(|&i| text(tokens, i) == "{") else {
            continue;
        };
        for i in open..end {
            let name = i.checked_sub(1).map_or("", |j| text(tokens, j));
            let lower = name.to_lowercase();
            if text(tokens, i) == ":"
                && SECRET_NAMES.iter().any(|s| lower.contains(s))
                && !is_safe(&field_type(tokens, i + 1))
            {
                let line = tokens.get(i).map_or(0, |t| t.0);
                found.push(format!("{line}: {name}"));
            }
        }
    }
    found
}

#[test]
fn finds_a_plain_secret_field() {
    let source = "struct A<T> where T: B { password: Secret<String>, token_hash: TokenHash,
        key: u8, api_token: Option<String> }
        enum C { D { secret: Vec<u8> } }
        struct E(String); fn f(password: &str) {}";
    let found = plain_secrets(&scan::tokens(source));
    assert_eq!(found, ["2: api_token", "3: secret"]);
    for good in ["", "struct A {} struct B { key: u8, token: Secret<u8> }"] {
        assert_eq!(plain_secrets(&scan::tokens(good)).len(), 0, "{good}");
    }
}

fn secret_fields(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let folders = ["crates", "services"];
    let mut found = Vec::new();
    for (file, source) in scan::files(root, &folders, &[".rs"])? {
        if file.contains("/tests/") {
            continue;
        }
        let tokens = scan::product(&scan::tokens(&source));
        found.extend(plain_secrets(&tokens).iter().map(|f| format!("{file}:{f}")));
    }
    Ok(found)
}

#[test]
fn secret_fields_have_the_secret_type() -> Result<(), Box<dyn Error>> {
    let found = secret_fields(&yw_archtest::root()?)?;
    assert!(found.is_empty(), "ST-29: {found:#?}");
    Ok(())
}

#[test]
fn each_secret_name_in_product_code_is_found() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("secret_fields");
    let source = "struct A {\n Password: String,\n token: u8,\n secret: u8,\n private_key: u8,
 password_a: x::Secret<u8>,\n password_b: Vec<Secret<u8>>,\n password_c: Hashed,
 token_b: Option<TokenHash>,\n password_d: (TokenHash, u8),\n password_e: (u8, u8),\n key: x::Secret<u8>,
 token_hash: TokenHash }\nstruct D<const MAX_TOKEN: usize>([u8; 2]);\nfn f(password: u8) {}\n#[cfg(test)]\nstruct B { token: u8 }";
    let one = "struct C { token: u8 }";
    yw_archtest::sample(
        &root,
        &[
            ("crates/a/src/lib.rs", source),
            ("crates/a/tests/t.rs", one),
            ("services/b/src/lib.rs", one),
        ],
    )?;
    assert_eq!(
        secret_fields(&root)?,
        [
            "crates/a/src/lib.rs:2: Password",
            "crates/a/src/lib.rs:3: token",
            "crates/a/src/lib.rs:4: secret",
            "crates/a/src/lib.rs:5: private_key",
            "crates/a/src/lib.rs:7: password_b",
            "crates/a/src/lib.rs:8: password_c",
            "crates/a/src/lib.rs:10: password_d",
            "crates/a/src/lib.rs:11: password_e",
            "services/b/src/lib.rs:1: token",
        ]
    );
    Ok(())
}

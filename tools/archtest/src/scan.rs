//! Reads source files for the scan tests. Comments give no token, so a rule
//! never fails on a comment.

use std::{error::Error, fs, path::Path};

/// A line number with a name, a `::`, one other sign, or a string literal. A
/// string literal starts with `"`, so it never equals a name.
pub type Token = (usize, String);

/// The files with one of the `extensions` in `paths`, as (path below `root`,
/// text). This crate is left out: it holds the lists of forbidden names.
///
/// # Errors
///
/// A path does not exist, or a file cannot be read.
pub fn files(
    root: &Path,
    paths: &[&str],
    extensions: &[&str],
) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let mut found = Vec::new();
    let mut open: Vec<_> = paths.iter().map(|p| root.join(p)).collect();
    while let Some(path) = open.pop() {
        let relative = path.strip_prefix(root)?.to_string_lossy().into_owned();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if ["target", "node_modules", ".venv"].contains(&&*name) || relative == "tools/archtest" {
            continue;
        }
        if path.is_dir() {
            for entry in fs::read_dir(&path)? {
                open.push(entry?.path());
            }
        } else if extensions.iter().any(|e| name.ends_with(e)) {
            found.push((relative, fs::read_to_string(&path)?));
        } else if !path.exists() {
            return Err(format!("{relative} does not exist").into());
        }
    }
    found.sort();
    Ok(found)
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The tokens of a Rust source text.
pub fn tokens(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied().unwrap_or('\0');
    let (mut found, mut line, mut i) = (Vec::new(), 1, 0);
    while i < chars.len() {
        let (start, c) = (i, at(i));
        i += 1;
        if c == '/' && at(i) == '/' {
            while i < chars.len() && at(i) != '\n' {
                i += 1;
            }
        } else if c == '/' && at(i) == '*' {
            let mut depth = 0;
            i = start;
            while i < chars.len() {
                let step = match (at(i), at(i + 1)) {
                    ('/', '*') => 1,
                    ('*', '/') => -1,
                    _ => 0,
                };
                depth += step;
                i += if step == 0 { 1 } else { 2 };
                if depth == 0 {
                    break;
                }
            }
        } else if c == '"' {
            while i < chars.len() && at(i) != '"' {
                i += if at(i) == '\\' { 2 } else { 1 };
            }
            i += 1;
            found.push((line, chars.iter().take(i - 1).skip(start).collect()));
        } else if c == '\'' && (at(i) == '\\' || at(i + 1) == '\'') {
            // An escape has one sign more: `'\''` ends after its second quote.
            i += if at(i) == '\\' { 3 } else { 2 };
            while i < chars.len() && at(i - 1) != '\'' {
                i += 1;
            }
        } else if is_name(c) {
            while is_name(at(i)) {
                i += 1;
            }
            let name: String = chars.iter().take(i).skip(start).collect();
            let hashes = chars.iter().skip(i).take_while(|&&c| c == '#').count();
            if ["r", "br", "cr"].contains(&name.as_str()) && at(i + hashes) == '"' {
                let body = i + hashes + 1;
                let closes = |j: usize| at(j) == '"' && (1..=hashes).all(|h| at(j + h) == '#');
                let end = (body..chars.len())
                    .find(|&j| closes(j))
                    .unwrap_or(chars.len());
                let text: String = chars.iter().take(end).skip(body).collect();
                found.push((line, format!("\"{text}")));
                i = end + 1 + hashes;
            } else {
                found.push((line, name));
            }
        } else if c == ':' && at(i) == ':' {
            i += 1;
            found.push((line, "::".into()));
        } else if !c.is_whitespace() {
            found.push((line, c.into()));
        }
        line += chars
            .iter()
            .take(i)
            .skip(start)
            .filter(|&&c| c == '\n')
            .count();
    }
    found
}

/// The text of the token at `i`, or "" after the last one.
pub fn text(tokens: &[Token], i: usize) -> &str {
    tokens.get(i).map_or("", |t| t.1.as_str())
}

/// The index after the item that starts at `i`: after its `{}` block, or after
/// its `;`.
pub fn item_end(tokens: &[Token], mut i: usize) -> usize {
    let (mut braces, mut others) = (0_i32, 0_i32);
    while i < tokens.len() {
        match text(tokens, i) {
            "{" => braces += 1,
            "(" | "[" => others += 1,
            ")" | "]" => others -= 1,
            "}" => {
                braces -= 1;
                if braces <= 0 {
                    return i + 1;
                }
            }
            ";" if braces == 0 && others == 0 => return i + 1,
            _ => {}
        }
        i += 1;
    }
    i
}

/// The tokens without each item that starts where `starts` is true.
fn without(tokens: &[Token], starts: impl Fn(&[Token]) -> bool) -> Vec<Token> {
    let (mut kept, mut i) = (Vec::new(), 0);
    while let Some(token) = tokens.get(i) {
        if tokens.get(i..).is_some_and(&starts) {
            i = item_end(tokens, i);
        } else {
            kept.push(token.clone());
            i += 1;
        }
    }
    kept
}

/// The tokens without the `#[cfg(test)]` items.
pub fn product(tokens: &[Token]) -> Vec<Token> {
    let marker = ["#", "[", "cfg", "(", "test", ")", "]"];
    without(tokens, |rest| {
        rest.len() >= marker.len() && rest.iter().zip(marker).all(|(t, m)| t.1 == m)
    })
}

/// The tokens without the functions with the tag `t3` (a name `t3_*`).
pub fn without_t3(tokens: &[Token]) -> Vec<Token> {
    without(tokens, |rest| {
        text(rest, 0) == "fn" && text(rest, 1).starts_with("t3_")
    })
}

/// Reads one path or use tree at `i`, adds its full paths, and returns the
/// index after it.
fn tree(tokens: &[Token], mut i: usize, prefix: &str, found: &mut Vec<Token>) -> usize {
    let line = tokens.get(i).map_or(0, |t| t.0);
    let mut path = format!("{prefix}{}", text(tokens, i));
    i += 1;
    while text(tokens, i) == "::" {
        match text(tokens, i + 1) {
            "{" => {
                i += 2;
                while i < tokens.len() && text(tokens, i) != "}" {
                    i = tree(tokens, i, &format!("{path}::"), found);
                    while i < tokens.len() && !matches!(text(tokens, i), "," | "}") {
                        i += 1;
                    }
                    i += usize::from(text(tokens, i) == ",");
                }
                return i + 1;
            }
            next if next == "*" || next.starts_with(is_name) => {
                path = format!("{path}::{next}");
                i += 2;
            }
            _ => break,
        }
    }
    let path = path.strip_suffix("::self").unwrap_or(&path);
    found.push((line, path.to_owned()));
    i
}

/// Each path of two or more parts, with use trees written out, and each name
/// that follows `use` or `extern crate`.
pub fn paths(tokens: &[Token]) -> Vec<Token> {
    let (mut found, mut i) = (Vec::new(), 0);
    while i < tokens.len() {
        let before = i.checked_sub(1).map_or("", |j| text(tokens, j));
        let import = before == "use" || before == "crate";
        if text(tokens, i).starts_with(is_name) && (import || text(tokens, i + 1) == "::") {
            i = tree(tokens, i, "", &mut found);
        } else {
            i += 1;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_paths_but_no_comment_and_no_test_item() {
        let source = r##"// a::b
            /* /* */ c::d */
            use std::{fs, time::{self, Instant as Now}};
            const A: (&str, char) = (r#"e::f " {"#, '{');
            #[cfg(test)]
            mod tests { use g::h; }
            fn t3_slow() { i::j(); }
            fn k<'a>() { l::m::<u8>("n::o") }"##;
        let kept = without_t3(&product(&tokens(source)));
        let found: Vec<String> = paths(&kept).into_iter().map(|p| p.1).collect();
        assert_eq!(
            found,
            ["std::fs", "std::time", "std::time::Instant", "l::m"]
        );
        assert!(kept.contains(&(4, "\"e::f \" {".into())));
    }
}

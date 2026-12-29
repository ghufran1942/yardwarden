//! The source scan of the other tests, with short samples: G-24.

use std::{error::Error, fs, io, path::PathBuf};

use yw_archtest::scan::{self, Token};

fn words(tokens: &[Token]) -> Vec<&str> {
    tokens.iter().map(|t| t.1.as_str()).collect()
}

fn read(source: &str) -> Vec<String> {
    scan::tokens(source).into_iter().map(|t| t.1).collect()
}

fn paths(source: &str) -> Vec<String> {
    let found = scan::paths(&scan::tokens(source));
    found.into_iter().map(|p| p.1).collect()
}

/// A new folder with `names` as its files; each file holds its own name.
fn folder(test: &str, names: &[&str]) -> io::Result<PathBuf> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    match fs::remove_dir_all(&root) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    for name in names {
        let file = root.join(name);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file, name)?;
    }
    Ok(root)
}

#[test]
fn files_reads_the_extensions_below_the_paths_in_order() -> Result<(), Box<dyn Error>> {
    let root = folder(
        "scan_order",
        &[
            "crates/b/src/lib.rs",
            "crates/a/src/deep/mod.rs",
            "crates/a/Cargo.toml",
            "web/app.tsx",
            "web/app.ts",
            "other/no.rs",
        ],
    )?;
    let found = scan::files(&root, &["web", "crates"], &[".rs", ".ts"])?;
    let expected = [
        "crates/a/src/deep/mod.rs",
        "crates/b/src/lib.rs",
        "web/app.ts",
    ];
    assert_eq!(found, expected.map(|n| (n.to_owned(), n.to_owned())));
    Ok(())
}

#[test]
fn files_leaves_out_build_output_and_this_crate() -> Result<(), Box<dyn Error>> {
    let root = folder(
        "scan_left_out",
        &[
            "tools/archtest/tests/names.rs",
            "tools/ruletest/src/lib.rs",
            "tools/target/debug/out.rs",
            "tools/node_modules/a/index.rs",
            "tools/.venv/a.rs",
        ],
    )?;
    let found = scan::files(&root, &["tools"], &[".rs"])?;
    let names: Vec<&str> = found.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["tools/ruletest/src/lib.rs"]);
    Ok(())
}

#[test]
fn files_takes_a_file_as_a_path_and_refuses_an_absent_path() -> Result<(), Box<dyn Error>> {
    let root = folder("scan_one_file", &["a.rs", "b.toml"])?;
    let found = scan::files(&root, &["a.rs", "b.toml"], &[".rs"])?;
    assert_eq!(found, [("a.rs".to_owned(), "a.rs".to_owned())]);
    let error = scan::files(&root, &["a.rs", "crates"], &[".rs"]).err();
    assert_eq!(
        error.map(|e| e.to_string()),
        Some("crates does not exist".to_owned())
    );
    Ok(())
}

#[test]
fn tokens_are_names_path_marks_and_signs() {
    assert_eq!(
        read("let _a1: std::Größe = x / y * 2 */ -z;"),
        [
            "let", "_a1", ":", "std", "::", "Größe", "=", "x", "/", "y", "*", "2", "*", "/", "-",
            "z", ";"
        ]
    );
}

#[test]
fn comments_give_no_token_and_keep_the_line_numbers() {
    let source = "a // b \"c\n/* d\n/* e */\n'f' */ g\n//* h\ni /* j /* k */ l";
    let found = scan::tokens(source);
    assert_eq!(found, [(1, "a".into()), (4, "g".into()), (6, "i".into())]);
    assert_eq!(read("a /**/ b /*/ c */ d // e"), ["a", "b", "d"]);
}

#[test]
fn a_string_is_one_token_with_its_first_quote() {
    let found = scan::tokens("f(\"a \\\" // b\",\n\"c\nd\\\\\") e \"f g");
    let expected = [
        (1, "f"),
        (1, "("),
        (1, "\"a \\\" // b"),
        (1, ","),
        (2, "\"c\nd\\\\"),
        (3, ")"),
        (3, "e"),
        (3, "\"f g"),
    ];
    assert_eq!(found, expected.map(|(l, t)| (l, t.to_owned())));
}

#[test]
fn a_raw_string_ends_at_the_quote_with_its_hashes() {
    assert_eq!(read(r#"r"a\" b"#), ["\"a\\", "b"]);
    assert_eq!(
        read(r###"r##"c "# d"## e"###),
        ["\"c \"# d", "e"],
        "one hash does not close two"
    );
    assert_eq!(read(r##"br"f" cr#"g"h"# i"##), ["\"f", "\"g\"h", "i"]);
    assert_eq!(read("r#\"j k"), ["\"j k"]);
    assert_eq!(
        scan::tokens("r\"a\nb\" c"),
        [(1, "\"a\nb".into()), (2, "c".into())]
    );
}

#[test]
fn a_name_is_not_the_start_of_a_raw_string() {
    assert_eq!(read("r#type"), ["r", "#", "type"]);
    assert_eq!(read(r#"b"a" or"b""#), ["b", "\"a", "or", "\"b"]);
    assert_eq!(read("br + r"), ["br", "+", "r"]);
}

#[test]
fn a_character_gives_no_token() {
    for character in [
        "'a'",
        "'\"'",
        "'{'",
        "' '",
        r"'\n'",
        r"'\''",
        r"'\\'",
        r"'\x41'",
        r"'\u{1F600}'",
    ] {
        assert_eq!(read(&format!("= {character};")), ["=", ";"], "{character}");
    }
    assert_eq!(read(r"b'\'' x"), ["b", "x"]);
    assert_eq!(read(r"'\"), Vec::<String>::new());
    assert_eq!(scan::tokens("'\n' a"), [(2, "a".into())]);
}

#[test]
fn a_lifetime_is_a_quote_and_a_name() {
    assert_eq!(
        read("<'a, 'de> &'a T"),
        ["<", "'", "a", ",", "'", "de", ">", "&", "'", "a", "T"]
    );
}

#[test]
fn text_is_empty_after_the_last_token() {
    let tokens = scan::tokens("a b");
    assert_eq!(scan::text(&tokens, 1), "b");
    assert_eq!(scan::text(&tokens, 2), "");
}

#[test]
fn an_item_ends_after_its_block_or_its_semicolon() {
    for item in [
        "use a::b;",
        "const A: [u8; 4] = [0; 4];",
        "struct A(u8, [u8; 2]);",
        "fn f(a: [u8; 2]) { if a { b(); } else { c } }",
        "mod m { fn f() {} }",
        "}",
    ] {
        let tokens = scan::tokens(&format!("{item} next;"));
        let end = scan::item_end(&tokens, 0);
        assert_eq!(
            words(tokens.get(end..).unwrap_or_default()),
            ["next", ";"],
            "{item}"
        );
    }
    let tokens = scan::tokens("a; fn f() { b");
    assert_eq!(scan::item_end(&tokens, 2), tokens.len());
}

#[test]
fn product_leaves_out_each_test_item() {
    let source = "a;
        #[cfg(test)]
        use b::c;
        d;
        #[cfg(test)]
        #[allow(dead_code)]
        mod tests { fn e() { f; } }
        g;
        #[cfg(test)]";
    assert_eq!(
        words(&scan::product(&scan::tokens(source))),
        ["a", ";", "d", ";", "g", ";"]
    );
}

#[test]
fn product_keeps_other_attributes() {
    for source in [
        "#[cfg(unix)] mod a;",
        "#[cfg(not(test))] mod a;",
        "#[test] fn a() {}",
        "a; #",
        "a; #[cfg(test)",
    ] {
        let tokens = scan::tokens(source);
        assert_eq!(scan::product(&tokens), tokens, "{source}");
    }
}

#[test]
fn without_t3_leaves_out_only_the_functions_with_the_tag() {
    let source = "#[test] fn t3_slow() { sleep(); } fn fast() { t3_slow(); } use t3_fn;";
    assert_eq!(
        words(&scan::without_t3(&scan::tokens(source))),
        [
            "#", "[", "test", "]", "fn", "fast", "(", ")", "{", "t3_slow", "(", ")", ";", "}",
            "use", "t3_fn", ";"
        ]
    );
}

#[test]
fn paths_writes_out_each_use_tree() {
    let source = "use a;
        pub use b::c as d;
        use e::{self, f::{g, h as i}, j::*, k};
        use l::{
            m,
        };
        extern crate n;
        use o::{p};
        q::r();";
    let found = scan::paths(&scan::tokens(source));
    let expected = [
        (1, "a"),
        (2, "b::c"),
        (3, "e"),
        (3, "e::f::g"),
        (3, "e::f::h"),
        (3, "e::j::*"),
        (3, "e::k"),
        (5, "l::m"),
        (7, "n"),
        (8, "o::p"),
        (9, "q::r"),
    ];
    assert_eq!(found, expected.map(|(l, t)| (l, t.to_owned())));
}

#[test]
fn paths_reads_paths_in_code() {
    assert_eq!(
        paths("let x: ::a::B = c::d::<e::F>::g(h.i, j);"),
        ["a::B", "c::d", "e::F"]
    );
    assert_eq!(paths("crate::a::b(); self::c"), ["crate::a::b", "self::c"]);
    assert_eq!(
        paths("use a::{b::{c}, d}; e::f"),
        ["a::b::c", "a::d", "e::f"]
    );
    assert_eq!(paths("a b(c); d: e; f::"), ["f"]);
}

#[test]
fn paths_ends_at_the_end_of_a_tree_that_is_not_closed() {
    assert_eq!(paths("use a::{b, c::{d"), ["a::b", "a::c::d"]);
    assert_eq!(paths("use a::{b as"), ["a::b"]);
}

//! The architecture of the crate, as far as the text of its library code shows it (`GUIDE.md` §10,
//! "Architecture tests"). Each check counts the lines of a file of `src/` that match its pattern;
//! the count of every file must equal its entry in the allowlist `tests/architecture.allowlist`,
//! so that a new match fails and a removed one asks for the entry to shrink.
//!
//! Library code is every file under `src/` except test files (`tests.rs`, a directory `tests/`)
//! and the part of a file from its line `#[cfg(test)]` on.
//!
//! The checks:
//!
//! - `fixed-size`: outside `src/math/`, a line with a matrix or vector of a fixed dimension 1 to 3:
//!   `Matrix<…, n>` or `Vector<…, n>`, or an array `[e; n]` or `[[e; n]; n]` whose element `e` is a
//!   number type (`i8` … `i128`, `u8` … `u128`, `f32`, `f64`, `Rational`, `BigFraction`, `Ext`) or
//!   a number (`0`, `0_i64`, `1.0`, `Rational::ZERO`).
//! - `fixed-impl`: outside `src/math/`, a line `impl … Name<n, …>` or `impl … Name<n>` with a fixed
//!   dimension 1 to 3: an implementation for one dimension.
//! - `family-module`: a file of a generic layer (`src/analysis/`, `src/group/`, `src/lattice/`,
//!   `src/cartesian/`, `src/tensor/`, `src/op`) named after a family or a dimension (`plane`,
//!   `frieze`, `line`, `rod`, `layer`, `space`, `1d`, `2d`, `3d`), counted once per file.
//! - `point-to-affine`: a line with `to_affine`, the conversion of a point operation into an affine
//!   one.
//! - `symcrys`: a comment line that names symcrys as a source or a reason (the word `symcrys`, not
//!   as the name of the crate in backticks or in a path).
//!
//! An entry of the allowlist is `check path count kind reason`: `kind` is `permanent`, with the
//! mathematical reason, or `temporary`, with the item of the plan that removes it (`0.3`, `1.4`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const CHECKS: [&str; 5] = [
    "fixed-size",
    "fixed-impl",
    "family-module",
    "point-to-affine",
    "symcrys",
];

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The library files under `src/`, relative to it, with `/` as separator.
fn library_files() -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a readable directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "tests") {
                    walk(&path, root, out);
                }
            } else if path.extension().is_some_and(|e| e == "rs")
                && path.file_name().is_some_and(|n| n != "tests.rs")
            {
                let relative = path.strip_prefix(root).expect("under src");
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let root = crate_dir().join("src");
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}

/// The lines of a file before its line `#[cfg(test)]`.
fn library_lines(text: &str) -> Vec<&str> {
    text.lines()
        .take_while(|l| l.trim() != "#[cfg(test)]")
        .collect()
}

const NUMBER_TYPES: [&str; 15] = [
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "f32",
    "f64",
    "Rational",
    "BigFraction",
    "Ext",
];

/// Whether `e`, the element of an array `[e; n]`, is a number type or a number.
fn numeric_element(e: &str) -> bool {
    let e = e.trim();
    if NUMBER_TYPES.contains(&e) || e.starts_with("Rational::") || e == "Ext::ZERO" {
        return true;
    }
    let digits = e.strip_prefix('-').unwrap_or(e);
    digits.starts_with(|c: char| c.is_ascii_digit())
        && digits
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

fn is_dimension(s: &str) -> bool {
    matches!(s.trim(), "1" | "2" | "3")
}

/// The text between the bracket that opens at `open` and its closing partner.
fn bracketed(chars: &[char], open: usize, left: char, right: char) -> Option<(usize, String)> {
    let mut depth = 0;
    for (i, &c) in chars.iter().enumerate().skip(open) {
        if c == left {
            depth += 1;
        } else if c == right {
            depth -= 1;
            if depth == 0 {
                return Some((i, chars[open + 1..i].iter().collect()));
            }
        }
    }
    None
}

/// The last top-level argument of a generic list `A, B, n`.
fn last_argument(list: &str) -> &str {
    let mut depth = 0;
    let mut start = 0;
    for (i, c) in list.char_indices() {
        match c {
            '<' | '[' | '(' => depth += 1,
            '>' | ']' | ')' => depth -= 1,
            ',' if depth == 0 => start = i + 1,
            _ => {}
        }
    }
    &list[start..]
}

/// Whether an array `[e; n]` with a numeric element and a fixed dimension starts at `open`.
fn fixed_array(chars: &[char], open: usize) -> bool {
    let Some((_, inner)) = bracketed(chars, open, '[', ']') else {
        return false;
    };
    let Some((element, size)) = inner.rsplit_once(';') else {
        return false;
    };
    if !is_dimension(size) {
        return false;
    }
    let element = element.trim();
    if element.starts_with('[') {
        let inner: Vec<char> = element.chars().collect();
        return fixed_array(&inner, 0);
    }
    numeric_element(element)
}

fn fixed_size(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    for (i, _) in line.char_indices() {
        let rest = &line[i..];
        for name in ["Matrix<", "Vector<"] {
            let boundary = line[..i]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric() && c != '_');
            if boundary && rest.starts_with(name) {
                let open = line[..i + name.len() - 1].chars().count();
                if let Some((_, args)) = bracketed(&chars, open, '<', '>')
                    && is_dimension(last_argument(&args))
                {
                    return true;
                }
            }
        }
    }
    chars
        .iter()
        .enumerate()
        .any(|(i, &c)| c == '[' && fixed_array(&chars, i))
}

fn fixed_impl(line: &str) -> bool {
    let t = line.trim_start();
    if !(t.starts_with("impl ") || t.starts_with("impl<")) {
        return false;
    }
    let chars: Vec<char> = t.chars().collect();
    chars.iter().enumerate().any(|(i, &c)| {
        c == '<'
            && i > 0
            && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_')
            && !t[..t.char_indices().nth(i).map_or(0, |(b, _)| b)].ends_with("impl")
            && bracketed(&chars, i, '<', '>')
                .is_some_and(|(_, args)| args.split(',').next().is_some_and(is_dimension))
    })
}

fn family_module(path: &str) -> bool {
    let generic = [
        "analysis/",
        "group/",
        "lattice/",
        "cartesian/",
        "tensor/",
        "op",
    ]
    .iter()
    .any(|p| path.starts_with(p));
    let names = [
        "plane", "frieze", "line", "rod", "layer", "space", "1d", "2d", "3d",
    ];
    generic
        && path.trim_end_matches(".rs").split('/').any(|part| {
            names.contains(&part)
                || part.ends_with("_1d")
                || part.ends_with("_2d")
                || part.ends_with("_3d")
        })
}

fn names_symcrys(line: &str) -> bool {
    let t = line.trim_start();
    if !t.starts_with("//") {
        return false;
    }
    let bytes = t.as_bytes();
    t.match_indices("symcrys").any(|(i, _)| {
        let end = i + "symcrys".len();
        let before = i.checked_sub(1).map(|j| bytes[j]);
        let after = bytes.get(end).copied();
        let word = before.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'_')
            && after.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'_' && b != b'-');
        let crate_name = before == Some(b'`') && after == Some(b'`');
        let path = t[end..].starts_with("::");
        word && !crate_name && !path
    })
}

/// The counts of every check and file, without zeros.
fn counts() -> BTreeMap<(String, String), usize> {
    let mut out = BTreeMap::new();
    for path in library_files() {
        let text =
            std::fs::read_to_string(crate_dir().join("src").join(&path)).expect("a readable file");
        let lines = library_lines(&text);
        let in_math = path.starts_with("math");
        let mut add = |check: &str, n: usize| {
            if n > 0 {
                out.insert((check.to_string(), path.clone()), n);
            }
        };
        if !in_math {
            add("fixed-size", lines.iter().filter(|l| fixed_size(l)).count());
            add("fixed-impl", lines.iter().filter(|l| fixed_impl(l)).count());
        }
        add("family-module", usize::from(family_module(&path)));
        add(
            "point-to-affine",
            lines.iter().filter(|l| l.contains("to_affine")).count(),
        );
        add("symcrys", lines.iter().filter(|l| names_symcrys(l)).count());
    }
    out
}

struct Entry {
    count: usize,
    kind: String,
    reason: String,
}

fn allowlist() -> BTreeMap<(String, String), Entry> {
    let text = std::fs::read_to_string(crate_dir().join("tests/architecture.allowlist"))
        .expect("the allowlist exists");
    let mut out = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(5, char::is_whitespace).map(str::trim);
        let (Some(check), Some(path), Some(count), Some(kind), Some(reason)) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            panic!("allowlist line {}: `check path count kind reason`", n + 1);
        };
        assert!(
            CHECKS.contains(&check),
            "allowlist line {}: unknown check {check}",
            n + 1
        );
        let count = count
            .parse()
            .unwrap_or_else(|_| panic!("allowlist line {}: a count", n + 1));
        let reason = reason.trim().to_string();
        match kind {
            "permanent" => assert!(
                reason.len() > 10,
                "allowlist line {}: a permanent entry states its mathematical reason",
                n + 1
            ),
            "temporary" => assert!(
                reason.split_once('.').is_some_and(|(a, b)| {
                    a.chars().all(|c| c.is_ascii_digit())
                        && b.chars()
                            .take_while(|c| !c.is_whitespace())
                            .all(|c| c.is_ascii_digit())
                }),
                "allowlist line {}: a temporary entry names the item of the plan that removes it",
                n + 1
            ),
            other => panic!("allowlist line {}: kind {other}", n + 1),
        }
        let key = (check.to_string(), path.to_string());
        assert!(
            out.insert(
                key,
                Entry {
                    count,
                    kind: kind.to_string(),
                    reason
                }
            )
            .is_none(),
            "allowlist line {}: a second entry for {check} {path}",
            n + 1
        );
    }
    out
}

#[test]
fn the_library_code_holds_the_architecture_up_to_its_allowlist() {
    let found = counts();
    let allowed = allowlist();
    let mut findings = Vec::new();
    for ((check, path), &n) in &found {
        match allowed.get(&(check.clone(), path.clone())) {
            None => findings.push(format!("{check} {path}: {n} line(s), not in the allowlist")),
            Some(e) if e.count != n => findings.push(format!(
                "{check} {path}: {n} line(s), the allowlist has {} ({} {})",
                e.count, e.kind, e.reason
            )),
            Some(_) => {}
        }
    }
    for ((check, path), e) in &allowed {
        if !found.contains_key(&(check.clone(), path.clone())) {
            findings.push(format!(
                "{check} {path}: no line any more; remove the entry ({} {})",
                e.kind, e.reason
            ));
        }
    }
    if std::env::var_os("ARCHITECTURE_PRINT").is_some() {
        for ((check, path), n) in &found {
            println!("{check} {path} {n}");
        }
    }
    assert!(
        findings.is_empty(),
        "{}\n\n{} finding(s) (GUIDE.md §10, \"Architecture tests\"; CLAUDE.md, \"Staying on the plan\")",
        findings.join("\n"),
        findings.len()
    );
}

#[test]
fn the_patterns_match_what_they_name() {
    assert!(fixed_size("fn f(m: &Matrix<i64, 3>) {"));
    assert!(fixed_size("let v: Vector<Rational, 2> = x;"));
    assert!(fixed_size("const A: [[i64; 3]; 3] = [[1, 0, 0]; 3];"));
    assert!(fixed_size("let mut row = [0; 3];"));
    assert!(fixed_size("let r = [Rational::ZERO; 2];"));
    assert!(!fixed_size("fn f<const N: usize>(m: &Matrix<i64, N>) {"));
    assert!(!fixed_size("const LETTERS: [char; 3] = ['x', 'y', 'z'];"));
    assert!(!fixed_size("let named = [false; 3];"));
    assert!(!fixed_size("let pairs: [usize; 2] = [0, 1];"));
    assert!(fixed_impl("impl AffineGroup<2> {"));
    assert!(fixed_impl("impl<T: TimeReversal> SymOp<3, T> {"));
    assert!(!fixed_impl("impl<const N: usize> AffineGroup<N> {"));
    assert!(!fixed_impl("impl Matrix<f64, N> {"));
    assert!(family_module("analysis/orbits/plane.rs"));
    assert!(family_module("analysis/forms/plane.rs"));
    assert!(!family_module("catalogue/plane.rs"));
    assert!(!family_module("analysis/orbits.rs"));
    assert!(names_symcrys(
        "//! (symcrys `docs/conventions.md`, \"Tensors\")"
    ));
    assert!(names_symcrys("    /// as symcrys does."));
    assert!(!names_symcrys(
        "//! the new implementation of the crate `symcrys`, on one core"
    ));
    assert!(!names_symcrys("/// use symcrys::Rational;"));
    assert!(!names_symcrys("let s = \"symcrys\";"));
}

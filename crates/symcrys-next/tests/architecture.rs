//! The architecture of the crate, as far as the text of its library code shows it (`GUIDE.md` §10,
//! "Architecture tests"). Each check counts the lines of a file of `src/` that it matches; the
//! count of every file must equal the sum of its entries in the allowlist
//! `tests/architecture.allowlist`, so that a new match fails and a removed one asks for its entry
//! to shrink.
//!
//! **Library code** is every file under `src/` except test files (`tests.rs`, a directory
//! `tests/`) and except every item marked `#[cfg(test)]` (the attribute and the item after it: a
//! line ending in `;`, or a block up to its closing brace). The checks of code read the code with
//! its comments and the contents of its string and character literals blanked; the check `symcrys`
//! reads the comments.
//!
//! **The checks:**
//!
//! - `fixed-dimension`: outside `src/math/`, a line with a type or a call of a fixed dimension: a
//!   generic name `Name<…>` or `Name::<…>` whose first or last argument is 1, 2 or 3 (also as
//!   `{ 3 }`, and over several lines); an array `[e; n]` with n from 1 to 4 (4 for the augmented
//!   matrices of three dimensions), whatever its element; or a use of a type alias that stands
//!   for one of these (`type Rows = [[f64; 3]; 3]`).
//! - `family-type`: in a generic layer (`src/analysis/`, `src/group/`, `src/lattice/`,
//!   `src/cartesian/`, `src/tensor/`, `src/math/`, `src/op.rs`), a line that names the key type of
//!   a family (`CrystalClass`, `MagneticPointGroup`, `BlackWhitePointGroup`, `PlanePointGroup`,
//!   `PlaneGroup`, `FriezeGroup`) or dispatches on a family (`Plane`, `Frieze` as a variant).
//! - `family-module`: a file of a generic layer whose path has a part, or a part of a name
//!   separated by `_`, that names a family or a dimension (`plane`, `frieze`, `line`, `rod`,
//!   `layer`, `space`, `1d`, `2d`, `3d`); counted once per file.
//! - `point-to-affine`: a line with `to_affine`, or the signature of a function of an `impl` of
//!   `SymOp` generic over its translation part `W` that returns an `AffineOp`: a point operation
//!   turned into an affine one.
//! - `symcrys`: a comment line that names symcrys (in any case) as a source or a reason; the name
//!   of the crate (``crate `symcrys` ``, `symcrys::`, `symcrys_next`) does not count.
//!
//! **The allowlist** has one entry per line, `check path count kind reason`, fields separated by
//! white space: `kind` is `permanent`, with the mathematical reason, or `temporary`, with the item
//! of the plan that removes it as the first word of the reason (`1.4`), one of [`ITEMS`]. A file
//! may have several entries for one check, one per reason; their counts add up. Set
//! `ARCHITECTURE_PRINT=1` to print every matched line.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const CHECKS: [&str; 5] = [
    "fixed-dimension",
    "family-type",
    "family-module",
    "point-to-affine",
    "symcrys",
];

/// The items of the plan (#100) that a temporary entry may name; `2.7` and `2.8` are proposed.
const ITEMS: [&str; 24] = [
    "0.2", "0.3", "1.1", "1.2", "1.3", "1.4", "1.5", "2.1", "2.2", "2.3", "2.4", "2.5", "2.6",
    "2.7", "2.8", "3.1", "4.1", "4.2", "4.3", "4.4", "5.1", "6.1", "0.1", "5.0",
];

const GENERIC_LAYERS: [&str; 7] = [
    "analysis/",
    "group/",
    "lattice/",
    "cartesian/",
    "tensor/",
    "math/",
    "op.rs",
];

const FAMILY_TYPES: [&str; 6] = [
    "CrystalClass",
    "MagneticPointGroup",
    "BlackWhitePointGroup",
    "PlanePointGroup",
    "PlaneGroup",
    "FriezeGroup",
];

const FAMILY_WORDS: [&str; 9] = [
    "plane", "frieze", "line", "rod", "layer", "space", "1d", "2d", "3d",
];

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The library files under `src/`, relative to it, with `/` as separator, sorted.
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

/// A file of library code: its raw lines (for messages), and per line its code (comments and the
/// contents of literals blanked) and its comments. Lines of items marked `#[cfg(test)]` are empty.
struct Source {
    path: String,
    raw: Vec<String>,
    code: Vec<String>,
    comments: Vec<String>,
}

/// The raw lines with every item marked `#[cfg(test)]` blanked.
fn without_test_items(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if let Some(rest) = t.strip_prefix("#[cfg(test)]") {
            out[i].clear();
            // The item: on the same line, or on the next lines that are not empty.
            let mut j = if rest.trim().is_empty() { i + 1 } else { i };
            let mut depth = 0_i32;
            let mut opened = false;
            while j < lines.len() {
                let line = if j == i { rest } else { lines[j] };
                for c in line.chars() {
                    if c == '{' {
                        depth += 1;
                        opened = true;
                    } else if c == '}' {
                        depth -= 1;
                    }
                }
                out[j].clear();
                if (opened && depth <= 0) || (!opened && line.trim_end().ends_with(';')) {
                    break;
                }
                j += 1;
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

/// Code and comments of each line: comments (`//`, `/* */`, nested) go to the comments, the
/// contents of string, raw string and character literals are blanked; lifetimes stay.
#[allow(clippy::too_many_lines)] // one lexer, its states in one place
fn split(lines: &[String]) -> (Vec<String>, Vec<String>) {
    #[derive(PartialEq)]
    enum State {
        Code,
        Block(u32),
        Str,
        Raw(usize),
    }
    let mut state = State::Code;
    let mut code = Vec::new();
    let mut comments = Vec::new();
    for line in lines {
        let chars: Vec<char> = line.chars().collect();
        let mut c_out = String::new();
        let mut m_out = String::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            match state {
                State::Code => {
                    if c == '/' && next == Some('/') {
                        m_out.extend(&chars[i..]);
                        break;
                    } else if c == '/' && next == Some('*') {
                        state = State::Block(1);
                        i += 2;
                        continue;
                    } else if c == '"' {
                        state = State::Str;
                        c_out.push('"');
                    } else if c == 'r'
                        && (next == Some('"') || next == Some('#'))
                        && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'))
                    {
                        let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
                        if chars.get(i + 1 + hashes) == Some(&'"') {
                            state = State::Raw(hashes);
                            c_out.push('"');
                            i += 2 + hashes;
                            continue;
                        }
                        c_out.push(c);
                    } else if c == '\'' {
                        // A character literal: 'x' or an escape; otherwise a lifetime.
                        let close = if next == Some('\\') {
                            chars[i + 2..]
                                .iter()
                                .position(|&x| x == '\'')
                                .map(|p| i + 2 + p)
                        } else if chars.get(i + 2) == Some(&'\'') {
                            Some(i + 2)
                        } else {
                            None
                        };
                        if let Some(end) = close {
                            c_out.push_str("' '");
                            i = end + 1;
                            continue;
                        }
                        c_out.push(c);
                    } else {
                        c_out.push(c);
                    }
                }
                State::Block(depth) => {
                    if c == '*' && next == Some('/') {
                        state = if depth == 1 {
                            State::Code
                        } else {
                            State::Block(depth - 1)
                        };
                        i += 2;
                        continue;
                    } else if c == '/' && next == Some('*') {
                        state = State::Block(depth + 1);
                        i += 2;
                        continue;
                    }
                    m_out.push(c);
                }
                State::Str => {
                    if c == '\\' {
                        i += 2;
                        continue;
                    } else if c == '"' {
                        state = State::Code;
                        c_out.push('"');
                    }
                }
                State::Raw(hashes) => {
                    if c == '"' && chars[i + 1..].iter().take(hashes).all(|&h| h == '#') {
                        state = State::Code;
                        c_out.push('"');
                        i += 1 + hashes;
                        continue;
                    }
                }
            }
            i += 1;
        }
        code.push(c_out);
        comments.push(m_out);
    }
    (code, comments)
}

fn sources() -> Vec<Source> {
    library_files()
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(crate_dir().join("src").join(&path))
                .expect("a readable file");
            let raw = without_test_items(&text);
            let (code, comments) = split(&raw);
            Source {
                path,
                raw: text.lines().map(str::to_string).collect(),
                code,
                comments,
            }
        })
        .collect()
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The code of a file as one text, and the line of each of its characters.
fn joined(code: &[String]) -> (Vec<char>, Vec<usize>) {
    let mut chars = Vec::new();
    let mut line_of = Vec::new();
    for (n, line) in code.iter().enumerate() {
        for c in line.chars().chain(std::iter::once('\n')) {
            chars.push(c);
            line_of.push(n);
        }
    }
    (chars, line_of)
}

/// The index of the bracket that closes the one opening at `open`.
fn closing(chars: &[char], open: usize, left: char, right: char) -> Option<usize> {
    let mut depth = 0;
    for (i, &c) in chars.iter().enumerate().skip(open) {
        if c == left {
            depth += 1;
        } else if c == right {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        } else if left == '<' && (c == ';' || c == '{' || c == '}') {
            // A const argument `{ 3 }` follows `<` or `,`; any other brace ends the search.
            let previous = chars[..i].iter().rev().find(|c| !c.is_whitespace());
            let argument = c == '{' && matches!(previous, Some('<' | ','));
            let argument_end = c == '}'
                && chars[..i].iter().rposition(|&x| x == '{').is_some_and(|j| {
                    chars[..j]
                        .iter()
                        .rev()
                        .find(|c| !c.is_whitespace())
                        .is_some_and(|&p| p == '<' || p == ',')
                });
            if !(argument || argument_end) {
                return None;
            }
        }
    }
    None
}

/// The top-level arguments of a generic list or the parts of an array type.
fn top_level(text: &str, separator: char) -> Vec<String> {
    let mut depth = 0;
    let mut out = vec![String::new()];
    for c in text.chars() {
        match c {
            '<' | '[' | '(' | '{' => depth += 1,
            '>' | ']' | ')' | '}' => depth -= 1,
            _ => {}
        }
        if c == separator && depth == 0 {
            out.push(String::new());
        } else {
            out.last_mut().expect("a part").push(c);
        }
    }
    out
}

fn size(s: &str, largest: u32) -> bool {
    let t = s
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .trim();
    t.parse::<u32>().is_ok_and(|n| (1..=largest).contains(&n))
}

/// Whether `[element; length]` has a dimension: a length 1 to 3, or 4 for a square augmented
/// matrix `[[e; 4]; 4]`; not a list of the values of a type (`[Self; 3]`) or of references.
fn array_of_dimension(element: &str, length: &str) -> bool {
    if element.is_empty() || element == "Self" || element.starts_with('&') {
        return false;
    }
    let square_of_four = element.starts_with('[')
        && size(length, 4)
        && top_level(element.trim_start_matches('[').trim_end_matches(']'), ';')
            .get(1)
            .is_some_and(|n| n.trim() == length.trim());
    size(length, 3) || square_of_four
}

/// The lines of the matches of fixed dimensions in a code text: generic arguments and arrays.
fn fixed_dimension_lines(chars: &[char], line_of: &[usize]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for i in 0..chars.len() {
        if chars[i] == '<' && i > 0 {
            // `Name<` or `Name::<`, with no space before.
            let before = if i >= 3 && chars[i - 1] == ':' && chars[i - 2] == ':' {
                i - 3
            } else {
                i - 1
            };
            if !is_ident(chars[before]) {
                continue;
            }
            if let Some(end) = closing(chars, i, '<', '>') {
                let args: String = chars[i + 1..end].iter().collect();
                let parts = top_level(&args, ',');
                let parts: Vec<&String> = parts.iter().filter(|p| !p.trim().is_empty()).collect();
                if parts.first().is_some_and(|p| size(p, 3))
                    || parts.last().is_some_and(|p| size(p, 3))
                {
                    out.insert(line_of[before]);
                }
            }
        } else if chars[i] == '['
            && let Some(end) = closing(chars, i, '[', ']')
        {
            let inner: String = chars[i + 1..end].iter().collect();
            let parts = top_level(&inner, ';');
            if parts.len() == 2 && array_of_dimension(parts[0].trim(), &parts[1]) {
                out.insert(line_of[i]);
            }
        }
    }
    out
}

/// The type aliases that stand for a fixed dimension: per file those it defines, and over all
/// files those defined `pub` or `pub(crate)`, which other files use.
fn fixed_aliases(sources: &[Source]) -> (BTreeMap<String, BTreeSet<String>>, BTreeSet<String>) {
    let mut local: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut shared = BTreeSet::new();
    loop {
        let before = shared.len() + local.values().map(BTreeSet::len).sum::<usize>();
        for s in sources {
            let mut known: BTreeSet<String> = shared.clone();
            known.extend(local.get(&s.path).into_iter().flatten().cloned());
            for line in &s.code {
                let t = line.trim_start();
                let public = t.starts_with("pub ") || t.starts_with("pub(crate) ");
                let t = t
                    .strip_prefix("pub(crate) ")
                    .or_else(|| t.strip_prefix("pub(super) "))
                    .or_else(|| t.strip_prefix("pub "))
                    .unwrap_or(t);
                let Some(rest) = t.strip_prefix("type ") else {
                    continue;
                };
                let Some((name, rhs)) = rest.split_once('=') else {
                    continue;
                };
                let name: String = name.trim().chars().take_while(|&c| is_ident(c)).collect();
                let (chars, line_of) = joined(&[rhs.to_string()]);
                if !fixed_dimension_lines(&chars, &line_of).is_empty()
                    || words(rhs).any(|w| known.contains(w))
                {
                    if public {
                        shared.insert(name);
                    } else {
                        local.entry(s.path.clone()).or_default().insert(name);
                    }
                }
            }
        }
        if shared.len() + local.values().map(BTreeSet::len).sum::<usize>() == before {
            return (local, shared);
        }
    }
}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !is_ident(c)).filter(|w| !w.is_empty())
}

fn in_generic_layer(path: &str) -> bool {
    GENERIC_LAYERS.iter().any(|p| path.starts_with(p))
}

fn family_module(path: &str) -> bool {
    in_generic_layer(path)
        && path
            .trim_end_matches(".rs")
            .split(['/', '_'])
            .any(|part| FAMILY_WORDS.contains(&part))
}

fn family_type(code: &str) -> bool {
    let tokens: Vec<&str> = words(code).collect();
    tokens.iter().any(|w| FAMILY_TYPES.contains(w))
        || code.contains("::Plane")
        || code.contains("::Frieze")
        || tokens.windows(1).any(|w| {
            (w[0] == "Plane" || w[0] == "Frieze")
                && (code.contains(&format!("{}(", w[0]))
                    || code.contains(&format!("{} =>", w[0]))
                    || code.contains(&format!("{},", w[0])))
        })
}

/// The lines of signatures that return an `AffineOp` in an `impl` of `SymOp` generic over `W`.
fn affine_from_generic(code: &[String]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    let mut depth = 0_i32;
    let mut generic_impl_depth: Option<i32> = None;
    let mut header = String::new();
    let mut in_header = false;
    for (n, line) in code.iter().enumerate() {
        let t = line.trim_start();
        if !in_header && (t.starts_with("impl<") || t.starts_with("impl ")) {
            in_header = true;
            header.clear();
        }
        if in_header {
            header.push_str(line);
            if line.contains('{') {
                in_header = false;
                let generic_w = header.contains("SymOp<") && words(&header).any(|w| w == "W");
                if generic_w {
                    generic_impl_depth = Some(depth);
                }
            }
        }
        if generic_impl_depth.is_some() && t.contains("fn ") && t.contains("AffineOp<") {
            out.insert(n);
        }
        for c in line.chars() {
            if c == '{' {
                depth += 1;
            } else if c == '}' {
                depth -= 1;
                if generic_impl_depth == Some(depth) {
                    generic_impl_depth = None;
                }
            }
        }
    }
    out
}

fn names_symcrys(comment: &str) -> bool {
    let lower = comment.to_lowercase();
    lower.match_indices("symcrys").any(|(i, _)| {
        let end = i + "symcrys".len();
        let bytes = lower.as_bytes();
        let before = i.checked_sub(1).map(|j| bytes[j]);
        let after = bytes.get(end).copied();
        let word = before.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'_')
            && after.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'_' && b != b'-');
        let crate_name =
            before == Some(b'`') && after == Some(b'`') && lower[..i].ends_with("crate `");
        let path = lower[end..].starts_with("::");
        word && !crate_name && !path
    })
}

/// The matched lines (0-based) of every check and file, without empty sets.
fn matches() -> BTreeMap<(String, String), (BTreeSet<usize>, Vec<String>)> {
    let sources = sources();
    let (local_aliases, shared_aliases) = fixed_aliases(&sources);
    let mut out = BTreeMap::new();
    for s in &sources {
        let mut add = |check: &str, lines: BTreeSet<usize>| {
            if !lines.is_empty() {
                out.insert((check.to_string(), s.path.clone()), (lines, s.raw.clone()));
            }
        };
        if !s.path.starts_with("math/") {
            let (chars, line_of) = joined(&s.code);
            let mut lines = fixed_dimension_lines(&chars, &line_of);
            // A shared alias counts where the file brings it in (`use`) or names it by a path.
            let imported: BTreeSet<&str> = s
                .code
                .iter()
                .filter(|l| l.trim_start().starts_with("use ") || l.contains(" use "))
                .flat_map(|l| words(l))
                .filter(|w| shared_aliases.contains(*w))
                .collect();
            let local = local_aliases.get(&s.path);
            for (n, line) in s.code.iter().enumerate() {
                let hit = words(line).any(|w| {
                    local.is_some_and(|l| l.contains(w))
                        || imported.contains(w)
                        || (shared_aliases.contains(w) && line.contains(&format!("::{w}")))
                });
                if hit {
                    lines.insert(n);
                }
            }
            add("fixed-dimension", lines);
        }
        if in_generic_layer(&s.path) {
            add(
                "family-type",
                (0..s.code.len())
                    .filter(|&n| family_type(&s.code[n]))
                    .collect(),
            );
        }
        if family_module(&s.path) {
            add("family-module", BTreeSet::from([0]));
        }
        let mut affine: BTreeSet<usize> = (0..s.code.len())
            .filter(|&n| words(&s.code[n]).any(|w| w == "to_affine"))
            .collect();
        affine.extend(affine_from_generic(&s.code));
        add("point-to-affine", affine);
        add(
            "symcrys",
            (0..s.comments.len())
                .filter(|&n| names_symcrys(&s.comments[n]))
                .collect(),
        );
    }
    out
}

struct Entry {
    count: usize,
    kind: String,
    reason: String,
}

fn allowlist() -> BTreeMap<(String, String), Vec<Entry>> {
    let text = std::fs::read_to_string(crate_dir().join("tests/architecture.allowlist"))
        .expect("the allowlist exists");
    let mut out: BTreeMap<(String, String), Vec<Entry>> = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = |what: &str| format!("allowlist line {}: {what}", n + 1);
        let mut rest = line;
        let mut field = || {
            let t = rest.trim_start();
            let end = t.find(char::is_whitespace).unwrap_or(t.len());
            let (f, r) = t.split_at(end);
            rest = r;
            f
        };
        let (check, path, count, kind) = (field(), field(), field(), field());
        let reason = rest.trim().to_string();
        assert!(
            CHECKS.contains(&check),
            "{}",
            at(&format!("the check {check:?} is none of {CHECKS:?}"))
        );
        let count: usize = count
            .parse()
            .unwrap_or_else(|_| panic!("{}", at(&format!("the count {count:?} is no number"))));
        match kind {
            "permanent" => assert!(
                reason.split_whitespace().count() >= 4,
                "{}",
                at("a permanent entry states its mathematical reason")
            ),
            "temporary" => {
                let item = reason.split_whitespace().next().unwrap_or_default();
                assert!(
                    ITEMS.contains(&item),
                    "{}",
                    at(&format!(
                        "a temporary entry begins its reason with the item of the plan that removes it, one of {ITEMS:?}, not {item:?}"
                    ))
                );
            }
            other => panic!(
                "{}",
                at(&format!(
                    "the kind {other:?} is neither permanent nor temporary"
                ))
            ),
        }
        let entries = out
            .entry((check.to_string(), path.to_string()))
            .or_default();
        assert!(
            !entries.iter().any(|e| e.kind == kind && e.reason == reason),
            "{}",
            at(&format!(
                "a second entry for {check} {path} with the same reason"
            ))
        );
        entries.push(Entry {
            count,
            kind: kind.to_string(),
            reason,
        });
    }
    out
}

#[test]
fn the_library_code_holds_the_architecture_up_to_its_allowlist() {
    let found = matches();
    let allowed = allowlist();
    let print = std::env::var_os("ARCHITECTURE_PRINT").is_some();
    let mut findings = Vec::new();
    let listing = |path: &str, lines: &BTreeSet<usize>, raw: &[String]| {
        lines
            .iter()
            .map(|&n| {
                format!(
                    "    {path}:{}: {}",
                    n + 1,
                    raw.get(n).map_or("", |l| l.trim())
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    for ((check, path), (lines, raw)) in &found {
        if print {
            println!(
                "{check} {path} {}\n{}",
                lines.len(),
                listing(path, lines, raw)
            );
        }
        let allowed_count: usize = allowed
            .get(&(check.clone(), path.clone()))
            .map_or(0, |es| es.iter().map(|e| e.count).sum());
        let n = lines.len();
        if n > allowed_count {
            findings.push(format!(
                "{check} {path}: {n} line(s), the allowlist allows {allowed_count}. Make the new code generic (GUIDE.md §10); a permanent entry needs its mathematical reason and consent (CLAUDE.md, \"Staying on the plan\"):\n{}",
                listing(path, lines, raw)
            ));
        } else if n < allowed_count {
            findings.push(format!(
                "{check} {path}: {n} line(s), the allowlist allows {allowed_count}. Lower the entry of the item that removed the lines, or remove it:\n{}",
                listing(path, lines, raw)
            ));
        }
    }
    for ((check, path), entries) in &allowed {
        if !found.contains_key(&(check.clone(), path.clone())) {
            let reasons: Vec<String> = entries
                .iter()
                .map(|e| format!("{} {}", e.kind, e.reason))
                .collect();
            findings.push(format!(
                "{check} {path}: no line any more; remove its entries ({})",
                reasons.join("; ")
            ));
        }
    }
    assert!(
        findings.is_empty(),
        "{}\n\n{} finding(s) (GUIDE.md §10, \"Architecture tests\")",
        findings.join("\n\n"),
        findings.len()
    );
}

fn fixed(code: &str) -> bool {
    let (chars, line_of) = joined(&[code.to_string()]);
    !fixed_dimension_lines(&chars, &line_of).is_empty()
}

#[test]
fn the_patterns_match_what_they_name() {
    for yes in [
        "fn f(m: &Matrix<i64, 3>) {",
        "let v = Vector::<Rational, 2>::zero();",
        "fn g(group: &AffineGroup<2>) {",
        "impl<T: TimeReversal> SymOp<3, T> {",
        "let ops: Vec<PointOp<3, Magnetic>> = x;",
        "const A: [[i64; 3]; 3] = x;",
        "let r = [Rational::ZERO; 2];",
        "let names = [false; 3];",
        "let t = [[t; 3]; 3];",
        "let a: [[i64; 4]; 4] = x;",
        "fn h(x: Thing<{ 3 }>) {",
    ] {
        assert!(fixed(yes), "{yes}");
    }
    for no in [
        "fn f<const N: usize>(m: &Matrix<i64, N>) {",
        "if a < 3 && b > 2 {",
        "let x = v[3];",
        "let v = vec![0; n];",
        "let s: [u8; 32] = x;",
        "pub const ALL: [Self; 3] = [A, B, C];",
        "let d: [usize; 4] = x;",
    ] {
        assert!(!fixed(no), "{no}");
    }
    let (chars, line_of) = joined(&[
        "let m: Matrix<".into(),
        "    i64,".into(),
        "    3,".into(),
        ">;".into(),
    ]);
    assert_eq!(fixed_dimension_lines(&chars, &line_of), BTreeSet::from([0]));
    let lines: Vec<String> = [
        "fn a() {}",
        "#[cfg(test)]",
        "mod tests {",
        "    fn b(m: Matrix<i64, 3>) {}",
        "}",
        "fn c(m: Matrix<i64, 2>) {}",
    ]
    .map(str::to_string)
    .to_vec();
    let kept = without_test_items(&lines.join("\n"));
    assert!(kept[3].is_empty() && kept[5] == lines[5]);
    let (code, comments) = split(&[
        "let s = \"[0; 3]\"; // [0; 3] as symcrys does".to_string(),
        "/* symcrys */ let c = ']';".to_string(),
    ]);
    assert!(!fixed(&code[0]) && names_symcrys(&comments[0]) && names_symcrys(&comments[1]));
    assert!(!names_symcrys(
        "//! the new implementation of the crate `symcrys`, on one core"
    ));
    assert!(names_symcrys("/// as `symcrys` does"));
    assert!(names_symcrys("// Symcrys reads it so"));
    assert!(!names_symcrys("/// use symcrys::Rational;"));
    assert!(family_module("analysis/orbits/plane.rs"));
    assert!(family_module("analysis/wyckoff/frieze_points.rs"));
    assert!(family_module("analysis/plane_groups.rs"));
    assert!(!family_module("catalogue/plane.rs"));
    assert!(!family_module("analysis/orbits.rs"));
    assert!(family_type("fn f(s: Setting<PlaneGroup>) {"));
    assert!(family_type("Of::Frieze(s) => x,"));
    assert!(!family_type("fn f(s: Setting<K>) {"));
    let generic = [
        "impl<const N: usize, T: TimeReversal, W: TranslationPart<N>> SymOp<N, T, W> {",
        "    pub fn transformed(&self, c: &CoordinateChange<N>) -> Result<AffineOp<N, T>> { x }",
        "}",
        "impl<const N: usize, T: TimeReversal> SymOp<N, T, Vector<Rational, N>> {",
        "    pub fn compose(&self) -> AffineOp<N, T> { x }",
        "}",
    ]
    .map(str::to_string);
    assert_eq!(affine_from_generic(&generic), BTreeSet::from([1]));
}

//! The architecture of the crate, as far as the text of its library code shows it (`GUIDE.md` §10,
//! "Architecture tests"): a tripwire. Each check finds lines of the files of `src/`; every line it
//! finds must be listed, with its text, under an entry of the allowlist
//! `tests/architecture.allowlist`, and every listed line must still be found, so that a new line
//! fails and a removed one asks for its entry to shrink.
//!
//! **Library code** is every file under `src/` except test files (`tests.rs`, a directory
//! `tests/`) and except every item marked `#[cfg(test)]` or `#[cfg(all(test, …))]`: the attribute
//! and the item after it, up to the `;` or `,` outside brackets that ends it or to the closing
//! brace of its block. The checks of code read the code with its comments and the contents of its
//! string and character literals blanked; the check `symcrys` reads the comments.
//!
//! **The checks:**
//!
//! - `fixed-dimension`, in every file:
//!   - a generic name `Name<…>` or `Name::<…>` whose first or last argument is 1, 2 or 3 (also as
//!     `{ 3 }`, and over several lines);
//!   - an array `[e; n]` with n from 1 to 3, a square `[[e; 4]; 4]` (an augmented matrix of
//!     three dimensions), or a length only three dimensions give (6, the pairs of Voigt's
//!     notation; 9, 27 and 81, the components of a tensor of rank 2 to 4), unless its element is
//!     `Self` or a reference other than a slice (`[&str; 3]`, but `[&[&[i64]]; 3]` or
//!     `[&'a mut [f64]; 3]`);
//!   - a type alias at the top level of a file that stands for one of these, and its uses (in its
//!     own file, or where it is imported or named by a path);
//!   - a type declared with a default dimension (`struct Uvw<const N: usize = 3>`), its
//!     declaration, and its uses without arguments in the position of a type (after `:`, `->`,
//!     `for`, `impl`, in a list of types), where the default applies; not in an expression
//!     (`Uvw(…)`, `Uvw { … }`, `Uvw::new`) or a macro call, where `N` is inferred;
//!   - a comparison of `N` with 1, 2 or 3, `match N` or `matches!(N, …)`;
//!   - a `match` on a value named `trace` (also over several lines), and every line of its block
//!     with `=>`, its arms: a table of the orders of operations by their trace.
//! - `family-type`: in a generic layer (`analysis`, `group`, `lattice`, `cartesian`, `tensor`,
//!   `math`, `notation`, `op`, each with its module file), a line that names the key or
//!   vocabulary type of a family (see [`FAMILY_TYPES`], and every type that implements
//!   `CatalogueKey`) or dispatches on a family (a family as a variant, see [`FAMILY_VARIANTS`]:
//!   `X::Plane` with `X` other than `Set`, `Plane(…)` or `Plane { … }`).
//! - `family-module`: a file of a generic layer whose path has a part, or a part of a name
//!   separated by `_`, that names a family or a dimension ([`FAMILY_WORDS`], also in the plural or
//!   followed by `group`, and `dimensional`); once per file, listed as the line `(the file)`.
//! - `point-to-affine`: a line with `to_affine`, a conversion `From<PointOp…>` into an affine
//!   operation, or the signature (also over several lines) of a function that returns an
//!   `AffineOp` from a point operation: in an `impl` of `PointOp` or of `SymOp` generic over its
//!   translation part `W`, or with a parameter that names `PointOp`; and a method call
//!   `.transformed(` after which the innermost block around it takes a `linear_part` (the whole
//!   word), a point operation turned into an affine one and back.
//! - `symcrys`: a comment line that names symcrys (in any case), as a source, a reason or
//!   otherwise; the name of the crate (``crate `symcrys` ``, `symcrys::`, `symcrys-next`,
//!   `symcrys_next`) does not count.
//!
//! **Limits.** The checks see what the text of a line shows. Not found are: code of a fixed
//! dimension in the bodies of functions (loops over `0..3`, written-out products of 3 × 3 matrices,
//! destructuring `let [x, y, z]`); a dimension given by a named constant (`Matrix<i64, D>`) or as a
//! middle argument (`Foo<T, 3, U>`); arrays of references other than slices (`[&str; 3]`); arrays
//! whose length a dimension gives but also a rank or a count (4, 8, 16: `[usize; 4]` is also the
//! indices of a tensor of rank 4); the lengths of three dimensions (6, 9, 27, 81) as generic
//! arguments (`Matrix<f64, 6>`); a table of orders by the trace written as `if` (`if trace == -1`);
//! the second line of an arm whose pattern spans two lines; a point operation turned into an affine
//! one whose linear part is taken outside the block of the call, or by a call through a path
//! (`SymOp::transformed(op, &c)`, `.map(PointOp::transformed)`); a key of a family that neither
//! implements `CatalogueKey` nor is in [`FAMILY_TYPES`], and a vocabulary type of a family that is
//! not in [`FAMILY_TYPES`]; words in string literals or `#[doc = "…"]`. Found beyond what they name
//! are: the arms of a `match` on another value nested in an arm of a trace table; and a
//! `.transformed(` whose receiver is an operation of a group with translations, whose linear parts
//! are its point group (GUIDE.md §10), not a point operation made affine: the text does not show
//! the type of the receiver, so such a line is an entry of the allowlist with its reason. The
//! comparison with the allowlist is by check and file, not by entry: a line moved from one entry of
//! a file to another, or an entry that grows while another shrinks, passes. The audits of the
//! checkpoints of the plan and the independent review find these (`CLAUDE.md`, "Staying on the
//! plan").
//!
//! **The allowlist** is a sequence of entries. An entry is a line `check path kind reason`,
//! followed by the lines it allows, indented, each with its text as it stands in the file
//! (compared without the white space at both ends). `kind` is `permanent`, with the mathematical
//! reason, or `temporary`, with the item of the plan that removes it as the first word of the
//! reason, one of [`ITEMS`]. A file may have several entries for one check; every entry lists at
//! least one line. Run the test with `ARCHITECTURE_PRINT=1` and `-- --nocapture` to print every
//! found line in the form of the allowlist.
//!
//! **The figures of a checkpoint** are printed by the ignored test `the_figures_of_a_checkpoint`
//! (`-- --ignored --nocapture`): the allowlist by kind and by item, the lines of library code, and
//! the lines of library code not listed under `fixed-dimension` with a pattern of code of a fixed
//! dimension (a range with the bound of two or three, an index 1 or 2, an array of two or three
//! names taken apart or put together). These are candidates, not findings: the audits read them.
//! The patterns do not see a tuple of three (`let (a, b, c) = …`), products written out, or an
//! index other than a literal.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const CHECKS: [&str; 5] = [
    "fixed-dimension",
    "family-type",
    "family-module",
    "point-to-affine",
    "symcrys",
];

/// The items of the plan (#100) that a temporary entry may name.
const ITEMS: [&str; 26] = [
    "0.2", "0.3", "1.1", "1.2", "1.3", "1.4", "1.5", "2.1", "2.2", "2.3", "2.4", "2.5", "2.6",
    "2.7", "2.8", "3.1", "4.1", "4.2", "4.3", "4.4", "4.5", "4.6", "4.7", "4.8", "5.1", "6.1",
];

const GENERIC_LAYERS: [&str; 8] = [
    "analysis",
    "group",
    "lattice",
    "cartesian",
    "tensor",
    "math",
    "notation",
    "op",
];

/// The key and vocabulary types of the families.
const FAMILY_TYPES: [&str; 37] = [
    "CrystalClass",
    "MagneticPointGroup",
    "BlackWhitePointGroup",
    "PlanePointGroup",
    "PlaneGroup",
    "FriezeGroup",
    "LinePointGroup",
    "LineGroup",
    "CrystalSystem",
    "PlaneCrystalSystem",
    "CrystalFormType",
    "BravaisLattice",
    "PlaneBravaisLattice",
    "LatticeSystem",
    "PlaneCellParameters",
    "PlaneCrystalFormType",
    "LineCrystalFormType",
    "LatticeAxes",
    "AxesChoice",
    "CrystalFamily",
    "Eigensymmetry",
    "HhlCondition",
    "CellParameters",
    "CellAngles",
    "UniqueAxis",
    "CellChoice",
    "MonoclinicCell",
    "OrthorhombicSetting",
    "CentredOrthorhombicCell",
    "PrimitiveTetragonalCell",
    "BodyCentredTetragonalCell",
    "HexagonalCell",
    "RhombohedralSetting",
    "TripleHexagonalCell",
    "RhombohedralCell",
    "CentredCubicCell",
    "LatticeCell",
];

const FAMILY_WORDS: [&str; 9] = [
    "plane", "frieze", "line", "rod", "layer", "space", "1d", "2d", "3d",
];

/// The families as variants of a type that dispatches on them. A variant that names a geometric
/// object of the same name (a line, a plane, the space) is found as well, except as `Set::…`.
const FAMILY_VARIANTS: [&str; 6] = ["Line", "Plane", "Frieze", "Rod", "Layer", "Space"];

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

/// A file of library code: its raw lines, and per line its code (comments and the contents of
/// literals blanked) and its comments; the lines of test items are empty in both.
struct Source {
    path: String,
    raw: Vec<String>,
    code: Vec<String>,
    comments: Vec<String>,
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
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
            let previous = i.checked_sub(1).map(|j| chars[j]);
            match state {
                State::Code => {
                    // A raw string may carry the prefix `b` or `c`: `br"…"`, `cr#"…"#`.
                    let raw_start = c == 'r'
                        && (next == Some('"') || next == Some('#'))
                        && match previous {
                            None => true,
                            Some('b' | 'c') => i < 2 || !is_ident(chars[i - 2]),
                            Some(p) => !is_ident(p),
                        };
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
                    } else if raw_start {
                        let hashes = chars[i + 1..].iter().take_while(|&&h| h == '#').count();
                        if chars.get(i + 1 + hashes) == Some(&'"') {
                            state = State::Raw(hashes);
                            c_out.push('"');
                            i += 2 + hashes;
                            continue;
                        }
                        c_out.push(c);
                    } else if c == '\'' {
                        // A character literal: 'x' or an escape ('\'', '\n', '\u{…}'); otherwise
                        // a lifetime.
                        let close = if next == Some('\\') {
                            chars
                                .get(i + 3..)
                                .and_then(|rest| rest.iter().position(|&x| x == '\''))
                                .map(|p| i + 3 + p)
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
                    if c == '"'
                        && chars.len() > i + hashes
                        && chars[i + 1..=i + hashes].iter().all(|&h| h == '#')
                    {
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

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !is_ident(c)).filter(|w| !w.is_empty())
}

/// For an attribute `#[cfg(…)]` that holds only for tests (it names `test`, not under `not`), the
/// byte offset in the line after it.
fn test_attribute(code: &str) -> Option<usize> {
    let t = code.trim_start();
    let inner = t.strip_prefix("#[cfg(")?;
    let end = t.find(']')?;
    let condition = &inner[..end.saturating_sub("#[cfg(".len())];
    let condition = condition.trim().strip_suffix(')')?.trim();
    let only_tests = condition == "test"
        || (condition.starts_with("all(") && words(condition).any(|w| w == "test"));
    (only_tests && !condition.contains("not(")).then_some(code.len() - t.len() + end + 1)
}

/// The lines of the items marked for tests: the attribute and the item after it, up to the `;` or
/// `,` outside brackets that ends it or to the closing brace of its block, read on the code
/// (literals and comments blanked).
fn test_item_lines(code: &[String]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < code.len() {
        let Some(after) = test_attribute(&code[i]) else {
            i += 1;
            continue;
        };
        let mut depth = 0_i32;
        let mut nesting = 0_i32;
        let mut opened = false;
        let mut j = i;
        loop {
            out.insert(j);
            let text = if j == i {
                &code[i][after..]
            } else {
                &code[j][..]
            };
            for c in text.chars() {
                if c == '{' {
                    depth += 1;
                    opened = true;
                } else if c == '}' {
                    depth -= 1;
                } else if c == '(' || c == '[' {
                    nesting += 1;
                } else if c == ')' || c == ']' {
                    nesting -= 1;
                }
            }
            let ended = if opened {
                depth <= 0
            } else {
                let t = text.trim_end();
                nesting <= 0 && (t.ends_with(';') || t.ends_with(','))
            };
            if ended || j + 1 >= code.len() {
                break;
            }
            j += 1;
        }
        i = j + 1;
    }
    out
}

fn sources() -> Vec<Source> {
    library_files()
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(crate_dir().join("src").join(&path))
                .expect("a readable file");
            let raw: Vec<String> = text.lines().map(str::to_string).collect();
            let (mut code, mut comments) = split(&raw);
            for n in test_item_lines(&code) {
                code[n].clear();
                comments[n].clear();
            }
            Source {
                path,
                raw,
                code,
                comments,
            }
        })
        .collect()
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

/// The index of the bracket that closes the one opening at `open`; for `<`, none where a `;` or a
/// brace other than that of a const argument `{ 3 }` comes first.
fn closing(chars: &[char], open: usize, left: char, right: char) -> Option<usize> {
    let mut depth = 0;
    let mut in_const_argument = false;
    for (i, &c) in chars.iter().enumerate().skip(open) {
        if c == left {
            depth += 1;
        } else if c == right {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        } else if left == '<' {
            let previous = chars[..i].iter().rev().find(|c| !c.is_whitespace());
            match c {
                '{' if matches!(previous, Some('<' | ',')) => in_const_argument = true,
                '}' if in_const_argument => in_const_argument = false,
                ';' | '{' | '}' => return None,
                _ => {}
            }
        }
    }
    None
}

/// The top-level parts of a generic list (`,`) or of an array type (`;`).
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

/// Whether `[element; length]` has a dimension: a length 1 to 3, 4 for a square augmented
/// matrix `[[e; 4]; 4]`, or a length that only three dimensions give (6, the pairs of Voigt's
/// notation; 9, 27 and 81, the components of a tensor of rank 2 to 4); not a list of the values of
/// a type (`[Self; 3]`) or of references other than slices (`[&str; 3]`, but `[&[i64]; 3]`,
/// `[&'a [i64]; 3]`, `[&mut [f64]; 3]`).
fn array_of_dimension(element: &str, length: &str) -> bool {
    let slice = element.strip_prefix('&').is_some_and(|e| {
        let e = match e.strip_prefix('\'') {
            Some(lifetime) => {
                lifetime.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_')
            }
            None => e,
        }
        .trim_start();
        let e = e.strip_prefix("mut").map_or(e, str::trim_start);
        e.starts_with('[')
    });
    if element.is_empty() || element == "Self" || (element.starts_with('&') && !slice) {
        return false;
    }
    let three_dimensional = length
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .trim()
        .parse::<u32>()
        .is_ok_and(|n| matches!(n, 6 | 9 | 27 | 81));
    let square_of_four = element.starts_with('[')
        && size(length, 4)
        && top_level(element.trim_start_matches('[').trim_end_matches(']'), ';')
            .get(1)
            .is_some_and(|n| n.trim() == length.trim());
    size(length, 3) || square_of_four || three_dimensional
}

/// The lines of generic arguments and arrays of a fixed dimension in a code text.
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

fn fixed(code: &str) -> bool {
    let (chars, line_of) = joined(&[code.to_string()]);
    !fixed_dimension_lines(&chars, &line_of).is_empty()
}

/// A name declared by an item at the top level of a file, whether it is public, and the rest of
/// the line after the keyword: `pub type Rows = …`, `pub(crate) struct Uvw<…>`.
fn declared(line: &str, keywords: &[&str]) -> Option<(String, bool, String)> {
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    let public = line.starts_with("pub");
    let t = line
        .strip_prefix("pub(crate) ")
        .or_else(|| line.strip_prefix("pub(super) "))
        .or_else(|| line.strip_prefix("pub "))
        .unwrap_or(line);
    let rest = keywords
        .iter()
        .find_map(|k| t.strip_prefix(&format!("{k} ")))?;
    let name: String = rest.chars().take_while(|&c| is_ident(c)).collect();
    (!name.is_empty()).then(|| (name, public, rest.to_string()))
}

/// The names that stand for a fixed dimension: type aliases of one, and types declared with a
/// default dimension; per file those it declares privately, over all files the public ones.
struct FixedNames {
    local: BTreeMap<String, BTreeSet<String>>,
    shared: BTreeSet<String>,
    /// The names each file declares.
    declared_in: BTreeMap<String, BTreeSet<String>>,
    /// Of these, the types with a default dimension, which count only where used without `<`.
    defaulted: BTreeSet<String>,
    /// The aliases declared without parameters: `Name<…>` is another type.
    parameterless: BTreeSet<String>,
}

impl FixedNames {
    fn len(&self) -> usize {
        self.shared.len() + self.local.values().map(BTreeSet::len).sum::<usize>()
    }
}

/// Whether the rest of a declaration gives `N` a default of 1, 2 or 3.
fn default_dimension(rest: &str) -> bool {
    rest.split_once("const N: usize =")
        .is_some_and(|(_, value)| {
            let digits: String = value
                .trim_start()
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            size(&digits, 3)
        })
}

fn fixed_names(sources: &[Source]) -> FixedNames {
    let mut names = FixedNames {
        local: BTreeMap::new(),
        shared: BTreeSet::new(),
        declared_in: BTreeMap::new(),
        defaulted: BTreeSet::new(),
        parameterless: BTreeSet::new(),
    };
    loop {
        let before = names.len();
        for s in sources {
            let mut known = names.shared.clone();
            known.extend(names.local.get(&s.path).into_iter().flatten().cloned());
            for line in &s.code {
                let alias = declared(line, &["type"]).filter(|(_, _, rest)| {
                    rest.split_once('=')
                        .is_some_and(|(_, rhs)| fixed(rhs) || words(rhs).any(|w| known.contains(w)))
                });
                let default = declared(line, &["struct", "enum", "trait", "type"])
                    .filter(|(_, _, rest)| default_dimension(rest));
                if let Some((name, _, _)) = &default {
                    names.defaulted.insert(name.clone());
                }
                if let Some((name, _, rest)) = &alias
                    && !rest[name.len()..].trim_start().starts_with('<')
                {
                    names.parameterless.insert(name.clone());
                }
                for (name, public, _) in alias.into_iter().chain(default) {
                    names
                        .declared_in
                        .entry(s.path.clone())
                        .or_default()
                        .insert(name.clone());
                    if public {
                        names.shared.insert(name);
                    } else {
                        names.local.entry(s.path.clone()).or_default().insert(name);
                    }
                }
            }
        }
        if names.len() == before {
            return names;
        }
    }
}

fn is_use(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("use ") || t.starts_with("pub use ") || t.starts_with("pub(crate) use ")
}

/// The lines of the `use` statements of a file, each up to its `;`.
fn use_lines(code: &[String]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    let mut open = false;
    for (n, line) in code.iter().enumerate() {
        open = open || is_use(line);
        if open {
            out.insert(n);
            open = !line.contains(';');
        }
    }
    out
}

/// Whether a type with a default dimension, named at `start..end` of a line, stands where a type
/// is written, so that the default applies: after `->`, `for`, `impl` or `dyn`; after `:`, `&`
/// (also with a lifetime or `mut`), `[`, `<` or `,` and not followed by `(`, `{` or `::` (an
/// expression or a path, where `N` is inferred); after `(` as the first type of a tuple; never
/// inside a macro call.
fn type_position(chars: &[char], start: usize, end: usize) -> bool {
    let before: String = chars[..start].iter().collect();
    if before.contains("!(") {
        return false;
    }
    let mut previous = before.trim_end();
    // A lifetime or `mut` after `&` (`&'static T`, `&mut T`) stands for the `&`.
    let word = previous.trim_end_matches(is_ident);
    let word = word.strip_suffix('\'').unwrap_or(word).trim_end();
    if word.len() < previous.len() && word.ends_with('&') {
        previous = word;
    }
    let keyword = ["for", "impl", "dyn"].iter().any(|k| {
        previous.ends_with(k)
            && previous[..previous.len() - k.len()]
                .chars()
                .next_back()
                .is_none_or(|c| !is_ident(c))
    });
    if previous.ends_with("->") || keyword {
        return true;
    }
    let rest: String = chars[end..].iter().collect();
    let rest = rest.trim_start();
    let expression = rest.starts_with('(') || rest.starts_with('{') || rest.starts_with("::");
    let single_colon = previous.ends_with(':') && !previous.ends_with("::");
    // After `(` only as the first type of a tuple, `(Uvw, Hkl)`, not as a function, `.map(Uvw)`.
    let after_type_token = single_colon
        || ['&', '[', '<', ','].iter().any(|c| previous.ends_with(*c))
        || (previous.ends_with('(') && rest.starts_with(','));
    after_type_token && !expression
}

/// The lines of a file that use a fixed name: in the file that declares it, or where it is
/// imported (`use`) or named by a path; a type with a default dimension at its declaration and
/// where it stands as a type without `<` (outside `use` lines).
fn fixed_name_lines(s: &Source, names: &FixedNames) -> BTreeSet<usize> {
    let uses = use_lines(&s.code);
    let imported: BTreeSet<&str> = uses
        .iter()
        .flat_map(|&n| words(&s.code[n]))
        .filter(|w| names.shared.contains(*w))
        .collect();
    let local = names.local.get(&s.path);
    let own = names.declared_in.get(&s.path);
    let mut out = BTreeSet::new();
    for (n, line) in s.code.iter().enumerate() {
        if declared(line, &["struct", "enum", "trait", "type"])
            .is_some_and(|(_, _, rest)| default_dimension(&rest))
        {
            out.insert(n);
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let mut start = 0;
        while start < chars.len() {
            if !is_ident(chars[start]) || (start > 0 && is_ident(chars[start - 1])) {
                start += 1;
                continue;
            }
            let end = chars[start..]
                .iter()
                .position(|&c| !is_ident(c))
                .map_or(chars.len(), |p| start + p);
            let word: String = chars[start..end].iter().collect();
            let visible = local.is_some_and(|l| l.contains(&word))
                || own.is_some_and(|l| l.contains(&word))
                || imported.contains(word.as_str())
                || (names.shared.contains(&word)
                    && start >= 2
                    && chars[start - 2..start] == [':', ':']);
            if visible {
                let generics = chars[end..]
                    .iter()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(|&c| c == '<');
                let counts = if names.defaulted.contains(&word) {
                    !generics && !uses.contains(&n) && type_position(&chars, start, end)
                } else {
                    // An alias without parameters followed by `<` is another type of that name.
                    !(generics && names.parameterless.contains(&word))
                };
                if counts {
                    out.insert(n);
                }
            }
            start = end;
        }
    }
    out
}

/// A comparison of `N` with 1, 2 or 3, or `match N`.
fn branches_on_dimension(code: &str) -> bool {
    let tokens: Vec<&str> = code
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '{' | ','))
        .filter(|t| !t.is_empty())
        .collect();
    code.contains("matches!(N,")
        || tokens.windows(2).any(|w| w[0] == "match" && w[1] == "N")
        || tokens.windows(3).any(|w| {
            let comparison = matches!(w[1], "==" | "!=" | "<" | ">" | "<=" | ">=");
            comparison && ((w[0] == "N" && size(w[2], 3)) || (size(w[0], 3) && w[2] == "N"))
        })
}

/// The lines of a `match` whose scrutinee (up to its `{`, also over several lines) names a value
/// `trace`, `…_trace` or `trace_…`: the line of the `match` and every line of its block with an arm
/// (`=>`).
fn trace_tables(chars: &[char], line_of: &[usize]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for i in 0..chars.len() {
        let end = i + "match".len();
        if end > chars.len() || chars[i..end] != ['m', 'a', 't', 'c', 'h'] {
            continue;
        }
        let whole = (i == 0 || !is_ident(chars[i - 1]))
            && chars
                .get(end)
                .is_some_and(|c| c.is_whitespace() || *c == '(');
        if !whole {
            continue;
        }
        let scrutinee: String = chars[end..]
            .iter()
            .take_while(|&&c| c != '{' && c != ';')
            .collect();
        if words(&scrutinee)
            .any(|w| w == "trace" || w.ends_with("_trace") || w.starts_with("trace_"))
        {
            out.insert(line_of[i]);
            let open = end + scrutinee.chars().count();
            if chars.get(open) == Some(&'{')
                && let Some(close) = closing(chars, open, '{', '}')
            {
                for k in open..close {
                    if chars[k] == '=' && chars.get(k + 1) == Some(&'>') {
                        out.insert(line_of[k]);
                    }
                }
            }
        }
    }
    out
}

fn trace_table(code: &str) -> bool {
    let (chars, line_of) = joined(&[code.to_string()]);
    !trace_tables(&chars, &line_of).is_empty()
}

fn in_generic_layer(path: &str) -> bool {
    GENERIC_LAYERS
        .iter()
        .any(|p| path == format!("{p}.rs") || path.starts_with(&format!("{p}/")))
}

fn family_module(path: &str) -> bool {
    in_generic_layer(path)
        && path.trim_end_matches(".rs").split(['/', '_']).any(|part| {
            part == "dimensional"
                || FAMILY_WORDS.iter().any(|w| {
                    part.strip_prefix(w)
                        .is_some_and(|rest| ["", "s", "group", "groups"].contains(&rest))
                })
        })
}

fn family_type(code: &str) -> bool {
    if words(code).any(|w| FAMILY_TYPES.contains(&w)) {
        return true;
    }
    let chars: Vec<char> = code.chars().collect();
    FAMILY_VARIANTS.iter().any(|variant| {
        let length = variant.chars().count();
        (0..chars.len()).any(|i| {
            let end = i + length;
            let here: String = chars[i..end.min(chars.len())].iter().collect();
            if here != *variant
                || (i > 0 && is_ident(chars[i - 1]))
                || chars.get(end).is_some_and(|&c| is_ident(c))
            {
                return false;
            }
            let qualifier = (i >= 2 && chars[i - 2..i] == [':', ':']).then(|| {
                let q_end = i - 2;
                let q_start = chars[..q_end]
                    .iter()
                    .rposition(|&c| !is_ident(c))
                    .map_or(0, |p| p + 1);
                chars[q_start..q_end].iter().collect::<String>()
            });
            let next = chars[end..].iter().find(|c| !c.is_whitespace());
            qualifier.is_some_and(|q| q != "Set") || matches!(next, Some('(' | '{'))
        })
    })
}

/// The first lines of signatures (also over several lines) that return an `AffineOp` from a point
/// operation: in an `impl` of `PointOp`, or of `SymOp` generic over its translation part `W`, or
/// with a parameter that names `PointOp`.
fn affine_from_generic(code: &[String]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    let mut depth = 0_i32;
    let mut point_impl_depth: Option<i32> = None;
    let mut header = String::new();
    let mut in_header = false;
    let mut signature: Option<(usize, String)> = None;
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
                let generic = header.contains("SymOp<") && words(&header).any(|w| w == "W");
                if generic || header.contains("PointOp<") {
                    point_impl_depth = Some(depth);
                }
            }
        } else {
            if signature.is_none() && words(t).any(|w| w == "fn") {
                signature = Some((n, String::new()));
            }
            if let Some((start, text)) = signature.as_mut() {
                text.push_str(line);
                if line.contains('{') || line.trim_end().ends_with(';') {
                    let (parameters, returned) = text.split_once("->").unwrap_or((text, ""));
                    let from_point =
                        point_impl_depth.is_some() || words(parameters).any(|w| w == "PointOp");
                    if from_point && returned.contains("AffineOp<") {
                        out.insert(*start);
                    }
                    signature = None;
                }
            }
        }
        for c in line.chars() {
            if c == '{' {
                depth += 1;
            } else if c == '}' {
                depth -= 1;
                if point_impl_depth == Some(depth) {
                    point_impl_depth = None;
                }
            }
        }
    }
    out
}

/// The lines of a call `.transformed(` (a change of coordinates, whose result is an `AffineOp`)
/// after which the innermost block around it takes a `linear_part`: a point operation turned into
/// an affine one and back.
fn transformed_then_linear(chars: &[char], line_of: &[usize]) -> BTreeSet<usize> {
    let call: Vec<char> = ".transformed(".chars().collect();
    let part: Vec<char> = "linear_part".chars().collect();
    let mut out = BTreeSet::new();
    for i in 0..chars.len() {
        if !chars[i..].starts_with(&call) {
            continue;
        }
        let mut depth = 0;
        let mut open = None;
        for k in (0..i).rev() {
            match chars[k] {
                '}' => depth += 1,
                '{' if depth == 0 => {
                    open = Some(k);
                    break;
                }
                '{' => depth -= 1,
                _ => {}
            }
        }
        let end = open
            .and_then(|o| closing(chars, o, '{', '}'))
            .unwrap_or(chars.len());
        let ident = |c: char| c.is_alphanumeric() || c == '_';
        let whole = |k: usize| {
            chars[k..end].starts_with(&part)
                && (k == 0 || !ident(chars[k - 1]))
                && chars.get(k + part.len()).is_none_or(|&c| !ident(c))
        };
        if (i..end).any(whole) {
            out.insert(line_of[i]);
        }
    }
    out
}

/// `to_affine`, or a conversion `From<PointOp…>` into an `AffineOp`.
fn converts_point(code: &str) -> bool {
    words(code).any(|w| w == "to_affine")
        || (code.contains("From<PointOp") && code.contains("AffineOp"))
}

fn names_symcrys(comment: &str) -> bool {
    let lower = comment.to_lowercase();
    let bytes = lower.as_bytes();
    lower.match_indices("symcrys").any(|(i, _)| {
        let end = i + "symcrys".len();
        let before = i.checked_sub(1).map(|j| bytes[j]);
        let after = bytes.get(end).copied();
        let word = before.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'_')
            && after.is_none_or(|b| !b.is_ascii_alphanumeric() && b != b'_');
        let next_crate = lower[end..].starts_with("-next") || lower[end..].starts_with("_next");
        let crate_name =
            before == Some(b'`') && after == Some(b'`') && lower[..i].ends_with("crate `");
        let path = lower[end..].starts_with("::");
        word && !next_crate && !crate_name && !path
    })
}

type Found = BTreeMap<(String, String), BTreeMap<usize, String>>;

/// The key types of the families: every type that implements `CatalogueKey`.
fn family_keys(sources: &[Source]) -> BTreeSet<String> {
    sources
        .iter()
        .flat_map(|s| &s.code)
        .filter_map(|line| {
            let (_, rest) = line.split_once("CatalogueKey for ")?;
            let name: String = rest.chars().take_while(|&c| is_ident(c)).collect();
            (!name.is_empty()).then_some(name)
        })
        .collect()
}

/// The found lines (0-based, with their text) of every check and file, without empty ones.
fn found() -> Found {
    let sources = sources();
    let names = fixed_names(&sources);
    let keys = family_keys(&sources);
    let mut out = BTreeMap::new();
    for s in &sources {
        let mut add = |check: &str, lines: BTreeSet<usize>| {
            if !lines.is_empty() {
                let texts = lines
                    .into_iter()
                    .map(|n| {
                        let text = if check == "family-module" {
                            "(the file)".to_string()
                        } else {
                            s.raw[n].trim().to_string()
                        };
                        (n, text)
                    })
                    .collect();
                out.insert((check.to_string(), s.path.clone()), texts);
            }
        };
        let (chars, line_of) = joined(&s.code);
        let mut fixed_lines = fixed_dimension_lines(&chars, &line_of);
        fixed_lines.extend(fixed_name_lines(s, &names));
        fixed_lines.extend(trace_tables(&chars, &line_of));
        fixed_lines.extend((0..s.code.len()).filter(|&n| branches_on_dimension(&s.code[n])));
        add("fixed-dimension", fixed_lines);
        if in_generic_layer(&s.path) {
            add(
                "family-type",
                (0..s.code.len())
                    .filter(|&n| {
                        family_type(&s.code[n]) || words(&s.code[n]).any(|w| keys.contains(w))
                    })
                    .collect(),
            );
        }
        if family_module(&s.path) {
            add("family-module", BTreeSet::from([0]));
        }
        let mut affine: BTreeSet<usize> = (0..s.code.len())
            .filter(|&n| converts_point(&s.code[n]))
            .collect();
        affine.extend(affine_from_generic(&s.code));
        affine.extend(transformed_then_linear(&chars, &line_of));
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
    kind: String,
    reason: String,
    lines: Vec<String>,
}

fn check_header(check: &str, kind: &str, reason: &str, at: &dyn Fn(&str) -> String) {
    assert!(
        CHECKS.contains(&check),
        "{}",
        at(&format!("the check {check:?} is none of {CHECKS:?}"))
    );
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
                    "a temporary entry begins its reason with the item of the plan that removes \
                     it, one of {ITEMS:?}, not {item:?}"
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
}

fn allowlist() -> BTreeMap<(String, String), Vec<Entry>> {
    let text = std::fs::read_to_string(crate_dir().join("tests/architecture.allowlist"))
        .expect("the allowlist exists");
    let mut out: BTreeMap<(String, String), Vec<Entry>> = BTreeMap::new();
    let mut current: Option<(String, String)> = None;
    for (n, line) in text.lines().enumerate() {
        let at = |what: &str| format!("allowlist line {}: {what}", n + 1);
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            let key = current
                .as_ref()
                .unwrap_or_else(|| panic!("{}", at("a listed line before the first entry")));
            out.get_mut(key)
                .and_then(|es| es.last_mut())
                .expect("the current entry")
                .lines
                .push(line.trim().to_string());
            continue;
        }
        let mut parts = line.split_whitespace();
        let (Some(check), Some(path), Some(kind)) = (parts.next(), parts.next(), parts.next())
        else {
            panic!("{}", at("an entry is `check path kind reason`"));
        };
        let reason = parts.collect::<Vec<_>>().join(" ");
        check_header(check, kind, &reason, &at);
        let key = (check.to_string(), path.to_string());
        let entries = out.entry(key.clone()).or_default();
        assert!(
            !entries.iter().any(|e| e.kind == kind && e.reason == reason),
            "{}",
            at(&format!(
                "a second entry for {check} {path} with the same reason"
            ))
        );
        entries.push(Entry {
            kind: kind.to_string(),
            reason,
            lines: Vec::new(),
        });
        current = Some(key);
    }
    out
}

/// The texts of `a` without those of `b`, counted as a multiset.
fn without<'a>(a: &[&'a str], b: &[&str]) -> Vec<&'a str> {
    let mut rest: BTreeMap<&str, usize> = BTreeMap::new();
    for t in b {
        *rest.entry(t).or_default() += 1;
    }
    a.iter()
        .filter(|t| match rest.get_mut(*t) {
            Some(k) if *k > 0 => {
                *k -= 1;
                false
            }
            _ => true,
        })
        .copied()
        .collect()
}

/// The findings of one check and file: lines found but not listed, and lines listed but gone.
fn findings_of(
    (check, path): &(String, String),
    lines: Option<&BTreeMap<usize, String>>,
    entries: Option<&Vec<Entry>>,
) -> Vec<String> {
    let found_texts: Vec<&str> = lines
        .map(|l| l.values().map(String::as_str).collect())
        .unwrap_or_default();
    let listed: Vec<&str> = entries
        .map(|es| {
            es.iter()
                .flat_map(|e| e.lines.iter().map(String::as_str))
                .collect()
        })
        .unwrap_or_default();
    let new = without(&found_texts, &listed);
    let gone = without(&listed, &found_texts);
    let mut out = Vec::new();
    if !new.is_empty() {
        // Every line whose text is found more often than listed: a new one is among them.
        let at: Vec<String> = lines
            .into_iter()
            .flatten()
            .filter(|(_, t)| new.contains(&t.as_str()))
            .map(|(n, t)| format!("    {path}:{}: {t}", n + 1))
            .collect();
        out.push(format!(
            "{check} {path}: lines not in the allowlist. Make the code generic (GUIDE.md §10); a \
             permanent entry needs its mathematical reason and consent (CLAUDE.md, \"Staying on \
             the plan\"):\n{}",
            at.join("\n")
        ));
    }
    if !gone.is_empty() {
        let at: Vec<String> = gone
            .iter()
            .map(|t| {
                let entry = entries
                    .into_iter()
                    .flatten()
                    .find(|e| e.lines.iter().any(|l| l == t))
                    .map_or(String::new(), |e| format!("{} {}", e.kind, e.reason));
                format!("    {t}    ({entry})")
            })
            .collect();
        out.push(format!(
            "{check} {path}: listed lines no longer found; remove them from their entries:\n{}",
            at.join("\n")
        ));
    }
    out
}

#[test]
fn the_library_code_holds_the_architecture_up_to_its_allowlist() {
    let found = found();
    let allowed = allowlist();
    if std::env::var_os("ARCHITECTURE_PRINT").is_some() {
        for ((check, path), lines) in &found {
            println!("{check} {path} ? ?");
            for text in lines.values() {
                println!("    {text}");
            }
        }
    }
    for ((check, path), entries) in &allowed {
        for e in entries {
            assert!(
                !e.lines.is_empty(),
                "the entry {check} {path} {} {} lists no line",
                e.kind,
                e.reason
            );
        }
    }
    let keys: BTreeSet<&(String, String)> = found.keys().chain(allowed.keys()).collect();
    let findings: Vec<String> = keys
        .into_iter()
        .flat_map(|key| findings_of(key, found.get(key), allowed.get(key)))
        .collect();
    assert!(
        findings.is_empty(),
        "{}\n\n{} finding(s) (GUIDE.md §10, \"Architecture tests\")",
        findings.join("\n\n"),
        findings.len()
    );
}

#[test]
fn the_patterns_of_fixed_dimensions_match_what_they_name() {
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
        "let flat: [f64; 9] = x;",
        "fn f(ops: &[([f64; 9], f64)]) {",
        "let m = [[0.0; 6]; 6];",
        "let t: [f64; 27] = x;",
        "const S: [&[&[i64]]; 3] = x;",
        "const T: [&'static [u8]; 2] = x;",
        "fn f<'a>(rows: [&'a [i64]; 3]) {",
        "fn g(rows: [&mut [f64]; 3]) {",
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
        "let e: [u8; 8] = x;",
        "const NAMES: [&str; 3] = x;",
        "let w: [Self; 9] = x;",
        "fn h<'a>(names: [&'a str; 3]) {",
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
    assert!(branches_on_dimension("        if N == 2 {"));
    assert!(branches_on_dimension("    match N {"));
    assert!(branches_on_dimension("if 3 != N && x {"));
    assert!(!branches_on_dimension("if n == 2 {"));
    assert!(branches_on_dimension("    matches!(N, 2 | 3)"));
    assert!(trace_table("    match trace {"));
    let (chars, line_of) = joined(&[
        "let order = match (".to_string(),
        "    det,".to_string(),
        "    trace,".to_string(),
        ") {".to_string(),
        "let t = match kind { _ => trace };".to_string(),
    ]);
    assert_eq!(trace_tables(&chars, &line_of), BTreeSet::from([0]));
    let (chars, line_of) = joined(&[
        "match rotation.trace() {".to_string(),
        "    3 => Some(1),".to_string(),
        "    -1 => {".to_string(),
        "        Some(2)".to_string(),
        "    }".to_string(),
        "    _ => None,".to_string(),
        "}".to_string(),
        "let k = match kind { A => 1 };".to_string(),
    ]);
    assert_eq!(trace_tables(&chars, &line_of), BTreeSet::from([0, 1, 2, 5]));
    let typed = |line: &str, name: &str| {
        let chars: Vec<char> = line.chars().collect();
        let start = line.find(name).expect("the name is in the line");
        type_position(&chars, start, start + name.len())
    };
    assert!(typed("fn f(u: Uvw) -> Hkl {", "Uvw"));
    assert!(typed("fn f(u: Uvw) -> Hkl {", "Hkl"));
    assert!(typed("    ) -> Result<&'static Position> {", "Position"));
    assert!(typed("let v: Vec<Uvw> = x;", "Uvw"));
    assert!(typed("impl Direction for Uvw {", "Uvw"));
    assert!(typed("fn f(x: &mut Uvw, y: (Hkl, Uvw)) {}", "Hkl"));
    assert!(!typed("let u = Uvw([1, 0, 0]);", "Uvw"));
    assert!(!typed("x(&[Uvw([0, 0, 1])]);", "Uvw"));
    assert!(!typed("let c = Coordinates { x };", "Coordinates"));
    assert!(!typed("let u: Uvw<3> = Uvw::new(x);", "Uvw::"));
    assert!(!typed("text_n!(Uvw, Hkl);", "Hkl"));
    assert!(!typed("reduce(x).map(Uvw)", "Uvw"));
    assert!(trace_table("let order = match (det, trace) {"));
    assert!(!trace_table("let t = op.trace();"));
    assert!(default_dimension(
        "Uvw<const N: usize = 3>(Vector<i64, N>);"
    ));
    assert!(!default_dimension("Uvw<const N: usize>(Vector<i64, N>);"));
}

#[test]
fn the_lexer_and_the_other_patterns_match_what_they_name() {
    let lines: Vec<String> = [
        "fn a() {}",
        "#[cfg(test)]",
        "fn h() { let s = \"{\"; }",
        "fn c(m: Matrix<i64, 2>) {}",
        "#[cfg(all(test, feature = \"x\"))]",
        "mod tests {",
        "    fn b() {}",
        "}",
        "#[cfg(not(test))]",
        "fn d() {}",
        "#[cfg(any(test, feature = \"y\"))]",
        "fn e() {}",
        "#[cfg(test)]",
        "const C: [i64; 3] = [1, 2,",
        "    3];",
        "#[cfg(test)]",
        "use x::y,",
    ]
    .map(str::to_string)
    .to_vec();
    let (code, _) = split(&lines);
    assert_eq!(
        test_item_lines(&code),
        BTreeSet::from([1, 2, 4, 5, 6, 7, 12, 13, 14, 15, 16])
    );

    let (code, comments) = split(&[
        "let s = \"[0; 3]\"; // [0; 3] as symcrys does".to_string(),
        "/* symcrys */ let c = ']';".to_string(),
        "let q = ('\\'', '\"'); let m: Matrix<i64, 2> = x;".to_string(),
        "let r = br\"\\\"; let n: Vector<i64, 3> = y;".to_string(),
    ]);
    assert!(!fixed(&code[0]) && names_symcrys(&comments[0]) && names_symcrys(&comments[1]));
    assert!(fixed(&code[2]), "{}", code[2]);
    assert!(fixed(&code[3]), "{}", code[3]);
    assert!(!names_symcrys(
        "//! the new implementation of the crate `symcrys`, on one core"
    ));
    assert!(names_symcrys("/// as `symcrys` does"));
    assert!(names_symcrys("// Symcrys reads it so"));
    assert!(names_symcrys("// a symcrys-like reading"));
    assert!(!names_symcrys("/// use symcrys::Rational;"));
    assert!(!names_symcrys("// the crate symcrys-next"));

    assert!(family_module("analysis/orbits/plane.rs"));
    assert!(family_module("analysis/planes.rs"));
    assert!(family_module("group/layergroup.rs"));
    assert!(family_module("analysis/three_dimensional.rs"));
    assert!(!family_module("analysis/linear.rs"));
    assert!(family_module("analysis/wyckoff/frieze_points.rs"));
    assert!(family_module("analysis/plane_groups.rs"));
    assert!(!family_module("catalogue/plane.rs"));
    assert!(!family_module("analysis/orbits.rs"));
    assert!(in_generic_layer("group.rs") && in_generic_layer("op.rs"));
    assert!(!in_generic_layer("operation.rs"));
    assert!(family_type("fn f(s: Setting<PlaneGroup>) {"));
    assert!(family_type("Of::Frieze(s) => x,"));
    assert!(family_type("Of::Line(s) => x,"));
    assert!(family_type("Of::Rod(s) => x,"));
    assert!(family_type("Layer { x } => x,"));
    assert!(family_type("Self::Space(s) => s.group(),"));
    assert!(family_type("Self::Plane(s) => s.group(),"));
    assert!(family_type("if system == CrystalSystem::Cubic {"));
    assert!(!family_type("fn f(s: Setting<K>) {"));
    assert!(!family_type("Set::Plane => 0,"));
    assert!(family_type("Plane { x } => x,"));
    assert!(!family_type("use crate::catalogue::PlaneGroupKeys;"));
}

#[test]
fn the_patterns_of_a_point_operation_made_affine_match_what_they_name() {
    let generic = [
        "impl<const N: usize, T: TimeReversal, W: TranslationPart<N>> SymOp<N, T, W> {",
        "    pub fn transformed(&self, c: &CoordinateChange<N>) -> Result<AffineOp<N, T>> { x }",
        "}",
        "impl<const N: usize, T: TimeReversal> SymOp<N, T, Vector<Rational, N>> {",
        "    pub fn compose(&self) -> AffineOp<N, T> { x }",
        "}",
        "impl<const N: usize, W: TranslationPart<N>> SymOp<N, Plain, W> {",
        "    pub fn shifted(",
        "        &self,",
        "    ) -> Result<AffineOp<N, Plain>> {",
        "    }",
        "}",
    ]
    .map(str::to_string);
    assert_eq!(affine_from_generic(&generic), BTreeSet::from([1, 7]));
    let lifted = [
        "impl<const N: usize, T: TimeReversal> PointOp<N, T> {",
        "    fn lift(&self) -> AffineOp<N, T> { x }",
        "}",
        "fn lift<const N: usize>(op: &PointOp<N>) -> AffineOp<N> { x }",
        "fn compose<const N: usize>(a: &AffineOp<N>) -> AffineOp<N> { x }",
    ]
    .map(str::to_string);
    assert_eq!(affine_from_generic(&lifted), BTreeSet::from([1, 3]));
    assert!(converts_point("    let a = op.to_affine();"));
    assert!(converts_point(
        "impl<const N: usize> From<PointOp<N>> for AffineOp<N> {"
    ));
    assert!(!converts_point(
        "impl From<Matrix<i64, 2>> for AffineOp<2> {"
    ));
    let (chars, line_of) = joined(&[
        "let ops = gens.iter().map(|g| {".to_string(),
        "    let changed = g".to_string(),
        "        .transformed(&change)".to_string(),
        "        .expect(\"a setting\");".to_string(),
        "    operation(*changed.linear_part())".to_string(),
        "});".to_string(),
        "let moved = op.transformed(&change)?;".to_string(),
        "let p = point(moved);".to_string(),
        "fn f(op: &AffineOp<3>) -> Matrix<i64, 3> {".to_string(),
        "    let moved = op.transformed(&change)?;".to_string(),
        "    let w = change.inverse_linear_part();".to_string(),
        "    linear_parts(&[moved])".to_string(),
        "}".to_string(),
    ]);
    assert_eq!(
        transformed_then_linear(&chars, &line_of),
        BTreeSet::from([2])
    );
}

#[test]
fn the_fixed_names_count_where_they_are_visible() {
    let source = |path: &str, lines: &[&str]| {
        let raw: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
        let (code, comments) = split(&raw);
        Source {
            path: path.to_string(),
            raw,
            code,
            comments,
        }
    };
    let declaring = source(
        "a.rs",
        &[
            "pub(crate) type Rows = [[f64; 3]; 3];",
            "type Pair = (Rows, u8);",
            "pub struct Uvw<const N: usize = 3>(pub [i64; N]);",
            "fn f(r: &Rows, p: Pair) -> Uvw { Uvw([0; 3]) }",
        ],
    );
    let using = source(
        "b.rs",
        &[
            "use crate::a::{",
            "    Rows, Uvw,",
            "};",
            "fn g(r: Rows) {}",
            "fn h(u: Uvw<2>) -> Uvw { x }",
            "fn k(r: exact::Rows<N>) {}",
            "let u = Uvw([1, 0, 0]);",
        ],
    );
    let other = source("c.rs", &["fn m(p: Pair) {}", "fn n(r: crate::a::Rows) {}"]);
    let names = fixed_names(&[declaring, using, other]);
    assert_eq!(
        names.shared,
        BTreeSet::from(["Rows".to_string(), "Uvw".to_string()])
    );
    assert!(names.local["a.rs"].contains("Pair"));
    assert_eq!(names.defaulted, BTreeSet::from(["Uvw".to_string()]));
    let lines = |path: &str, lines: &[&str]| fixed_name_lines(&source(path, lines), &names);
    assert_eq!(
        lines(
            "a.rs",
            &[
                "pub(crate) type Rows = [[f64; 3]; 3];",
                "type Pair = (Rows, u8);",
                "pub struct Uvw<const N: usize = 3>(pub [i64; N]);",
                "fn f(r: &Rows, p: Pair) -> Uvw { Uvw([0; 3]) }",
            ]
        ),
        BTreeSet::from([0, 1, 2, 3])
    );
    assert_eq!(
        lines(
            "b.rs",
            &[
                "use crate::a::{",
                "    Rows, Uvw,",
                "};",
                "fn g(r: Rows) {}",
                "fn h(u: Uvw<2>) -> Uvw { x }",
                "fn k(r: exact::Rows<N>) {}",
                "let u = Uvw([1, 0, 0]);",
            ]
        ),
        BTreeSet::from([1, 3, 4])
    );
    assert_eq!(
        lines("c.rs", &["fn m(p: Pair) {}", "fn n(r: crate::a::Rows) {}"]),
        BTreeSet::from([1])
    );
}

/// Whether a text between brackets is a pattern of names: two or three parts, each a name (also
/// with `&`, `ref` or `mut`, or `_`) or again such a pattern (`[[a, b], [c, d]]`).
fn names_pattern(inner: &str) -> bool {
    let parts = top_level(inner, ',');
    matches!(parts.len(), 2 | 3)
        && parts.iter().all(|p| {
            let p = p.trim().trim_start_matches('&');
            let p = p.strip_prefix("ref ").unwrap_or(p).trim();
            let p = p.strip_prefix("mut ").unwrap_or(p).trim();
            match p.strip_prefix('[').and_then(|q| q.strip_suffix(']')) {
                Some(nested) => names_pattern(nested),
                None => !p.is_empty() && p.chars().all(is_ident),
            }
        })
}

/// The patterns of code of a fixed dimension that a line of code has, each once, by name: a
/// range with the bound of two or three (`0..3`, `..=2`, `0..3usize`), an index 1 or 2 of a value
/// (`v[2]`, `m[1][2]`), and an array of two or three names taken apart or put together
/// (`let [x, y, z]`, `let [[a, b], [c, d]]`, `|&[h, k]|`, `for [i, j]`, `Some([x, y])`,
/// `[a, b, c] =>`). Candidates for the audits, which read them.
fn body_patterns(code: &str) -> Vec<&'static str> {
    let chars: Vec<char> = code.chars().collect();
    let mut out = Vec::new();
    let range = (0..chars.len().saturating_sub(1)).any(|k| {
        if chars[k] != '.' || chars[k + 1] != '.' || chars.get(k + 2) == Some(&'.') {
            return false;
        }
        if k > 0 && chars[k - 1] == '.' {
            return false;
        }
        let inclusive = chars.get(k + 2) == Some(&'=');
        let start = (k + 2 + usize::from(inclusive)).min(chars.len());
        let digits: String = chars[start..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let rest: String = chars[start + digits.len()..]
            .iter()
            .take_while(|&&c| is_ident(c) || c == '.')
            .collect();
        let suffix = rest.is_empty()
            || ["usize", "_usize", "u8", "_u8", "i64", "_i64", "u32", "_u32"]
                .contains(&rest.as_str());
        let bound = if inclusive {
            matches!(digits.as_str(), "1" | "2")
        } else {
            matches!(digits.as_str(), "2" | "3")
        };
        bound && suffix
    });
    if range {
        out.push("range");
    }
    let index = chars.windows(3).enumerate().any(|(k, w)| {
        w[0] == '['
            && matches!(w[1], '1' | '2')
            && w[2] == ']'
            && k > 0
            && (is_ident(chars[k - 1]) || matches!(chars[k - 1], ')' | ']'))
    });
    if index {
        out.push("index");
    }
    let destructuring = (0..chars.len()).any(|k| {
        if chars[k] != '[' || (k > 0 && chars[k - 1] == '[') {
            return false;
        }
        let Some(end) = closing(&chars, k, '[', ']') else {
            return false;
        };
        let before: String = chars[..k].iter().collect();
        let before = before.trim_end();
        let after: String = chars[end + 1..].iter().collect();
        let after = after.trim_start();
        let opens = ["let", "for", "|", "|&", "Some(", "Ok("]
            .iter()
            .any(|o| before.ends_with(o) && !before.ends_with("||"));
        let arm = after.starts_with("=>")
            || (after.starts_with('=') && !after.starts_with("=="))
            || after.starts_with("in ");
        let inner: String = chars[k + 1..end].iter().collect();
        (opens || arm) && names_pattern(&inner)
    });
    if destructuring {
        out.push("destructuring");
    }
    out
}

/// The figures of a checkpoint by one fixed method (`CLAUDE.md`, "Staying on the plan"): the
/// entries and lines of the allowlist by kind, its temporary lines by item, the lines of library
/// code (lines with code once comments are taken out; blank and comment-only lines do not count),
/// and the candidates: the lines of library code (bodies, constants and signatures alike) with a
/// pattern of [`body_patterns`] that are not listed under `fixed-dimension` for their file
/// (compared as a multiset), by pattern (each line once per pattern) and by file. Taken on a clean
/// checkout of a commit, run with
/// `cargo test -p symcrys-next --test architecture -- --ignored --nocapture`.
#[test]
#[ignore = "prints the figures of a checkpoint"]
fn the_figures_of_a_checkpoint() {
    let allowed = allowlist();
    let mut kinds: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut items: BTreeMap<&str, usize> = BTreeMap::new();
    for e in allowed.values().flatten() {
        let k = kinds.entry(e.kind.as_str()).or_default();
        k.0 += 1;
        k.1 += e.lines.len();
        if e.kind == "temporary" {
            let item = e.reason.split_whitespace().next().unwrap_or_default();
            *items.entry(item).or_default() += e.lines.len();
        }
    }
    for (kind, (entries, lines)) in &kinds {
        println!("allowlist {kind}: {entries} entries, {lines} lines");
    }
    let by_item: Vec<String> = items.iter().map(|(i, n)| format!("{i}: {n}")).collect();
    println!("temporary lines by item: {}", by_item.join(" · "));

    let sources = sources();
    let code_lines: usize = sources
        .iter()
        .map(|s| s.code.iter().filter(|c| !c.trim().is_empty()).count())
        .sum();
    println!(
        "library: {} files, {code_lines} lines of code",
        sources.len()
    );

    let mut patterns: BTreeMap<&str, usize> = BTreeMap::new();
    let mut files: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &sources {
        let mut listed: BTreeMap<&str, usize> = BTreeMap::new();
        let key = ("fixed-dimension".to_string(), s.path.clone());
        for e in allowed.get(&key).into_iter().flatten() {
            for line in &e.lines {
                *listed.entry(line.as_str()).or_default() += 1;
            }
        }
        for (code, raw) in s.code.iter().zip(&s.raw) {
            let found = body_patterns(code);
            if found.is_empty() {
                continue;
            }
            if let Some(n) = listed.get_mut(raw.trim()).filter(|n| **n > 0) {
                *n -= 1;
                continue;
            }
            for p in found {
                *patterns.entry(p).or_default() += 1;
            }
            *files.entry(s.path.as_str()).or_default() += 1;
        }
    }
    let total: usize = files.values().sum();
    let by_pattern: Vec<String> = patterns.iter().map(|(p, n)| format!("{p}: {n}")).collect();
    println!(
        "candidate lines outside the allowlist: {total} (lines with {})",
        by_pattern.join(" · ")
    );
    for (path, n) in &files {
        println!("    {n:>4} {path}");
    }
}

#[test]
fn the_patterns_of_the_figures_match_what_they_name() {
    for (code, expected) in [
        ("for i in 0..3 {", vec!["range"]),
        ("for i in 0..3 { for j in 0..3 {", vec!["range"]),
        ("(0..=2).map(|k| x)", vec!["range"]),
        ("for i in 0..3usize {", vec!["range"]),
        ("for i in 0..3_usize {", vec!["range"]),
        ("for i in 0..n {", vec![]),
        ("for i in 0..32 {", vec![]),
        ("let s = &v[1..];", vec![]),
        ("let t = x.0..3;", vec!["range"]),
        ("let z = v[2] * m[1][2];", vec!["index"]),
        ("let pair = [1, 2];", vec![]),
        ("let v = [a, b, c];", vec![]),
        ("f([a, b])", vec![]),
        ("let [x, y, z] = v.0;", vec!["destructuring"]),
        ("let [a, b] = p; let [c, d] = q;", vec!["destructuring"]),
        ("let [[a, b], [c, d]] = m.0;", vec!["destructuring"]),
        ("let [ref a, ref b] = p;", vec!["destructuring"]),
        ("rows.map(|[a, b]| a + b)", vec!["destructuring"]),
        ("rows.map(|&[h, k]| h + k)", vec!["destructuring"]),
        ("for [i, j] in pairs {", vec!["destructuring"]),
        ("Some([x, y]) => x,", vec!["destructuring"]),
        ("[a, b, c] => a,", vec!["destructuring"]),
        ("let [first, ..] = list;", vec![]),
        ("let [a, b, c, d] = q;", vec![]),
        ("let Foo { a, b } = f;", vec![]),
        ("if a || [x, y] == p {", vec![]),
        ("for k in 1..3 { let w = u[1]; }", vec!["range", "index"]),
    ] {
        assert_eq!(body_patterns(code), expected, "{code}");
    }
}

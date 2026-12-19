//! Every public method of the library that can fail names itself in the errors that leave it
//! (GUIDE.md §5, "Errors"): its body is `crate::error::named("<Type>::<method>", || …)`, the type
//! as the header of its `impl` writes it, a free function by its name. This holds for every
//! `pub fn` that returns a `Result`, and for `from_str` and `try_from` of `FromStr` and `TryFrom`;
//! a `const fn` cannot run a closure, and its errors carry no operation.

use std::fs;
use std::path::{Path, PathBuf};

/// The files of library code: `src/` without its test modules and files.
fn library_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("src is readable")
        .map(|e| e.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "tests") {
                library_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.file_name().is_some_and(|n| n != "tests.rs")
        {
            out.push(path);
        }
    }
}

/// The type and the trait of the header of an `impl` at the start of a line.
fn impl_header(line: &str) -> Option<(String, Option<String>)> {
    let rest = line.strip_prefix("impl")?;
    // Skip the generic parameters of the impl.
    let rest = if rest.starts_with('<') {
        let mut depth = 0;
        let mut end = 0;
        for (i, c) in rest.char_indices() {
            match c {
                '<' => depth += 1,
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        &rest[end..]
    } else {
        rest
    };
    let name = |text: &str| -> String {
        let path: String = text
            .trim()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
            .collect();
        path.rsplit("::").next().unwrap_or_default().to_string()
    };
    match rest.split_once(" for ") {
        Some((trait_part, ty)) => Some((name(ty), Some(name(trait_part)))),
        None => Some((name(rest), None)),
    }
}

/// The methods that can fail without naming themselves, with their file and line.
fn unnamed_methods() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    library_files(&root, &mut files);
    let mut found = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).expect("a source file");
        let lines: Vec<&str> = text.lines().collect();
        let mut header: Option<(String, Option<String>)> = None;
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.starts_with("#[cfg(test)]") {
                break;
            }
            if let Some(h) = impl_header(line) {
                header = Some(h);
            }
            let (indent, rest) = if let Some(rest) = line.strip_prefix("    ") {
                ("    ", rest)
            } else {
                ("", line)
            };
            let public = rest.starts_with("pub fn ");
            let read = indent == "    "
                && header
                    .as_ref()
                    .is_some_and(|(_, t)| matches!(t.as_deref(), Some("FromStr" | "TryFrom")))
                && (rest.starts_with("fn from_str(") || rest.starts_with("fn try_from("));
            if !(public || read) {
                i += 1;
                continue;
            }
            let name: String = rest
                .trim_start_matches("pub ")
                .trim_start_matches("fn ")
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let mut signature = line.to_string();
            let mut j = i;
            while !lines[j].trim_end().ends_with('{') {
                j += 1;
                signature.push_str(lines[j]);
            }
            let fallible = signature
                .rsplit_once("->")
                .is_some_and(|(_, ret)| ret.trim_start().starts_with("Result<"));
            if fallible {
                let label = match (&header, indent) {
                    (Some((ty, _)), "    ") => format!("{ty}::{name}"),
                    _ => name.clone(),
                };
                let first = lines.get(j + 1).map_or("", |l| l.trim());
                if !first.starts_with(&format!("crate::error::named(\"{label}\"")) {
                    let file = path.strip_prefix(&root).unwrap_or(&path).display();
                    found.push(format!("{file}:{}: {label}", i + 1));
                }
            }
            i = j + 1;
        }
    }
    found
}

#[test]
fn every_public_method_that_can_fail_names_itself_in_its_errors() {
    let unnamed = unnamed_methods();
    assert!(
        unnamed.is_empty(),
        "methods whose errors do not name them (wrap the body in \
         `crate::error::named(\"<Type>::<method>\", || …)`):\n{}",
        unnamed.join("\n")
    );
}

#[test]
fn the_check_reads_the_headers_of_impls() {
    assert_eq!(
        impl_header("impl<const N: usize, T: TimeReversal> PointOp<N, T> {"),
        Some(("PointOp".to_string(), None))
    );
    assert_eq!(
        impl_header("impl FromStr for Hkil {"),
        Some(("Hkil".to_string(), Some("FromStr".to_string())))
    );
    assert_eq!(
        impl_header("impl TryFrom<CellParameters> for LatticeBasis<3> {"),
        Some(("LatticeBasis".to_string(), Some("TryFrom".to_string())))
    );
    assert_eq!(impl_header("    impl Foo {"), None);
}

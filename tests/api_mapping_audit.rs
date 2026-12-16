//! The public API of the crate against its mapping to the bindings, `crates/MAPPING.md`, in both
//! directions: every public item that the head of the mapping gives a row ("How to read it") has
//! exactly one row, by its one public path as the column **Rust** writes it, and every row names
//! an item of the crate.
//!
//! **The inventory** of the public API is read from the JSON output of rustdoc, an unstable format
//! that only a nightly toolchain writes. The toolchain is pinned, and so is the version of the
//! format that this test reads ([`FORMAT_VERSION`]); a new pin changes both deliberately, here
//! ([`TOOLCHAIN`]) and in the job `gates` of `.github/workflows/ci.yml` (`RUSTDOC_NIGHTLY`). The
//! test that needs the JSON is ignored by default, so that the gate `test` runs on stable Rust; CI
//! runs it in the step `mapping`:
//!
//! ```text
//! cargo +nightly-2026-12-15 rustdoc -p symcrys --lib --all-features -- -Z unstable-options --output-format json --document-hidden-items
//! cargo test --test api_mapping_audit -- --ignored
//! ```
//!
//! Hidden items are documented, so that a public item marked `#[doc(hidden)]` needs its row as
//! well. The JSON is read from the path in the environment variable `SYMCRYS_RUSTDOC_JSON`, else
//! from `doc/symcrys.json` in the target directory of Cargo (`CARGO_TARGET_DIR`, relative to the
//! root of the workspace, or `target`).
//!
//! **The items that get rows**, as the head of the mapping lists them: every module, struct, enum,
//! trait, type alias, constant, free function and every other item of a public module, by the
//! path under which it is public; every inherent method and associated constant of a public type, one row per
//! name, whatever the number of impl blocks (the methods of `Setting` that exist for some
//! families only); every public field, a tuple field by its index; every item of a public trait;
//! every variant of an enum one of whose variants carries data, and every variant of `Error`;
//! every `From` and `TryFrom` impl, written `impl From<A> for B` with `A` and `B` by their public
//! paths without generic arguments where they are types of the crate, and as Rust writes them
//! otherwise (a primitive, a generic parameter, an array); and every `Neg` impl.
//! A type whose row has a mark (`**Excluded:**`, `**Folded:**`, `**Native:**`, `**Array:**`) that
//! applies to both bindings covers its members, fields, items and its `Neg` impl: they have no
//! rows. A mark applies to both bindings unless the note names one of them right after it
//! (`**Native:** Python: …`).

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use common::markdown::Document;
use serde_json::Value;

/// The version of the JSON format of rustdoc that this test reads: that of the pinned nightly
/// toolchain (`nightly-2026-12-15`).
const FORMAT_VERSION: u64 = 61;

/// The pinned toolchain that writes the JSON; CI pins it as `RUSTDOC_NIGHTLY` of the job `gates`.
const TOOLCHAIN: &str = "nightly-2026-12-15";

/// Where the pin lives, for the messages of the test.
const PIN: &str = "the constant TOOLCHAIN of tests/api_mapping_audit.rs and RUSTDOC_NIGHTLY of \
                   the job gates in .github/workflows/ci.yml";

/// The header of the tables of the mapping.
const HEADER: [&str; 4] = ["Rust", "Python", "TypeScript", "Note"];

/// The marks that a note may begin with.
const MARKS: [&str; 4] = ["Excluded", "Folded", "Native", "Array"];

/// The bindings, as the notes of the mapping name them.
const BINDINGS: [&str; 2] = ["Python", "TypeScript"];

fn workspace() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A row of the mapping.
struct Row {
    /// The path of the column **Rust**, without its backticks.
    rust: String,
    /// The cells of the columns **Python** and **TypeScript**.
    cells: [String; 2],
    /// The mark the note begins with, and the bindings it applies to.
    mark: Option<(String, [bool; 2])>,
}

impl Row {
    /// Whether the mark of the row applies to both bindings.
    fn is_marked_for_both(&self) -> bool {
        self.mark
            .as_ref()
            .is_some_and(|(_, bindings)| bindings.iter().all(|&b| b))
    }
}

/// The mark at the start of a note, and the bindings it applies to.
fn mark(note: &str) -> Result<Option<(String, [bool; 2])>, String> {
    let Some(rest) = note.strip_prefix("**") else {
        return Ok(None);
    };
    let Some((name, rest)) = rest.split_once(":**") else {
        return Err(format!(
            "a note that begins with ** but with no mark: {note}"
        ));
    };
    if !MARKS.contains(&name) {
        return Err(format!("an unknown mark **{name}:**"));
    }
    let rest = rest.trim_start();
    let bindings = match BINDINGS
        .iter()
        .position(|b| rest.starts_with(&format!("{b}:")))
    {
        Some(i) => [i == 0, i == 1],
        None => [true, true],
    };
    Ok(Some((name.to_string(), bindings)))
}

/// The rows of the mapping, by the path of their column **Rust**; a malformed row or a path with
/// two rows is an error.
fn mapping() -> Result<BTreeMap<String, Row>, Vec<String>> {
    let path = workspace().join("crates/MAPPING.md");
    let text = fs::read_to_string(&path).expect("crates/MAPPING.md is readable");
    let tables = Document::parse(&text)
        .tables()
        .map_err(|e| vec![format!("crates/MAPPING.md: {e}")])?;
    let mut rows = BTreeMap::new();
    let mut errors = Vec::new();
    for table in tables.into_iter().filter(|t| t.header == HEADER) {
        for cells in table.rows {
            let [rust, python, typescript, note] =
                <[String; 4]>::try_from(cells).expect("the table has four columns");
            let Some(path) = rust
                .strip_prefix('`')
                .and_then(|r| r.strip_suffix('`'))
                .filter(|p| !p.contains('`'))
            else {
                errors.push(format!(
                    "the column Rust holds no path in backticks: {rust}"
                ));
                continue;
            };
            let mark = match mark(&note) {
                Ok(mark) => mark,
                Err(e) => {
                    errors.push(format!("`{path}`: {e}"));
                    continue;
                }
            };
            let row = Row {
                rust: path.to_string(),
                cells: [python, typescript],
                mark,
            };
            if rows.insert(path.to_string(), row).is_some() {
                errors.push(format!("`{path}` has two rows"));
            }
        }
    }
    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors)
    }
}

/// The marks of the mapping agree with its cells: a binding for which a row is excluded shows `—`,
/// and a binding that shows `—` has the mark `Excluded` or `Folded` for it.
#[test]
fn the_marks_agree_with_the_cells() {
    let rows = mapping().unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
    assert!(rows.len() > 100, "the mapping has its rows");
    let mut errors = Vec::new();
    for row in rows.values() {
        for (b, binding) in BINDINGS.iter().enumerate() {
            let none = row.cells[b] == "—";
            let mark = row
                .mark
                .as_ref()
                .filter(|(_, bindings)| bindings[b])
                .map(|(name, _)| name.as_str());
            if mark == Some("Excluded") && !none {
                errors.push(format!(
                    "`{}`: excluded in {binding}, which shows a counterpart",
                    row.rust
                ));
            }
            if none && !matches!(mark, Some("Excluded" | "Folded")) {
                errors.push(format!(
                    "`{}`: {binding} shows `—` without the mark Excluded or Folded for it",
                    row.rust
                ));
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// The JSON output of rustdoc for the crate: its index of items and the root module.
struct Rustdoc {
    index: BTreeMap<String, Value>,
    root: String,
}

fn id_of(value: &Value) -> String {
    match value {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => panic!("an id of an item: {other}"),
    }
}

impl Rustdoc {
    fn load() -> Self {
        let path = std::env::var_os("SYMCRYS_RUSTDOC_JSON").map_or_else(
            || {
                let target = std::env::var_os("CARGO_TARGET_DIR")
                    .map_or_else(|| PathBuf::from("target"), PathBuf::from);
                workspace().join(target).join("doc/symcrys.json")
            },
            PathBuf::from,
        );
        let text = fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "{}: {e}; write it with `cargo +{TOOLCHAIN} rustdoc -p symcrys --lib \
                 --all-features -- -Z unstable-options --output-format json \
                 --document-hidden-items` (the pin: {PIN}), or name it in SYMCRYS_RUSTDOC_JSON",
                path.display()
            )
        });
        let json: Value = serde_json::from_str(&text).expect("the output of rustdoc is JSON");
        let version = json["format_version"].as_u64();
        assert_eq!(
            version,
            Some(FORMAT_VERSION),
            "{} is of the format {version:?} of the JSON of rustdoc; this test reads the format \
             {FORMAT_VERSION}, which `{TOOLCHAIN}` writes. Write it with that toolchain, or pin \
             a new one ({PIN}, and CLAUDE.md) and check what the new format changes",
            path.display()
        );
        let Value::Object(index) = json["index"].clone() else {
            panic!("the JSON has an index of items")
        };
        Self {
            index: index.into_iter().collect(),
            root: id_of(&json["root"]),
        }
    }

    fn item(&self, id: &Value) -> &Value {
        let id = id_of(id);
        self.index
            .get(&id)
            .unwrap_or_else(|| panic!("the item {id} is in the index"))
    }

    fn is_public(item: &Value) -> bool {
        item["visibility"] == "public"
    }
}

/// The kind of an item (`module`, `struct`, …) and its inner data.
fn inner(item: &Value) -> (&str, &Value) {
    let Value::Object(inner) = &item["inner"] else {
        panic!("an item has its inner data")
    };
    let (kind, data) = inner.iter().next().expect("one kind of item");
    (kind.as_str(), data)
}

fn name(item: &Value) -> &str {
    item["name"].as_str().expect("the item has a name")
}

fn ids(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// The public API of the crate: the items that get rows, by the path of their row.
struct Inventory {
    /// Each item by its path, with its kind.
    items: BTreeMap<String, &'static str>,
    /// The public path of each type of the crate, by its id.
    types: BTreeMap<String, String>,
}

impl Inventory {
    fn of(doc: &Rustdoc) -> Self {
        let mut inventory = Self {
            items: BTreeMap::new(),
            types: BTreeMap::new(),
        };
        let root = doc.root.clone();
        inventory.module(doc, &Value::String(root), "");
        let types: Vec<(String, String)> = inventory
            .types
            .iter()
            .map(|(id, path)| (id.clone(), path.clone()))
            .collect();
        for (id, path) in types {
            inventory.members(doc, doc.item(&Value::String(id)), &path);
        }
        inventory.conversions(doc);
        inventory
    }

    fn insert(&mut self, path: String, kind: &'static str) {
        assert!(
            !self.items.contains_key(&path),
            "`{path}` is public under one path only"
        );
        self.items.insert(path, kind);
    }

    /// The items of a public module, re-exports by the path of the re-export.
    fn module(&mut self, doc: &Rustdoc, id: &Value, prefix: &str) {
        let module = doc.item(id);
        for id in ids(&inner(module).1["items"]) {
            let item = doc.item(id);
            let (kind, data) = inner(item);
            let (target, name) = if kind == "use" {
                assert!(
                    data["is_glob"] == false,
                    "the glob re-export `{}` is not read",
                    data["source"]
                );
                let target = &data["id"];
                assert!(
                    !target.is_null(),
                    "the re-export `{}` names an item of another crate",
                    data["source"]
                );
                (
                    doc.item(target),
                    data["name"].as_str().expect("a re-export has a name"),
                )
            } else {
                (item, name(item))
            };
            if !Rustdoc::is_public(item) {
                continue;
            }
            let (target_kind, _) = inner(target);
            if target_kind == "impl" {
                continue;
            }
            let path = format!("{prefix}{name}");
            self.insert(path.clone(), "item");
            match target_kind {
                "module" => self.module(doc, &target["id"], &format!("{path}::")),
                "struct" | "enum" | "trait" | "type_alias" => {
                    self.types.insert(id_of(&target["id"]), path);
                }
                _ => {}
            }
        }
    }

    /// The fields, variants, trait items, inherent methods and associated constants of a type.
    fn members(&mut self, doc: &Rustdoc, item: &Value, path: &str) {
        let (kind, data) = inner(item);
        match kind {
            "struct" => {
                let fields = &data["kind"];
                for id in ids(&fields["plain"]["fields"]) {
                    let field = doc.item(id);
                    if Rustdoc::is_public(field) {
                        self.insert(format!("{path}::{}", name(field)), "field");
                    }
                }
                for (i, id) in ids(&fields["tuple"]).iter().enumerate() {
                    if !id.is_null() && Rustdoc::is_public(doc.item(id)) {
                        self.insert(format!("{path}::{i}"), "field");
                    }
                }
            }
            "enum" => {
                let variants: Vec<&Value> =
                    ids(&data["variants"]).iter().map(|v| doc.item(v)).collect();
                let has_data = variants.iter().any(|v| inner(v).1["kind"] != "plain");
                if has_data || path == "Error" {
                    for variant in variants {
                        self.insert(format!("{path}::{}", name(variant)), "variant");
                    }
                }
            }
            "trait" => {
                for id in ids(&data["items"]) {
                    self.insert(format!("{path}::{}", name(doc.item(id))), "trait item");
                }
            }
            _ => {}
        }
        let mut names = BTreeSet::new();
        for id in ids(&data["impls"]) {
            let (_, block) = inner(doc.item(id));
            if !block["trait"].is_null()
                || block["is_synthetic"] == true
                || !block["blanket_impl"].is_null()
            {
                continue;
            }
            for id in ids(&block["items"]) {
                let member = doc.item(id);
                if Rustdoc::is_public(member) {
                    names.insert(name(member).to_string());
                }
            }
        }
        for member in names {
            self.insert(format!("{path}::{member}"), "member");
        }
    }

    /// A type as the row of a conversion writes it: a type of the crate by its public path,
    /// without generic arguments; a primitive, a generic parameter or an array as Rust writes it.
    fn written(&self, ty: &Value) -> String {
        let (kind, data) = ty
            .as_object()
            .and_then(|o| o.iter().next())
            .expect("a type is an object of one kind");
        match kind.as_str() {
            "primitive" | "generic" => data.as_str().expect("a name").to_string(),
            "array" => format!(
                "[{}; {}]",
                self.written(&data["type"]),
                data["len"].as_str().expect("the length of an array")
            ),
            "resolved_path" => self.types.get(&id_of(&data["id"])).map_or_else(
                || {
                    let path = data["path"].as_str().expect("a path");
                    path.rsplit("::").next().expect("a name").to_string()
                },
                Clone::clone,
            ),
            other => {
                panic!("a conversion of a type of the kind {other}, which this test does not write")
            }
        }
    }

    /// The `From`, `TryFrom` and `Neg` impls of the crate.
    fn conversions(&mut self, doc: &Rustdoc) {
        let mut found = Vec::new();
        for item in doc.index.values() {
            if item["crate_id"] != 0 {
                continue;
            }
            let (kind, block) = inner(item);
            if kind != "impl"
                || block["trait"].is_null()
                || block["is_synthetic"] == true
                || !block["blanket_impl"].is_null()
            {
                continue;
            }
            let trait_name = block["trait"]["path"]
                .as_str()
                .expect("the path of a trait")
                .rsplit("::")
                .next()
                .expect("a name");
            if !matches!(trait_name, "From" | "TryFrom" | "Neg") {
                continue;
            }
            let target = &block["for"];
            let local = target["resolved_path"]["id"].clone();
            let target = if local.is_null() {
                None
            } else {
                self.types.get(&id_of(&local)).cloned()
            }
            .unwrap_or_else(|| self.written(target));
            let path = if trait_name == "Neg" {
                format!("impl Neg for {target}")
            } else {
                let source = &block["trait"]["args"]["angle_bracketed"]["args"][0]["type"];
                format!("impl {trait_name}<{}> for {target}", self.written(source))
            };
            found.push(path);
        }
        // One row per conversion as written: the impls for several kinds of entries of a generic
        // type (`Neg` of `Matrix<i64, N>` and of `Matrix<Rational, N>`) share it.
        for path in found {
            self.items.insert(path, "impl");
        }
    }
}

/// The type whose row covers `path`: a type whose mark applies to both bindings, of which `path`
/// is a member, field or item, or the `Neg` impl.
fn covering<'a>(path: &str, rows: &'a BTreeMap<String, Row>) -> Option<&'a Row> {
    let owner = match path.strip_prefix("impl Neg for ") {
        Some(owner) => owner,
        None if path.starts_with("impl ") => return None,
        None => path.rsplit_once("::")?.0,
    };
    rows.get(owner).filter(|row| row.is_marked_for_both())
}

/// Every public item that gets a row has exactly one, and every row names a public item.
#[test]
#[ignore = "needs the JSON of rustdoc of the pinned nightly toolchain (see the documentation of this file)"]
fn every_public_item_has_its_row_and_every_row_an_item() {
    let rows = mapping().unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
    let doc = Rustdoc::load();
    let inventory = Inventory::of(&doc);
    assert!(
        inventory.items.len() > 100,
        "the crate has its public items"
    );
    let mut errors = Vec::new();
    for (path, kind) in &inventory.items {
        match (rows.contains_key(path), covering(path, &rows)) {
            (false, None) => errors.push(format!(
                "the public {kind} `{path}` has no row in crates/MAPPING.md"
            )),
            (true, Some(owner)) => errors.push(format!(
                "`{path}` has a row, but its type `{}` is marked and covers it",
                owner.rust
            )),
            _ => {}
        }
    }
    for path in rows.keys() {
        if !inventory.items.contains_key(path) {
            errors.push(format!(
                "the row `{path}` of crates/MAPPING.md names no public item of the crate"
            ));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

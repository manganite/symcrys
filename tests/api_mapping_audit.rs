//! The public API of the crate against its mapping to the bindings, `crates/MAPPING.md`, in both
//! directions: every public item that the head of the mapping gives a row ("How to read it") has
//! exactly one row, by its one public path as the column **Rust** writes it, and every row names
//! an item of the crate. Beside the rows: the note of the row of every public struct and enum
//! lists after `Traits:` exactly the standard traits of the head that the type implements (none
//! where its row has a mark for both bindings), with the exclusions of some from a binding;
//! `crates/members.txt`, which the tests of the bindings read, lists the members of the keys and
//! enumerations of the crate with their values and in their order (rules K and E of the mapping),
//! computed by calling the crate and held to the variants of the JSON; and no binding enables the
//! crate's feature `serde`, by the features that Cargo resolves for it.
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
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use common::markdown::Document;
use serde_json::Value;
use symcrys::CatalogueKey;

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

/// The standard traits that the head of the mapping names, in the order in which a note lists
/// them after `Traits:`; `PartialEq` is listed only where the type is not `Eq`.
const TRAITS: [&str; 9] = [
    "Display",
    "FromStr",
    "Error",
    "Eq",
    "PartialEq",
    "Hash",
    "Ord",
    "Default",
    "Neg",
];

/// The key whose variants carry data: its members are named by decision 5 of the mapping, from
/// the variants of the keys its variants hold.
const MAGNETIC_POINT_GROUP: &str = "magnetic_point_groups::MagneticPointGroup";

/// The list of the members of the keys and enumerations, which the tests of the bindings read.
const MEMBERS: &str = "crates/members.txt";

/// The variable of the environment that makes the test of the members write [`MEMBERS`].
const WRITE_MEMBERS: &str = "SYMCRYS_WRITE_MEMBERS";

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
    /// The standard traits the note lists after `Traits:`.
    traits: Vec<String>,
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

/// The exclusion of listed traits from bindings, written after the list in parentheses:
/// `(Python, TypeScript: no PartialEq — the reason)`. The bindings are named once each, and every
/// trait excluded is one of the list.
fn excluded_traits(exclusion: &str, names: &[String]) -> Result<(), String> {
    let form = "an exclusion is `(<bindings>: no <traits> — <reason>)`";
    let parsed = exclusion.strip_suffix(')').and_then(|e| {
        let (bindings, rest) = e.split_once(": no ")?;
        let (traits, reason) = rest.split_once(" — ")?;
        Some((bindings, traits, reason))
    });
    let Some((bindings, traits, reason)) = parsed else {
        return Err(format!("{form}: ({exclusion}"));
    };
    let bindings: Vec<&str> = bindings.split(", ").collect();
    let known = bindings.iter().all(|b| BINDINGS.contains(b))
        && bindings.iter().collect::<BTreeSet<_>>().len() == bindings.len();
    if !known || reason.trim().is_empty() || reason.contains(['(', ')']) {
        return Err(format!(
            "{form}, the bindings among {} once each, with a reason: ({exclusion}",
            BINDINGS.join(", ")
        ));
    }
    for name in traits.split(", ") {
        if !names.iter().any(|n| n == name) {
            return Err(format!(
                "the exclusion names `{name}`, which the list does not"
            ));
        }
    }
    Ok(())
}

/// The standard traits that a note lists at its end, after `Traits:`: traits of [`TRAITS`], each
/// once and in its order, `Eq` and `PartialEq` not both; an exclusion of some of them from
/// bindings may follow in parentheses ([`excluded_traits`]).
fn traits(note: &str) -> Result<Vec<String>, String> {
    let Some((_, list)) = note.split_once("Traits:") else {
        return Ok(Vec::new());
    };
    let Some(list) = list.trim_start().strip_suffix('.') else {
        return Err(format!(
            "the list after Traits: ends the note, with a full stop: {note}"
        ));
    };
    let (list, exclusion) = match list.split_once(" (") {
        Some((list, exclusion)) => (list, Some(exclusion)),
        None => (list, None),
    };
    if list.contains(['.', ':', '(', ')']) {
        return Err(format!(
            "the list after Traits: ends the note, with a full stop: {note}"
        ));
    }
    let names: Vec<String> = list.split(", ").map(str::to_string).collect();
    if let Some(exclusion) = exclusion {
        excluded_traits(exclusion, &names)?;
    }
    let mut last = None;
    for name in &names {
        let Some(i) = TRAITS.iter().position(|t| t == name) else {
            return Err(format!(
                "Traits: lists `{name}`, which is none of {}",
                TRAITS.join(", ")
            ));
        };
        if last.is_some_and(|l| l >= i) {
            return Err(format!(
                "Traits: lists each trait once, in the order {}",
                TRAITS.join(", ")
            ));
        }
        last = Some(i);
    }
    if names.iter().any(|n| n == "Eq") && names.iter().any(|n| n == "PartialEq") {
        return Err("Traits: lists `Eq`, which implies `PartialEq`, not both".to_string());
    }
    Ok(names)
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
            let (mark, traits) = match (mark(&note), traits(&note)) {
                (Ok(mark), Ok(traits)) => (mark, traits),
                (Err(e), _) | (_, Err(e)) => {
                    errors.push(format!("`{path}`: {e}"));
                    continue;
                }
            };
            let row = Row {
                rust: path.to_string(),
                cells: [python, typescript],
                mark,
                traits,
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

/// A type whose row has a mark for both bindings lists no traits: no binding has a counterpart
/// of them.
#[test]
fn a_type_marked_for_both_bindings_lists_no_traits() {
    let rows = mapping().unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
    let listing: Vec<&str> = rows
        .values()
        .filter(|row| row.is_marked_for_both() && !row.traits.is_empty())
        .map(|row| row.rust.as_str())
        .collect();
    assert!(
        listing.is_empty(),
        "marked for both bindings, yet with Traits: {}",
        listing.join(", ")
    );
}

/// Runs Cargo in the workspace and gives its standard output; a failure is the error with its
/// standard error.
fn cargo(args: &[&str]) -> Result<String, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = std::process::Command::new(cargo)
        .args(args)
        .current_dir(workspace())
        .output()
        .expect("Cargo runs");
    if output.status.success() {
        Ok(String::from_utf8(output.stdout).expect("Cargo writes UTF-8"))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

/// No binding enables the crate's optional feature `serde`: a binding converts into boundary
/// types of its own (`GUIDE.md` §5, "Bindings"; `crates/MAPPING.md`, "The rules applied"). Read
/// from the features that Cargo resolves for each binding alone, with all its features and for
/// every target (`cargo tree -e features -i symcrys`), so that a renamed, optional or inherited
/// dependency and a feature `symcrys?/serde` are seen as Cargo sees them.
#[test]
fn no_binding_enables_the_feature_serde_of_the_crate() {
    let metadata: Value = serde_json::from_str(
        &cargo(&["metadata", "--no-deps", "--format-version", "1", "--locked"])
            .unwrap_or_else(|e| panic!("cargo metadata: {e}")),
    )
    .expect("cargo metadata writes JSON");
    let crates = workspace().join("crates");
    let bindings: Vec<&str> = metadata["packages"]
        .as_array()
        .expect("the packages of the workspace")
        .iter()
        .filter(|p| {
            p["manifest_path"]
                .as_str()
                .is_some_and(|m| Path::new(m).starts_with(&crates))
        })
        .map(|p| p["name"].as_str().expect("the name of a package"))
        .collect();
    assert!(
        bindings.len() >= 2,
        "the bindings are members of the workspace"
    );
    let mut errors = Vec::new();
    for binding in bindings {
        let args = [
            "tree",
            "-p",
            binding,
            "--all-features",
            "--target",
            "all",
            "-e",
            "features",
            "-i",
            "symcrys",
            "--locked",
        ];
        match cargo(&args) {
            Ok(tree) if tree.contains("symcrys feature \"serde\"") => {
                errors.push(format!("{binding}:\n{tree}"));
            }
            Ok(_) => {}
            // The binding does not depend on the crate (yet).
            Err(e) if e.contains("did not match any packages") => {}
            Err(e) => panic!("cargo tree -p {binding}: {e}"),
        }
    }
    assert!(
        errors.is_empty(),
        "a binding enables the feature serde of the crate:\n{}",
        errors.join("\n")
    );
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

/// The kind of a public type of the crate (`struct`, `enum`, …) and its inner data.
fn type_of<'a>(doc: &'a Rustdoc, id: &str) -> (&'a str, &'a Value) {
    inner(doc.item(&Value::String(id.to_string())))
}

/// The standard traits of [`TRAITS`] that a type implements, in their order; `PartialEq` only
/// where the type is not `Eq`.
fn implemented_traits(doc: &Rustdoc, data: &Value) -> Vec<String> {
    let mut found = BTreeSet::new();
    for id in ids(&data["impls"]) {
        let (_, block) = inner(doc.item(id));
        if block["trait"].is_null()
            || block["is_synthetic"] == true
            || !block["blanket_impl"].is_null()
        {
            continue;
        }
        let name = block["trait"]["path"]
            .as_str()
            .expect("the path of a trait")
            .rsplit("::")
            .next()
            .expect("a name");
        found.insert(name.to_string());
    }
    if found.contains("Eq") {
        found.remove("PartialEq");
    }
    TRAITS
        .iter()
        .filter(|t| found.contains(**t))
        .map(ToString::to_string)
        .collect()
}

/// The note of the row of every public struct and enum lists, after `Traits:`, exactly the
/// standard traits of the head of the mapping that the type implements, unless its row has a mark
/// for both bindings; no other row lists traits.
#[test]
#[ignore = "needs the JSON of rustdoc of the pinned nightly toolchain (see the documentation of this file)"]
fn every_type_lists_its_standard_traits() {
    let rows = mapping().unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
    let doc = Rustdoc::load();
    let inventory = Inventory::of(&doc);
    let mut errors = Vec::new();
    let mut checked = BTreeSet::new();
    for (id, path) in &inventory.types {
        let (kind, data) = type_of(&doc, id);
        let Some(row) = rows.get(path) else { continue };
        if !matches!(kind, "struct" | "enum") {
            continue;
        }
        checked.insert(path.as_str());
        let expected = if row.is_marked_for_both() {
            Vec::new()
        } else {
            implemented_traits(&doc, data)
        };
        if row.traits != expected {
            errors.push(format!(
                "`{path}` lists Traits: {}; the crate gives it {}",
                display_list(&row.traits),
                display_list(&expected)
            ));
        }
    }
    assert!(checked.len() > 50, "the types of the crate are read");
    for row in rows.values() {
        if !row.traits.is_empty() && !checked.contains(row.rust.as_str()) {
            errors.push(format!(
                "`{}` lists traits but is no public struct or enum",
                row.rust
            ));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

fn display_list(traits: &[String]) -> String {
    if traits.is_empty() {
        "none".to_string()
    } else {
        traits.join(", ")
    }
}

/// The names of the variants of an enum, in the order of their declaration, and whether one of
/// them carries data.
fn variants<'a>(doc: &'a Rustdoc, data: &Value) -> (Vec<&'a str>, bool) {
    let variants: Vec<&Value> = ids(&data["variants"]).iter().map(|v| doc.item(v)).collect();
    let has_data = variants.iter().any(|v| inner(v).1["kind"] != "plain");
    (variants.into_iter().map(name).collect(), has_data)
}

/// The members of [`MAGNETIC_POINT_GROUP`] by decision 5 of the mapping: the name of the variant
/// of each crystal class for its white group, the same followed by `1P` for its grey group (the
/// symbol followed by `1'`), and the name of each black-and-white group.
fn magnetic_point_group_members(
    doc: &Rustdoc,
    inventory: &Inventory,
    data: &Value,
) -> Result<Vec<String>, String> {
    let shape: Vec<(String, Option<String>)> = ids(&data["variants"])
        .iter()
        .map(|v| {
            let variant = doc.item(v);
            let fields = ids(&inner(variant).1["kind"]["tuple"]);
            let held = match fields {
                [field] => inventory
                    .types
                    .get(&id_of(&inner(doc.item(field)).1["resolved_path"]["id"]))
                    .cloned(),
                _ => None,
            };
            (name(variant).to_string(), held)
        })
        .collect();
    let class = "crystal_classes::CrystalClass";
    let black_white = "magnetic_point_groups::BlackWhitePointGroup";
    let expected = [
        ("White", class),
        ("Grey", class),
        ("BlackWhite", black_white),
    ];
    let matches = shape.len() == expected.len()
        && shape
            .iter()
            .zip(expected)
            .all(|((v, held), (ev, eh))| v == ev && held.as_deref() == Some(eh));
    if !matches {
        return Err(format!(
            "decision 5 of the mapping names the members of `{MAGNETIC_POINT_GROUP}` by its \
             variants White({class}), Grey({class}) and BlackWhite({black_white}); the crate has \
             {shape:?}"
        ));
    }
    let names_of = |path: &str| -> Vec<String> {
        let (id, _) = inventory
            .types
            .iter()
            .find(|(_, p)| p.as_str() == path)
            .expect("the key is a public type");
        variants(doc, type_of(doc, id).1)
            .0
            .into_iter()
            .map(str::to_string)
            .collect()
    };
    let classes = names_of(class);
    Ok(classes
        .iter()
        .cloned()
        .chain(classes.iter().map(|c| format!("{c}1P")))
        .chain(names_of(black_white))
        .collect())
}

/// Where the order of the members of a type in [`MEMBERS`] comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Order {
    /// The order of the constant `ALL` of the type (rules K and E).
    All,
    /// The order of the declaration of the variants, for a type without `ALL`.
    Declaration,
}

/// The members of a key or enumeration as [`MEMBERS`] lists them: its path, where their order
/// comes from, whether their values are the text of `Display`, and each member's name and value.
struct Listed {
    path: &'static str,
    order: Order,
    shown: bool,
    members: Vec<(String, String)>,
}

fn listed(
    path: &'static str,
    order: Order,
    (shown, members): (bool, Vec<(String, String)>),
) -> Listed {
    Listed {
        path,
        order,
        shown,
        members,
    }
}

/// Members whose value is the text of `Display` (rules K and E).
fn shown<T: std::fmt::Debug + std::fmt::Display>(values: &[T]) -> (bool, Vec<(String, String)>) {
    (
        true,
        values
            .iter()
            .map(|v| (format!("{v:?}"), v.to_string()))
            .collect(),
    )
}

/// Members of a type without `Display`, whose value is the name of the variant (rule E).
fn named<T: std::fmt::Debug>(values: &[T]) -> (bool, Vec<(String, String)>) {
    (
        false,
        values
            .iter()
            .map(|v| (format!("{v:?}"), format!("{v:?}")))
            .collect(),
    )
}

/// The members of [`MAGNETIC_POINT_GROUP`] by decision 5 of the mapping, in the order of `ALL`:
/// the name of the variant of the crystal class for a white group, the same followed by `1P` for
/// a grey group (whose symbol is that of the class followed by `1'`), the name of the
/// black-and-white group for one; the value is the symbol.
fn magnetic_point_groups() -> Listed {
    use symcrys::magnetic_point_groups::MagneticPointGroup;
    let members = <MagneticPointGroup as CatalogueKey>::ALL
        .iter()
        .map(|group| {
            let name = match group {
                MagneticPointGroup::White(class) => format!("{class:?}"),
                MagneticPointGroup::Grey(class) => format!("{class:?}1P"),
                MagneticPointGroup::BlackWhite(group) => format!("{group:?}"),
            };
            (name, group.to_string())
        })
        .collect();
    Listed {
        path: MAGNETIC_POINT_GROUP,
        order: Order::All,
        shown: true,
        members,
    }
}

/// The keys and enumerations of [`MEMBERS`]: every enumeration without data whose row has no
/// mark for both bindings, and `MagneticPointGroup`, by path. The test with the JSON of rustdoc
/// holds this list to the crate.
#[allow(
    clippy::too_many_lines,
    reason = "one entry per enumeration of the crate"
)]
fn member_table() -> Vec<Listed> {
    vec![
        listed(
            "AffineOperationKind",
            Order::Declaration,
            named(&[
                symcrys::AffineOperationKind::Identity,
                symcrys::AffineOperationKind::Translation,
                symcrys::AffineOperationKind::Rotation,
                symcrys::AffineOperationKind::ScrewRotation,
                symcrys::AffineOperationKind::Inversion,
                symcrys::AffineOperationKind::Rotoinversion,
                symcrys::AffineOperationKind::Reflection,
                symcrys::AffineOperationKind::GlideReflection,
            ]),
        ),
        listed(
            "IntrinsicSymmetry",
            Order::All,
            shown(&symcrys::IntrinsicSymmetry::ALL),
        ),
        listed(
            "MagneticTensorProperty",
            Order::All,
            shown(&symcrys::MagneticTensorProperty::ALL),
        ),
        listed(
            "OperationKind",
            Order::Declaration,
            named(&[
                symcrys::OperationKind::Identity,
                symcrys::OperationKind::Inversion,
                symcrys::OperationKind::Rotation,
                symcrys::OperationKind::Rotoinversion,
                symcrys::OperationKind::Reflection,
            ]),
        ),
        listed(
            "Sense",
            Order::Declaration,
            named(&[symcrys::Sense::Plus, symcrys::Sense::Minus]),
        ),
        listed(
            "SymmetryElementKind",
            Order::Declaration,
            named(&[
                symcrys::SymmetryElementKind::Mirror,
                symcrys::SymmetryElementKind::Glide,
                symcrys::SymmetryElementKind::Rotation,
                symcrys::SymmetryElementKind::Screw,
                symcrys::SymmetryElementKind::Rotoinversion,
                symcrys::SymmetryElementKind::Centre,
            ]),
        ),
        listed(
            "TensorKind",
            Order::Declaration,
            shown(&[symcrys::TensorKind::Polar, symcrys::TensorKind::Axial]),
        ),
        listed(
            "TensorProperty",
            Order::All,
            shown(&symcrys::TensorProperty::ALL),
        ),
        listed("TensorRank", Order::All, named(&symcrys::TensorRank::ALL)),
        listed(
            "TimeParity",
            Order::Declaration,
            shown(&[symcrys::TimeParity::Even, symcrys::TimeParity::Odd]),
        ),
        listed(
            "VoigtFactor",
            Order::Declaration,
            named(&[symcrys::VoigtFactor::One, symcrys::VoigtFactor::Two]),
        ),
        listed(
            "crystal_classes::CrystalClass",
            Order::All,
            shown(<symcrys::crystal_classes::CrystalClass as CatalogueKey>::ALL),
        ),
        listed(
            "crystal_classes::CrystalFamily",
            Order::Declaration,
            named(&[
                symcrys::crystal_classes::CrystalFamily::Triclinic,
                symcrys::crystal_classes::CrystalFamily::Monoclinic,
                symcrys::crystal_classes::CrystalFamily::Orthorhombic,
                symcrys::crystal_classes::CrystalFamily::Tetragonal,
                symcrys::crystal_classes::CrystalFamily::Hexagonal,
                symcrys::crystal_classes::CrystalFamily::Cubic,
            ]),
        ),
        listed(
            "crystal_classes::CrystalFormType",
            Order::All,
            shown(symcrys::crystal_classes::CrystalFormType::ALL),
        ),
        listed(
            "crystal_classes::CrystalSystem",
            Order::Declaration,
            named(&[
                symcrys::crystal_classes::CrystalSystem::Triclinic,
                symcrys::crystal_classes::CrystalSystem::Monoclinic,
                symcrys::crystal_classes::CrystalSystem::Orthorhombic,
                symcrys::crystal_classes::CrystalSystem::Tetragonal,
                symcrys::crystal_classes::CrystalSystem::Trigonal,
                symcrys::crystal_classes::CrystalSystem::Hexagonal,
                symcrys::crystal_classes::CrystalSystem::Cubic,
            ]),
        ),
        listed(
            "crystal_classes::HhlCondition",
            Order::Declaration,
            shown(&[
                symcrys::crystal_classes::HhlCondition::HSmaller,
                symcrys::crystal_classes::HhlCondition::HLarger,
            ]),
        ),
        listed(
            "frieze_groups::FriezeGroup",
            Order::All,
            shown(<symcrys::frieze_groups::FriezeGroup as CatalogueKey>::ALL),
        ),
        listed(
            "lattices::AxialSystem",
            Order::Declaration,
            named(&[
                symcrys::lattices::AxialSystem::Hexagonal,
                symcrys::lattices::AxialSystem::Rhombohedral,
            ]),
        ),
        listed(
            "lattices::BodyCentredTetragonalCell",
            Order::Declaration,
            named(&[
                symcrys::lattices::BodyCentredTetragonalCell::Conventional,
                symcrys::lattices::BodyCentredTetragonalCell::F1,
                symcrys::lattices::BodyCentredTetragonalCell::F2,
                symcrys::lattices::BodyCentredTetragonalCell::Primitive,
            ]),
        ),
        listed(
            "lattices::BravaisLattice",
            Order::All,
            shown(&symcrys::lattices::BravaisLattice::ALL),
        ),
        listed(
            "lattices::CellAngle",
            Order::Declaration,
            shown(&[
                symcrys::lattices::CellAngle::Alpha,
                symcrys::lattices::CellAngle::Beta,
                symcrys::lattices::CellAngle::Gamma,
            ]),
        ),
        listed(
            "lattices::CellChoice",
            Order::Declaration,
            shown(&[
                symcrys::lattices::CellChoice::One,
                symcrys::lattices::CellChoice::Two,
                symcrys::lattices::CellChoice::Three,
            ]),
        ),
        listed(
            "lattices::CellParameter",
            Order::Declaration,
            shown(&[
                symcrys::lattices::CellParameter::A,
                symcrys::lattices::CellParameter::B,
                symcrys::lattices::CellParameter::C,
                symcrys::lattices::CellParameter::Alpha,
                symcrys::lattices::CellParameter::Beta,
                symcrys::lattices::CellParameter::Gamma,
            ]),
        ),
        listed(
            "lattices::CentredCubicCell",
            Order::Declaration,
            named(&[
                symcrys::lattices::CentredCubicCell::Conventional,
                symcrys::lattices::CentredCubicCell::Primitive,
            ]),
        ),
        listed(
            "lattices::HexagonalCell",
            Order::Declaration,
            named(&[
                symcrys::lattices::HexagonalCell::Conventional,
                symcrys::lattices::HexagonalCell::C1,
                symcrys::lattices::HexagonalCell::C2,
                symcrys::lattices::HexagonalCell::C3,
                symcrys::lattices::HexagonalCell::H1,
                symcrys::lattices::HexagonalCell::H2,
                symcrys::lattices::HexagonalCell::H3,
                symcrys::lattices::HexagonalCell::D1,
                symcrys::lattices::HexagonalCell::D2,
            ]),
        ),
        listed(
            "lattices::LatticeSystem",
            Order::All,
            named(&symcrys::lattices::LatticeSystem::ALL),
        ),
        listed(
            "lattices::OrthorhombicSetting",
            Order::All,
            shown(&symcrys::lattices::OrthorhombicSetting::ALL),
        ),
        listed(
            "lattices::PlaneBravaisLattice",
            Order::All,
            shown(&symcrys::lattices::PlaneBravaisLattice::ALL),
        ),
        listed(
            "lattices::PlaneLatticeSystem",
            Order::All,
            named(&symcrys::lattices::PlaneLatticeSystem::ALL),
        ),
        listed(
            "lattices::PrimitiveTetragonalCell",
            Order::Declaration,
            named(&[
                symcrys::lattices::PrimitiveTetragonalCell::Conventional,
                symcrys::lattices::PrimitiveTetragonalCell::C1,
                symcrys::lattices::PrimitiveTetragonalCell::C2,
            ]),
        ),
        listed(
            "lattices::RhombohedralSetting",
            Order::Declaration,
            shown(&[
                symcrys::lattices::RhombohedralSetting::Obverse,
                symcrys::lattices::RhombohedralSetting::Reverse,
            ]),
        ),
        listed(
            "lattices::TripleHexagonalCell",
            Order::Declaration,
            named(&[
                symcrys::lattices::TripleHexagonalCell::R1,
                symcrys::lattices::TripleHexagonalCell::R2,
                symcrys::lattices::TripleHexagonalCell::R3,
            ]),
        ),
        listed(
            "lattices::UniqueAxis",
            Order::Declaration,
            shown(&[
                symcrys::lattices::UniqueAxis::A,
                symcrys::lattices::UniqueAxis::B,
                symcrys::lattices::UniqueAxis::C,
            ]),
        ),
        listed(
            "line_groups::LineGroup",
            Order::All,
            shown(<symcrys::line_groups::LineGroup as CatalogueKey>::ALL),
        ),
        listed(
            "line_point_groups::LineCrystalFormType",
            Order::All,
            shown(symcrys::line_point_groups::LineCrystalFormType::ALL),
        ),
        listed(
            "line_point_groups::LinePointGroup",
            Order::All,
            shown(<symcrys::line_point_groups::LinePointGroup as CatalogueKey>::ALL),
        ),
        listed(
            "magnetic_point_groups::BlackWhitePointGroup",
            Order::All,
            shown(<symcrys::magnetic_point_groups::BlackWhitePointGroup as CatalogueKey>::ALL),
        ),
        magnetic_point_groups(),
        listed(
            "plane_groups::PlaneGroup",
            Order::All,
            shown(<symcrys::plane_groups::PlaneGroup as CatalogueKey>::ALL),
        ),
        listed(
            "plane_point_groups::PlaneCrystalFamily",
            Order::Declaration,
            named(&[
                symcrys::plane_point_groups::PlaneCrystalFamily::Oblique,
                symcrys::plane_point_groups::PlaneCrystalFamily::Rectangular,
                symcrys::plane_point_groups::PlaneCrystalFamily::Square,
                symcrys::plane_point_groups::PlaneCrystalFamily::Hexagonal,
            ]),
        ),
        listed(
            "plane_point_groups::PlaneCrystalFormType",
            Order::All,
            shown(symcrys::plane_point_groups::PlaneCrystalFormType::ALL),
        ),
        listed(
            "plane_point_groups::PlaneCrystalSystem",
            Order::Declaration,
            named(&[
                symcrys::plane_point_groups::PlaneCrystalSystem::Oblique,
                symcrys::plane_point_groups::PlaneCrystalSystem::Rectangular,
                symcrys::plane_point_groups::PlaneCrystalSystem::Square,
                symcrys::plane_point_groups::PlaneCrystalSystem::Hexagonal,
            ]),
        ),
        listed(
            "plane_point_groups::PlanePointGroup",
            Order::All,
            shown(<symcrys::plane_point_groups::PlanePointGroup as CatalogueKey>::ALL),
        ),
    ]
}

/// The text of [`MEMBERS`]: a head, then one line per member, `path`, name and value separated by
/// tabs, the types in the order of their paths and the members of each in their order.
fn members_text() -> String {
    let mut text = String::from(
        "# The members of the keys and enumerations of the crate (crates/MAPPING.md, rules K and \
         E): for\n# each enumeration without data, and for `MagneticPointGroup` by decision 5, \
         one line per member\n# with the path of the type, the name and the value of the member \
         (the text of `Display`\n# where the type has it, else the name), separated by tabs, in \
         the order of `ALL` where the\n# type has it, else of the variants. The tests of the \
         bindings read this file;\n# tests/api_mapping_audit.rs holds it to the crate and writes \
         it with SYMCRYS_WRITE_MEMBERS=1.\n",
    );
    for listed in member_table() {
        for (name, value) in &listed.members {
            writeln!(text, "{}\t{name}\t{value}", listed.path).expect("a String takes text");
        }
    }
    text
}

/// [`MEMBERS`] lists the members of the keys and enumerations of the crate, with their values, in
/// their order (`crates/MAPPING.md`, rules K and E); the tests of the bindings hold their
/// counterparts to it. With the variable [`WRITE_MEMBERS`] set, the test writes the file.
#[test]
fn the_members_of_keys_and_enumerations_are_listed() {
    let table = member_table();
    let paths: Vec<&str> = table.iter().map(|l| l.path).collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        paths, sorted,
        "the table lists each type once, in the order of the paths"
    );
    assert!(
        table.iter().all(|l| l
            .members
            .iter()
            .all(|(n, v)| !n.contains(['\t', '\n']) && !v.contains(['\t', '\n']))),
        "no name or value holds a tab or a line break"
    );
    let expected = members_text();
    let path = workspace().join(MEMBERS);
    if std::env::var_os(WRITE_MEMBERS).is_some() {
        fs::write(&path, &expected).expect("crates/members.txt is writable");
        return;
    }
    let found = fs::read_to_string(&path).unwrap_or_default();
    let found_lines: BTreeSet<&str> = found.lines().collect();
    let expected_lines: BTreeSet<&str> = expected.lines().collect();
    let mut errors: Vec<String> = expected_lines
        .difference(&found_lines)
        .map(|l| format!("missing: {l}"))
        .chain(
            found_lines
                .difference(&expected_lines)
                .map(|l| format!("not of the crate: {l}")),
        )
        .collect();
    if errors.is_empty() && found != expected {
        errors.push("the lines are in the order of the types and of their members".to_string());
    }
    assert!(
        errors.is_empty(),
        "{MEMBERS} is not that of the crate; write it with {WRITE_MEMBERS}=1 and this test:\n{}",
        errors.join("\n")
    );
}

/// The table of the members covers every enumeration without data whose row has no mark for both
/// bindings, and `MagneticPointGroup`: with the names of the variants (in the order of their
/// declaration where the type has no `ALL`), the names of decision 5 for `MagneticPointGroup`, and
/// values from `Display` exactly where the type implements it.
#[test]
#[ignore = "needs the JSON of rustdoc of the pinned nightly toolchain (see the documentation of this file)"]
fn the_list_of_members_covers_every_enumeration() {
    let rows = mapping().unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
    let doc = Rustdoc::load();
    let inventory = Inventory::of(&doc);
    let table: BTreeMap<&str, Listed> = member_table().into_iter().map(|l| (l.path, l)).collect();
    let mut errors = Vec::new();
    let mut covered = BTreeSet::new();
    for (id, path) in &inventory.types {
        let (kind, data) = type_of(&doc, id);
        if kind != "enum" || rows.get(path).is_none_or(Row::is_marked_for_both) {
            continue;
        }
        let (declared, has_data) = variants(&doc, data);
        let names: Vec<String> = if path == MAGNETIC_POINT_GROUP {
            match magnetic_point_group_members(&doc, &inventory, data) {
                Ok(names) => names,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            }
        } else if has_data {
            continue;
        } else {
            declared.into_iter().map(str::to_string).collect()
        };
        covered.insert(path.as_str());
        let Some(listed) = table.get(path.as_str()) else {
            errors.push(format!("`{path}` is missing from the table of members"));
            continue;
        };
        let listed_names: Vec<String> = listed.members.iter().map(|(n, _)| n.clone()).collect();
        let same = if listed.order == Order::Declaration {
            listed_names == names
        } else {
            listed_names.iter().collect::<BTreeSet<_>>() == names.iter().collect::<BTreeSet<_>>()
                && listed_names.len() == names.len()
        };
        if !same {
            errors.push(format!(
                "`{path}`: the table lists {listed_names:?}, the crate declares {names:?}"
            ));
        }
        let shown = implemented_traits(&doc, data)
            .iter()
            .any(|t| t == "Display");
        if listed.shown != shown {
            errors.push(format!(
                "`{path}`: the values of the table are {}, but the type {} `Display`",
                if listed.shown {
                    "its text"
                } else {
                    "its names"
                },
                if shown {
                    "implements"
                } else {
                    "does not implement"
                }
            ));
        }
    }
    for path in table.keys().filter(|p| !covered.contains(**p)) {
        errors.push(format!(
            "`{path}` in the table of members is no enumeration to list"
        ));
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

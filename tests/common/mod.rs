//! Readers of the shared test data: print transcriptions under `references/` and pins and fixtures
//! under `tests/pins/` of the repository, the layer that replays the API pins through the crate
//! (`compat`), the replay of the ITC baselines (`baseline`) and the comparison of results that the
//! replays share (`results`), and the comparison of computed tensor forms with printed ones
//! (`forms`). Each test binary uses part of them.

#![allow(dead_code)]

pub mod baseline;
pub mod birss;
pub mod cells;
pub mod compat;
pub mod coordinates;
pub mod forms;
pub mod frieze;
pub mod keys;
pub mod magnetic;
pub mod markdown;
pub mod pins;
pub mod plane;
pub mod plane_groups;
pub mod plane_point_groups;
pub mod point_positions;
pub mod results;
pub mod seitz;
pub mod symmetry_names;
pub mod systems;
pub mod triplets;

use std::path::{Path, PathBuf};

/// The ratio V/(abc) of the volume of a cell to the product of its edge lengths, from its angles
/// in degrees: √(1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ), 0 where the radicand is not
/// positive. Tests choose cells by it, far from the bound of a
/// degenerate cell.
pub fn volume_ratio(alpha: f64, beta: f64, gamma: f64) -> f64 {
    let [ca, cb, cg] = [alpha, beta, gamma].map(|x| x.to_radians().cos());
    let radicand = 1.0 - ca * ca - cb * cb - cg * cg + 2.0 * ca * cb * cg;
    radicand.max(0.0).sqrt()
}

/// The root of the repository, which holds `references/` and `tests/pins/`.
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text of a file given relative to the repository root.
pub fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A number that a source prints beside a table, in its title, its caption or its text, by what
/// it counts: the row `count` of the section "Numbers printed …" of the transcription `file`, a
/// table of count, number and the words it is printed in, which hold the number.
pub fn printed_number(file: &str, count: &str) -> usize {
    let doc = markdown::Document::parse(&read(file));
    let section = doc
        .sections()
        .into_iter()
        .find(|s| s.heading.starts_with("Numbers printed"))
        .unwrap_or_else(|| panic!("{file}: no section of printed numbers"));
    let table = section.tables().unwrap().remove(0);
    assert_eq!(table.header, ["Count", "Number", "As printed"], "{file}");
    let mut rows = table.rows.iter().filter(|r| r[0] == count);
    let row = rows
        .next()
        .unwrap_or_else(|| panic!("{file}: no number of {count}"));
    assert!(rows.next().is_none(), "{file}: two numbers of {count}");
    assert!(
        row[2].contains(&row[1]),
        "{count}: the number is in the words"
    );
    row[1].parse().unwrap()
}

/// The files of a directory of the repository, recursively, relative to the repository root and
/// sorted, whose names end with `suffix`.
pub fn files(relative_dir: &str, suffix: &str) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, suffix: &str, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("directory is readable") {
            let path = entry.expect("entry is readable").path();
            if path.is_dir() {
                walk(&path, root, suffix, out);
            } else if path.to_string_lossy().ends_with(suffix) {
                let relative = path.strip_prefix(root).expect("path is under the root");
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let root = repo_root();
    let mut out = Vec::new();
    walk(&root.join(relative_dir), &root, suffix, &mut out);
    out.sort();
    out
}

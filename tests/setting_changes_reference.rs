//! The change of a setting from the standard setting of its group (`Setting::change_from_standard`)
//! against the changes that ITA prints between the settings,
//! `references/itc/vol-a-2016-table-1.5.1.1.md` (ITA 2016 Table 1.5.1.1, pp. 77–80), as
//! `docs/process/conventions.md`, "Settings", names them: unique axis b → unique axis c and b → a
//! (rows 4 and 5), the orientations of an orthorhombic setting (rows 9 to 13, against the arrow), a
//! tetragonal setting turned by 45° in the cell C₁ (row 14), a trigonal or hexagonal setting turned
//! by 30° in the triple hexagonal cell H₁ (row 25, for the plane its block of a and b, c being
//! invariant) and rhombohedral axes, obverse (row 16, against the arrow).
//!
//! A setting with several candidates, an orthorhombic black-and-white group, has the first in the
//! order of the table that carries the standard setting onto it. The setting `11m` of the plane
//! point group `m`, which no print relates to `m`, is checked by the rule of the crate
//! (`setting_changes_audit.rs`).

mod common;

use common::cells::{CellChange, matrix};
use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, CoordinateChange, Matrix, Rational};

/// The rows of the transcription.
fn table() -> Vec<CellChange> {
    common::cells::cell_changes()
}

/// The change of row `number` of the table: its P along the arrow, its Q against it.
fn printed(t: &[CellChange], number: &str, along: bool) -> CoordinateChange<3> {
    let number: usize = number.parse().unwrap();
    let row = t
        .iter()
        .find(|r| r.number == number)
        .expect("a printed row");
    CoordinateChange::from_linear(matrix(if along { &row.p } else { &row.q })).unwrap()
}

/// Whether `a` and `b` hold the same elements, each once.
fn same_set<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x))
}

/// For each setting of the point groups of space of the family `$key` besides the standard: the
/// change given is the first of the printed changes that `docs/process/conventions.md` names for
/// its kind that carries the operations of the standard setting onto those of the setting. The
/// number of settings checked.
macro_rules! settings_of_space {
    ($key:ty, $t:expr) => {{
        let t: &[CellChange] = $t;
        let mut checked = 0;
        for &key in <$key>::ALL {
            let standard = key.standard_setting();
            let onto = |change: &CoordinateChange<3>| {
                standard
                    .operations()
                    .iter()
                    .map(|op| op.transformed(change))
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap()
            };
            for &setting in key.settings().iter().filter(|s| !s.is_standard()) {
                let candidates: Vec<CoordinateChange<3>> =
                    match (setting.unique_axis(), setting.axes(), key.crystal_system()) {
                        (Some(UniqueAxis::C), _, _) => vec![printed(t, "4", true)],
                        (Some(UniqueAxis::A), _, _) => vec![printed(t, "5", true)],
                        (_, Some(AxialSystem::Rhombohedral), _) => vec![printed(t, "16", false)],
                        (_, Some(AxialSystem::Hexagonal), _) => vec![printed(t, "25", true)],
                        (_, _, CrystalSystem::Tetragonal) => vec![printed(t, "14", true)],
                        (_, _, CrystalSystem::Orthorhombic) => ["9", "10", "11", "12", "13"]
                            .iter()
                            .map(|n| printed(t, n, false))
                            .collect(),
                        other => panic!("{setting}: no printed change for {other:?}"),
                    };
                let print = candidates
                    .into_iter()
                    .find(|p| same_set(&onto(p), setting.operations()))
                    .unwrap_or_else(|| panic!("{setting}: no printed change carries the standard"));
                assert_eq!(setting.change_from_standard(), &print, "{setting}");
                checked += 1;
            }
        }
        checked
    }};
}

#[test]
fn the_change_of_a_setting_of_a_crystal_class_is_the_printed_one() {
    // 18 settings besides the standard settings (docs/process/conventions.md, "Settings").
    assert_eq!(settings_of_space!(CrystalClass, &table()), 18);
}

#[test]
fn the_change_of_a_setting_of_a_magnetic_point_group_is_the_printed_one() {
    let further: usize = MagneticPointGroup::ALL
        .iter()
        .map(|g| g.settings().len() - 1)
        .sum();
    assert_eq!(settings_of_space!(MagneticPointGroup, &table()), further);
}

#[test]
fn the_change_of_the_plane_point_group_31m_is_the_printed_cell_h1_of_the_plane() {
    // Row 25, the block of a and b: c is invariant.
    let h = printed(&table(), "25", true);
    let m = h.linear_part();
    assert_eq!(m[(2, 2)], Rational::ONE);
    assert!((0..2).all(|i| m[(i, 2)] == Rational::ZERO && m[(2, i)] == Rational::ZERO));
    let block: Matrix<Rational, 2> =
        Matrix::new(std::array::from_fn(|i| std::array::from_fn(|j| m[(i, j)])));
    let print = CoordinateChange::from_linear(block).unwrap();
    let group = PlanePointGroup::_3M;
    let setting = group.setting(2).unwrap();
    assert_eq!(setting.symbol(), "31m");
    assert_eq!(setting.change_from_standard(), &print);
    let carried = group
        .standard_setting()
        .operations()
        .iter()
        .map(|op| op.transformed(&print))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(same_set(&carried, setting.operations()));
}

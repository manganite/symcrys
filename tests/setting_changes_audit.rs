//! The change of every setting of every family from the standard setting of its group
//! (`Setting::change_from_standard`): it is the identity for the standard setting, it carries the
//! operations of the standard setting onto those of the setting, and it is the change that the
//! identification of the operations of the setting gives, a case of its own by the convention of
//! `docs/process/conventions.md`, "Groups of a list of operations". Next to that case, the
//! operations of a setting in another basis of their lattice are those of no setting, or of
//! another setting whose change they get, and otherwise take the smallest cell of the standard
//! setting. The frieze groups, which the crate does not identify from operations, have one setting
//! each, whose change is the identity.

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{
    AffineGroup, AffineOp, CatalogueKey, CoordinateChange, Matrix, NonMagnetic, Rational, Vector,
};

/// Whether `a` and `b` hold the same elements, each once.
fn same_set<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x))
}

/// For every setting of the point groups of the family `$key`: the change is the identity for the
/// standard setting and carries the standard setting onto the setting; the point group of the
/// site symmetry of the origin, whose operations are those of the setting, has the setting and
/// its change, with the correspondence onto the standard setting. The number of settings checked.
macro_rules! point_groups {
    ($key:ty, $n:literal) => {{
        let mut checked = 0;
        for &key in <$key>::ALL {
            let standard = key.standard_setting();
            for &setting in key.settings() {
                let change = setting.change_from_standard();
                let carried = standard
                    .operations()
                    .iter()
                    .map(|op| op.transformed(change))
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap();
                assert!(same_set(&carried, setting.operations()), "{setting}");
                assert_eq!(
                    setting.is_standard(),
                    *change == CoordinateChange::identity(),
                    "{setting}"
                );
                let site = setting
                    .site_symmetry(Vector::<Rational, $n>::zero())
                    .unwrap();
                let found = site.point_group().unwrap();
                assert_eq!(found.key(), key, "{setting}");
                assert_eq!(found.setting(), Some(setting), "{setting}");
                assert_eq!(found.change_from_standard(), change, "{setting}");
                for (op, &j) in site.group.iter().zip(found.correspondence()) {
                    assert_eq!(carried[j], *op, "{setting}");
                }
                checked += 1;
            }
        }
        checked
    }};
}

/// [`point_groups!`], and for a family without time reversal also the point group of the
/// operations as a caller's group in the basis of a lattice (`AffineGroup::point_group`): of the
/// operations of each setting its change; of the operations of each setting in the bases
/// `$bases`, the change of the setting whose operations they are, or else, where they are those
/// of no setting, the smallest cell of the standard setting, whose inverse is an integer matrix of
/// positive determinant. The number of settings checked, and the number of cases next to them
/// that take the smallest cell.
macro_rules! plain_point_groups {
    ($key:ty, $n:literal, $bases:expr) => {{
        let bases: &[Matrix<i64, $n>] = $bases;
        let as_caller = |ops: &[symcrys::PointOp<$n>]| {
            let affine = ops
                .iter()
                .map(|op| AffineOp::new(*op.linear_part(), Vector::zero(), NonMagnetic))
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            AffineGroup::new(&affine).unwrap().point_group().unwrap()
        };
        let mut smallest_cell = 0;
        for &key in <$key>::ALL {
            for &setting in key.settings() {
                let found = as_caller(setting.operations());
                assert_eq!(found.key(), key, "{setting}");
                assert_eq!(found.setting(), Some(setting), "{setting}");
                assert_eq!(
                    found.change_from_standard(),
                    setting.change_from_standard(),
                    "{setting}"
                );
                for basis in bases {
                    let change =
                        CoordinateChange::from_linear(basis.to_rational().unwrap()).unwrap();
                    let ops = setting
                        .operations()
                        .iter()
                        .map(|op| op.transformed(&change))
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap();
                    let found = as_caller(&ops);
                    assert_eq!(found.key(), key, "{setting} {basis:?}");
                    let own = key
                        .settings()
                        .iter()
                        .copied()
                        .find(|s| same_set(s.operations(), &ops));
                    assert_eq!(found.setting(), own, "{setting} {basis:?}");
                    if let Some(own) = own {
                        assert_eq!(
                            found.change_from_standard(),
                            own.change_from_standard(),
                            "{setting} {basis:?}"
                        );
                    } else {
                        let q = found.change_from_standard().inverse_linear_part();
                        assert!(q.to_integer().is_ok(), "{setting} {basis:?}: {q:?}");
                        assert!(q.det().unwrap() > Rational::ZERO, "{setting} {basis:?}");
                        smallest_cell += 1;
                    }
                }
            }
        }
        (point_groups!($key, $n), smallest_cell)
    }};
}

/// For every setting of the groups with translations of the family `$key`: it is the standard
/// setting, and its change the identity; with `identified`, the change that the identification of
/// its operations as a group with a lattice of full rank gives. The number of settings checked.
macro_rules! groups_with_translations {
    ($key:ty) => {
        groups_with_translations!($key, |_setting, _change| {})
    };
    ($key:ty, identified) => {
        groups_with_translations!($key, |setting: symcrys::Setting<$key>, change| {
            let found = AffineGroup::new(setting.operations())
                .unwrap()
                .space_group()
                .unwrap();
            assert_eq!(found.key(), setting.key(), "{setting}");
            assert_eq!(found.setting(), Some(setting), "{setting}");
            assert_eq!(found.change_from_standard(), change, "{setting}");
        })
    };
    ($key:ty, $identified:expr) => {{
        let identified = $identified;
        let mut checked = 0;
        for &key in <$key>::ALL {
            for &setting in key.settings() {
                assert!(setting.is_standard(), "{setting}");
                let change = setting.change_from_standard();
                assert_eq!(*change, CoordinateChange::identity(), "{setting}");
                identified(setting, change);
                checked += 1;
            }
        }
        checked
    }};
}

/// The skewed bases (a, a + b, c) and (a, b, a + c) of space, and (a, a + b) of the plane.
const SPACE: [Matrix<i64, 3>; 2] = [
    Matrix::new([[1, 1, 0], [0, 1, 0], [0, 0, 1]]),
    Matrix::new([[1, 0, 1], [0, 1, 0], [0, 0, 1]]),
];

#[test]
fn the_change_of_a_setting_of_a_crystal_class_is_that_of_its_identification() {
    let (checked, smallest_cell) = plain_point_groups!(CrystalClass, 3, &SPACE);
    // The 32 classes have 50 settings (docs/process/conventions.md, "Settings"): 18 besides the
    // standard settings, two each of `2`, `m`, `2/m`, `mm2`, `32`, `3m` and `-3m`, one each of
    // `-42m`, `-6m2`, `3` and `-3`.
    assert_eq!(checked, 50);
    assert!(smallest_cell > 0);
}

#[test]
fn the_change_of_a_setting_of_a_magnetic_point_group_is_that_of_its_identification() {
    let checked = point_groups!(MagneticPointGroup, 3);
    assert_eq!(
        checked,
        MagneticPointGroup::ALL
            .iter()
            .map(|g| g.settings().len())
            .sum::<usize>()
    );
    assert!(checked > MagneticPointGroup::ALL.len());
}

#[test]
fn the_change_of_a_setting_of_a_plane_point_group_is_that_of_its_identification() {
    let skew = [Matrix::new([[1, 1], [0, 1]])];
    let (checked, smallest_cell) = plain_point_groups!(PlanePointGroup, 2, &skew);
    // The 10 plane point groups have 12 settings, `31m` and `11m` besides the standard settings.
    assert_eq!(checked, 12);
    assert!(smallest_cell > 0);
}

#[test]
fn the_setting_11m_is_m_in_the_basis_turned_by_a_quarter_turn() {
    // The rule of the crate (docs/process/conventions.md, "Settings"): a′ = b, b′ = −a.
    let setting = PlanePointGroup::M.setting(2).unwrap();
    assert_eq!(setting.symbol(), "11m");
    let quarter_turn = Matrix::new([[0, -1], [1, 0]]).to_rational().unwrap();
    assert_eq!(setting.change_from_standard().linear_part(), &quarter_turn);
}

#[test]
fn the_change_of_a_setting_of_a_point_group_of_one_dimension_is_that_of_its_identification() {
    let (checked, smallest_cell) = plain_point_groups!(LinePointGroup, 1, &[Matrix::new([[-1]])]);
    assert_eq!(checked, 2);
    // −x keeps the operations of every group of the line.
    assert_eq!(smallest_cell, 0);
}

#[test]
fn the_change_of_a_setting_of_a_group_with_translations_is_the_identity() {
    assert_eq!(groups_with_translations!(PlaneGroup, identified), 17);
    assert_eq!(groups_with_translations!(LineGroup, identified), 2);
    assert_eq!(groups_with_translations!(FriezeGroup), 7);
}

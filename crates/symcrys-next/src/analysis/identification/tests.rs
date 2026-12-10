use crate::catalogue::{CatalogueKey, PlaneGroup, PlanePointGroup};
use crate::error::{ConventionalDefect, Error};
use crate::group::AffineGroup;
use crate::lattice::CoordinateChange;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};

fn op(w: [[i64; 2]; 2], t: [(i64, i64); 2]) -> AffineOp<2> {
    AffineOp::new(
        Matrix::new(w),
        Vector::new(t.map(|(n, d)| Rational::new(n, d).unwrap())),
        NonMagnetic,
    )
    .unwrap()
}

#[test]
fn every_plane_group_of_the_catalogue_is_found_in_its_setting() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let found = AffineGroup::new(setting.operations())
            .unwrap()
            .space_group()
            .unwrap();
        assert_eq!(found.key(), group);
        assert_eq!(found.setting(), Some(setting));
        assert_eq!(*found.change(), CoordinateChange::identity());
        let order: Vec<usize> = (0..setting.operations().len()).collect();
        assert_eq!(found.correspondence(), &order[..], "{group:?}");
    }
}

#[test]
fn every_plane_point_group_of_the_catalogue_is_found_in_each_setting() {
    for &group in PlanePointGroup::ALL {
        for &setting in group.settings() {
            let ops: Vec<AffineOp<2>> = setting
                .operations()
                .iter()
                .map(|op| {
                    AffineOp::new(
                        *op.linear_part(),
                        Vector::new([Rational::ZERO; 2]),
                        NonMagnetic,
                    )
                    .unwrap()
                })
                .collect();
            let found = AffineGroup::new(&ops).unwrap().point_group();
            assert_eq!(found.key(), group);
            assert_eq!(found.setting(), Some(setting));
            let order: Vec<usize> = (0..ops.len()).collect();
            assert_eq!(found.correspondence(), Some(&order[..]));
        }
    }
}

#[test]
fn a_mirror_along_a_diagonal_is_m_in_another_basis_and_in_no_conventional_cell() {
    let ops = [op([[0, 1], [1, 0]], [(0, 1), (0, 1)])];
    let group = AffineGroup::new(&ops).unwrap();
    let point = group.point_group();
    assert_eq!(point.key(), PlanePointGroup::M);
    assert_eq!(point.setting(), None);
    assert_eq!(point.correspondence(), None);
    assert_eq!(
        group.space_group(),
        Err(Error::NotConventional(ConventionalDefect::LinearParts))
    );
}

#[test]
fn a_translation_besides_the_lattice_and_the_centring_is_named() {
    // p2 with the translation (1/2, 0): a supercell.
    let ops = [
        op([[-1, 0], [0, -1]], [(0, 1), (0, 1)]),
        op([[1, 0], [0, 1]], [(1, 2), (0, 1)]),
    ];
    let group = AffineGroup::new(&ops).unwrap();
    let Err(Error::NotConventional(ConventionalDefect::Translation { index })) =
        group.space_group()
    else {
        panic!("a supercell is no conventional cell");
    };
    assert_eq!(group.reduced_operations()[index], ops[1]);
    // The centring of a rectangular group is allowed, of an oblique one not.
    let centring = op([[1, 0], [0, 1]], [(1, 2), (1, 2)]);
    let cm = [op([[-1, 0], [0, 1]], [(0, 1), (0, 1)]), centring];
    assert_eq!(
        AffineGroup::new(&cm).unwrap().space_group().unwrap().key(),
        PlaneGroup::Cm
    );
    // Of an oblique group the centring itself is at fault, also before another translation.
    let centred_p2 = [
        op([[-1, 0], [0, -1]], [(0, 1), (0, 1)]),
        centring,
        op([[1, 0], [0, 1]], [(1, 2), (0, 1)]),
    ];
    let group = AffineGroup::new(&centred_p2).unwrap();
    let Err(Error::NotConventional(ConventionalDefect::Translation { index })) =
        group.space_group()
    else {
        panic!("a centred oblique group is in no conventional cell");
    };
    assert_eq!(group.reduced_operations()[index], centring);
    // A centred oblique group alone is refused too.
    let centred_p2 = [op([[-1, 0], [0, -1]], [(0, 1), (0, 1)]), centring];
    assert!(matches!(
        AffineGroup::new(&centred_p2).unwrap().space_group(),
        Err(Error::NotConventional(
            ConventionalDefect::Translation { .. }
        ))
    ));
}

#[test]
fn the_axes_of_a_rectangular_group_are_exchanged_by_a_quarter_turn() {
    // pg with its glide line along a: x+1/2,-y.
    let ops = [op([[1, 0], [0, -1]], [(1, 2), (0, 1)])];
    let found = AffineGroup::new(&ops).unwrap().space_group().unwrap();
    assert_eq!(found.key(), PlaneGroup::Pg);
    assert_eq!(found.setting(), None);
    let turn = Matrix::new([[0, -1], [1, 0]]).to_rational().unwrap();
    assert_eq!(found.change().linear_part(), &turn);
    let group = AffineGroup::new(&ops).unwrap();
    let setting = PlaneGroup::Pg.default_setting();
    for (i, &j) in found.correspondence().iter().enumerate() {
        let changed = setting.operations()[j].transformed(found.change()).unwrap();
        assert_eq!(
            changed.linear_part(),
            group.reduced_operations()[i].linear_part()
        );
        assert_eq!(
            changed.translation_part().fract(),
            *group.reduced_operations()[i].translation_part()
        );
    }
}

#[test]
fn the_type_follows_the_mirrors_and_glides_of_each_direction() {
    let i = [[1, 0], [0, 1]];
    let two = [[-1, 0], [0, -1]];
    let ma = [[-1, 0], [0, 1]];
    let mb = [[1, 0], [0, -1]];
    let zero = [(0, 1), (0, 1)];
    let half_x = [(1, 2), (0, 1)];
    let half_y = [(0, 1), (1, 2)];
    let both = [(1, 2), (1, 2)];
    let key = |ops: &[AffineOp<2>]| AffineGroup::new(ops).unwrap().space_group().unwrap().key();
    assert_eq!(key(&[op(ma, zero)]), PlaneGroup::Pm);
    assert_eq!(key(&[op(ma, half_y)]), PlaneGroup::Pg);
    assert_eq!(key(&[op(mb, half_y)]), PlaneGroup::Pm);
    assert_eq!(key(&[op(two, zero), op(ma, zero)]), PlaneGroup::P2mm);
    assert_eq!(key(&[op(two, zero), op(ma, half_x)]), PlaneGroup::P2mg);
    assert_eq!(key(&[op(two, zero), op(mb, half_y)]), PlaneGroup::P2mg);
    assert_eq!(key(&[op(two, zero), op(ma, both)]), PlaneGroup::P2gg);
    assert_eq!(
        key(&[op(two, zero), op(ma, zero), op(i, both)]),
        PlaneGroup::C2mm
    );
}

/// Whether the change (P, p) carries the operations `ops` onto the group modulo ℤᴺ.
fn carries<const N: usize>(
    group: &AffineGroup<N>,
    ops: &[AffineOp<N>],
    linear: Matrix<i64, N>,
    p: Vector<Rational, N>,
) -> bool {
    let change = CoordinateChange::new(linear.to_rational().unwrap(), p).unwrap();
    ops.iter().all(|op| {
        let changed = op.transformed(&change).unwrap();
        group.reduced_operations().iter().any(|e| {
            e.linear_part() == changed.linear_part()
                && *e.translation_part() == changed.translation_part().fract()
        })
    })
}

/// The points of the grid of 1/24 in [0, 1)ᴺ, in the order of their coordinates.
fn grid<const N: usize>() -> impl Iterator<Item = Vector<Rational, N>> {
    let count = 24_usize.pow(u32::try_from(N).unwrap());
    (0..count).map(|k| {
        let mut digits = k;
        let mut p = [Rational::ZERO; N];
        for c in p.iter_mut().rev() {
            *c = Rational::new(i64::try_from(digits % 24).unwrap(), 24).unwrap();
            digits /= 24;
        }
        Vector::new(p)
    })
}

/// Every group of a family with the lattice ℤᴺ, its origin moved by each shift of `shifts` in
/// each coordinate, is found with the least origin on the grid of 1/24 that the basis found
/// admits: the valid origins of a change by a shift of denominator at most 12 lie on it, the
/// continuous ones of p1 and of the mirror groups included at the coordinate 0.
fn check_least_origins<K, const N: usize>(keys: &[K]) -> usize
where
    K: crate::catalogue::AffineGroupKey<Operation = AffineOp<N>> + std::fmt::Debug,
    NonMagnetic: crate::catalogue::affine_group::family::SpaceGroups<N, Key = K>,
{
    let shifts = [(1, 12), (5, 12), (3, 4), (2, 3)];
    let combinations = shifts.len().pow(u32::try_from(N).unwrap());
    let mut checked = 0;
    for &key in keys {
        let setting = K::settings_of(key)[0];
        for k in 0..combinations {
            let mut digits = k;
            let mut p0 = [Rational::ZERO; N];
            for c in &mut p0 {
                let (a, b) = shifts[digits % shifts.len()];
                *c = Rational::new(a, b).unwrap();
                digits /= shifts.len();
            }
            let change = CoordinateChange::new(Matrix::identity(), Vector::new(p0)).unwrap();
            let ops: Vec<AffineOp<N>> = setting
                .operations()
                .iter()
                .map(|o| o.transformed(&change).unwrap())
                .collect();
            let group = AffineGroup::new(&ops).unwrap();
            let found = group.space_group().unwrap();
            assert_eq!(found.key(), key);
            let linear = found.change().linear_part().to_integer().unwrap();
            assert_eq!(linear, Matrix::identity(), "{key:?} {p0:?}");
            let least = grid::<N>()
                .find(|&p| carries(&group, setting.operations(), linear, p))
                .expect("the shift made is on the grid");
            assert_eq!(found.change().origin_shift(), &least, "{key:?} {p0:?}");
            for (i, &j) in found.correspondence().iter().enumerate() {
                let changed = setting.operations()[j].transformed(found.change()).unwrap();
                assert_eq!(
                    changed.linear_part(),
                    group.reduced_operations()[i].linear_part()
                );
                assert_eq!(
                    changed.translation_part().fract(),
                    *group.reduced_operations()[i].translation_part()
                );
            }
            checked += 1;
        }
    }
    checked
}

#[test]
fn the_origin_found_is_the_least_of_those_the_basis_admits_in_one_and_two_dimensions() {
    use crate::catalogue::LineGroup;
    assert_eq!(check_least_origins(LineGroup::ALL), 2 * 4);
    assert_eq!(check_least_origins(PlaneGroup::ALL), 17 * 16);
}

/// The matrices of determinant 1 with entries from {−1, 0, 1} in the plane, the identity first,
/// then the others in reading order (−1 < 0 < 1).
fn plane_bases() -> Vec<[[i64; 2]; 2]> {
    let mut bases = vec![[[1, 0], [0, 1]]];
    for a in -1..=1 {
        for b in -1..=1 {
            for c in -1..=1 {
                for d in -1..=1 {
                    if a * d - b * c == 1 && [[a, b], [c, d]] != [[1, 0], [0, 1]] {
                        bases.push([[a, b], [c, d]]);
                    }
                }
            }
        }
    }
    bases
}

#[test]
fn a_plane_group_in_another_basis_is_found_by_the_first_basis_and_least_origin_that_carry_it() {
    // Each plane group in the bases (a, b), (−a, −a − b), (a, a + b), (a + b, b), (b, −a),
    // (a − b, a) and (2a + b, a + b), the columns of the matrices, its origin moved: by the grid
    // of 1/24 the first basis in order that admits an origin, and its least origin; the group is
    // found with these, or refused where none admits one.
    let r = |n, d| Rational::new(n, d).unwrap();
    let made_bases = [
        [[1, 0], [0, 1]],
        [[-1, -1], [0, -1]],
        [[1, 1], [0, 1]],
        [[1, 0], [1, 1]],
        [[0, -1], [1, 0]],
        [[1, 1], [-1, 0]],
        [[2, 1], [1, 1]],
    ];
    let bases = plane_bases();
    let mut found_by = std::collections::BTreeSet::new();
    let mut refused = 0;
    for &key in PlaneGroup::ALL {
        let setting = key.default_setting();
        for made in made_bases {
            let change = CoordinateChange::new(
                Matrix::new(made).to_rational().unwrap(),
                Vector::new([r(5, 12), r(1, 3)]),
            )
            .unwrap();
            let ops: Vec<AffineOp<2>> = setting
                .operations()
                .iter()
                .map(|o| o.transformed(&change).unwrap())
                .collect();
            let group = AffineGroup::new(&ops).unwrap();
            let expected = bases.iter().find_map(|&basis| {
                let basis = Matrix::new(basis);
                grid::<2>()
                    .find(|&p| carries(&group, setting.operations(), basis, p))
                    .map(|p| (basis, p))
            });
            match (group.space_group(), expected) {
                (Ok(found), Some((basis, p))) => {
                    assert_eq!(found.key(), key);
                    let linear = found.change().linear_part().to_integer().unwrap();
                    assert_eq!(linear, basis, "{key:?} {made:?}");
                    assert_eq!(found.change().origin_shift(), &p, "{key:?} {made:?}");
                    found_by.insert(<[[i64; 2]; 2]>::from(basis));
                }
                (Err(Error::NotConventional(_)), None) => refused += 1,
                (result, expected) => panic!("{key:?} {made:?}: {result:?}, {expected:?}"),
            }
        }
    }
    // cm in the basis (−a, −a − b) is found by that basis, with its centring (0, 1/2).
    let cm = PlaneGroup::Cm.default_setting();
    let sheared = [[-1, -1], [0, -1]];
    let change =
        CoordinateChange::new(Matrix::new(sheared).to_rational().unwrap(), Vector::zero()).unwrap();
    let ops: Vec<AffineOp<2>> = cm
        .operations()
        .iter()
        .map(|o| o.transformed(&change).unwrap())
        .collect();
    let group = AffineGroup::new(&ops).unwrap();
    assert!(
        group
            .reduced_operations()
            .contains(&op([[1, 0], [0, 1]], [(0, 1), (1, 2)]))
    );
    let found = group.space_group().unwrap();
    assert_eq!(found.key(), PlaneGroup::Cm);
    assert_eq!(found.change(), &change);
    assert!(found_by.len() > 2, "{found_by:?}");
    assert!(refused > 0);
}

#[test]
fn every_line_group_is_found_in_its_setting_and_a_shift_of_pm_by_its_least_origin() {
    use crate::catalogue::LineGroup;
    for &group in LineGroup::ALL {
        let setting = group.default_setting();
        let found = AffineGroup::new(setting.operations())
            .unwrap()
            .space_group()
            .unwrap();
        assert_eq!(found.key(), group);
        assert_eq!(found.setting(), Some(setting));
        assert_eq!(*found.change(), CoordinateChange::identity());
    }
    // The reflection −x + 3/5 of pm: the change carries (−x, 0) onto it where −2p ≡ 3/5 modulo
    // ℤ, so that p is 1/5 or 7/10, the least 1/5; the mirror points 3/10 and 4/5 move by it onto
    // the mirror points 1/2 and 0 of the setting.
    let reflection = AffineOp::new(
        Matrix::new([[-1]]),
        Vector::new([Rational::new(3, 5).unwrap()]),
        NonMagnetic,
    )
    .unwrap();
    let found = AffineGroup::new(&[reflection])
        .unwrap()
        .space_group()
        .unwrap();
    assert_eq!(found.key(), LineGroup::Pm);
    assert_eq!(found.setting(), None);
    assert_eq!(
        found.change().origin_shift(),
        &Vector::new([Rational::new(1, 5).unwrap()])
    );
    // A translation besides ℤ is in no conventional cell of a line.
    let half = AffineOp::new(
        Matrix::identity(),
        Vector::new([Rational::new(1, 2).unwrap()]),
        NonMagnetic,
    )
    .unwrap();
    let group = AffineGroup::new(&[reflection, half]).unwrap();
    let Err(Error::NotConventional(ConventionalDefect::Translation { index })) =
        group.space_group()
    else {
        panic!("a supercell of a line is no conventional cell");
    };
    assert_eq!(group.reduced_operations()[index], half);
}

/// The distinct linear parts of operations.
fn linear_of<const N: usize>(ops: &[AffineOp<N>]) -> Vec<Matrix<i64, N>> {
    let mut m: Vec<Matrix<i64, N>> = Vec::new();
    for op in ops {
        if !m.contains(op.linear_part()) {
            m.push(*op.linear_part());
        }
    }
    m
}

#[test]
fn the_change_onto_a_printed_space_group_is_found_with_its_least_origin() {
    use super::{carries_linear_parts, changes_of_basis};
    use crate::analysis::elements::fixed::tests::space_groups;
    // The general positions of Pnma, P4₂/mnm, P6₃/mmc and Ia3̄d moved to another origin, and
    // turned by a quarter turn about c and by the cyclic exchange of the axes.
    let r = |n, d| Rational::new(n, d).unwrap();
    let turns = [
        [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
        [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
        [[0, 0, 1], [1, 0, 0], [0, 1, 0]],
    ];
    let shifts = [[r(1, 8), r(1, 4), r(3, 8)], [r(5, 12), r(2, 3), r(1, 2)]];
    let mut checked = 0;
    let mut earlier_checked = 0;
    for printed in space_groups() {
        let own = linear_of(&printed.ops);
        for turn in turns {
            for shift in shifts {
                let made = CoordinateChange::new(
                    Matrix::new(turn).to_rational().unwrap(),
                    Vector::new(shift),
                )
                .unwrap();
                let ops: Vec<AffineOp<3>> = printed
                    .ops
                    .iter()
                    .map(|o| o.transformed(&made).unwrap())
                    .collect();
                let group = AffineGroup::new(&ops).unwrap();
                let linear = linear_of(group.reduced_operations());
                let pure: Vec<usize> = (0..group.reduced_operations().len())
                    .filter(|&i| {
                        let e = &group.reduced_operations()[i];
                        *e.linear_part() == Matrix::identity()
                            && *e.translation_part() != Vector::zero()
                    })
                    .collect();
                let changes = changes_of_basis::<3>();
                let found = changes
                    .iter()
                    .filter(|p| carries_linear_parts(&own, p, &linear))
                    .filter(|p| {
                        let carried = group
                            .centring_carried(&printed.centring, &p.0, &pure)
                            .unwrap();
                        carried.len() == printed.centring.len() && carried.iter().all(|&k| k)
                    })
                    .find_map(|p| group.carried(&printed.ops, &printed.ops, p).unwrap())
                    .unwrap_or_else(|| panic!("{} {turn:?} {shift:?}", printed.heading));
                let (change, correspondence) = found;
                let basis = change.linear_part().to_integer().unwrap();
                // The change found carries the printed operations onto the group, in the order of
                // its correspondence.
                for (i, &j) in correspondence.iter().enumerate() {
                    let changed = printed.ops[j].transformed(&change).unwrap();
                    assert_eq!(
                        changed.linear_part(),
                        group.reduced_operations()[i].linear_part()
                    );
                    assert_eq!(
                        changed.translation_part().fract(),
                        *group.reduced_operations()[i].translation_part()
                    );
                }
                // Its origin is the least on the grid that its basis admits, and no basis before
                // it whose conjugates of the printed linear parts are those of the group admits
                // one.
                let least = grid::<3>()
                    .find(|&p| carries(&group, &printed.ops, basis, p))
                    .expect("the shift made is on the grid");
                assert_eq!(
                    change.origin_shift(),
                    &least,
                    "{} {turn:?}",
                    printed.heading
                );
                for (earlier, inverse) in changes.iter().take_while(|(p, _)| *p != basis) {
                    let conjugates = own.iter().all(|w| {
                        let image = inverse
                            .checked_mul(w)
                            .unwrap()
                            .checked_mul(earlier)
                            .unwrap();
                        linear.contains(&image)
                    });
                    if conjugates {
                        assert!(
                            !grid::<3>().any(|p| carries(&group, &printed.ops, *earlier, p)),
                            "{} {turn:?} {earlier:?}",
                            printed.heading
                        );
                        earlier_checked += 1;
                    }
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 4 * 3 * 2);
    assert!(earlier_checked > 0);
}

#[test]
fn an_origin_of_a_large_denominator_is_found_where_other_candidates_do_not_fit() {
    // p2 generated by (−I, (1/d, 0)) and pm by (m, (1/d, 0)), d odd: the least origin is
    // ((d − 1)/2)/d, which fits, while the candidate (2d − 1)/(2d) does not for d > 2⁶².
    for d in [(1_i64 << 61) + 1, (1_i64 << 62) + 1, i64::MAX - 2] {
        for (key, w) in [
            (PlaneGroup::P2, [[-1, 0], [0, -1]]),
            (PlaneGroup::Pm, [[-1, 0], [0, 1]]),
        ] {
            let ops = [AffineOp::new(
                Matrix::new(w),
                Vector::new([Rational::new(1, d).unwrap(), Rational::ZERO]),
                NonMagnetic,
            )
            .unwrap()];
            let group = AffineGroup::new(&ops).unwrap();
            let found = group.space_group().unwrap();
            assert_eq!(found.key(), key);
            let least = Vector::new([Rational::new((d - 1) / 2, d).unwrap(), Rational::ZERO]);
            assert_eq!(
                Some(found.change().origin_shift()),
                Some(&least),
                "{key:?} {d}"
            );
            for (i, &j) in found.correspondence().iter().enumerate() {
                let changed = key.default_setting().operations()[j]
                    .transformed(found.change())
                    .unwrap();
                assert_eq!(
                    changed.translation_part().fract(),
                    *group.reduced_operations()[i].translation_part()
                );
            }
        }
    }
}

#[test]
fn the_point_group_of_a_centred_group_corresponds_to_the_operations_of_its_map() {
    // c2mm in the order x,y; -x,-y; -x,y; x,-y, then the same + (1/2, 1/2); its point group 2mm
    // has the four linear parts once.
    let setting = PlaneGroup::C2mm.default_setting();
    let group = AffineGroup::new(setting.operations()).unwrap();
    let map = group.point_group_map();
    let found = group.point_group();
    assert_eq!(found.key(), PlanePointGroup::_2Mm);
    assert_eq!(found.setting(), Some(setting.point_group()));
    let correspondence = found.correspondence().unwrap();
    assert_eq!(correspondence.len(), map.operations().len());
    let point = found.setting().unwrap().operations();
    for (element, &i) in group.reduced_operations().iter().zip(map.correspondence()) {
        assert_eq!(
            point[correspondence[i]].linear_part(),
            element.linear_part()
        );
    }
}

#[test]
fn the_point_group_of_a_list_in_another_order_corresponds_to_the_setting_through_its_map() {
    // p31m with its operations after the identity reversed: the map lists the linear parts in the
    // order of the list, so the correspondence into the setting of 31m is no identity.
    let setting = PlaneGroup::P31m.default_setting();
    let mut ops = setting.operations().to_vec();
    ops[1..].reverse();
    let group = AffineGroup::new(&ops).unwrap();
    let map = group.point_group_map();
    let found = group.point_group();
    assert_eq!(found.setting(), Some(setting.point_group()));
    let correspondence = found.correspondence().unwrap();
    let identity: Vec<usize> = (0..correspondence.len()).collect();
    assert_ne!(correspondence, &identity[..]);
    let point = found.setting().unwrap().operations();
    for (element, &i) in group.reduced_operations().iter().zip(map.correspondence()) {
        assert_eq!(
            point[correspondence[i]].linear_part(),
            element.linear_part()
        );
    }
}

/// The linear parts of every setting of a family, as operations without translations, give the
/// group and a setting with the same matrices, in one, two and three dimensions; turned into
/// another basis of the lattice they give the group.
fn check_family<K, const N: usize>(keys: &[K], other_basis: &Matrix<i64, N>) -> usize
where
    K: crate::catalogue::PointGroupKey<Operation = crate::op::PointOp<N>>,
    NonMagnetic: crate::catalogue::point_group::family::PointGroups<N, Key = K>,
{
    use crate::catalogue::Setting;
    let change = CoordinateChange::new(other_basis.to_rational().unwrap(), Vector::zero()).unwrap();
    let mut settings = 0;
    for &key in keys {
        for &setting in K::settings_of(key) {
            let ops: Vec<AffineOp<N>> = Setting::operations(setting)
                .iter()
                .map(|op| AffineOp::new(*op.linear_part(), Vector::zero(), NonMagnetic).unwrap())
                .collect();
            let found = AffineGroup::new(&ops).unwrap().point_group();
            assert_eq!(found.key(), key);
            let same = found.setting().unwrap();
            let matrices = |s: Setting<K>| {
                let mut m: Vec<_> = Setting::operations(s)
                    .iter()
                    .map(|op| *op.linear_part().rows())
                    .collect();
                m.sort_unstable();
                m
            };
            assert_eq!(matrices(same), matrices(setting), "{key:?}");
            assert!(same.index() <= setting.index());
            for (op, &j) in ops.iter().zip(found.correspondence().unwrap()) {
                assert_eq!(op.linear_part(), Setting::operations(same)[j].linear_part());
            }
            let turned: Vec<AffineOp<N>> = ops
                .iter()
                .map(|op| op.transformed(&change))
                .collect::<crate::error::Result<_>>()
                .unwrap();
            let found = AffineGroup::new(&turned).unwrap().point_group();
            assert_eq!(found.key(), key);
            settings += 1;
        }
    }
    settings
}

#[test]
fn every_point_group_of_every_dimension_is_found_in_each_setting_and_another_basis() {
    use crate::catalogue::{CrystalClass, LinePointGroup};
    assert_eq!(check_family(LinePointGroup::ALL, &Matrix::new([[-1]])), 2);
    let plane: usize = PlanePointGroup::ALL
        .iter()
        .map(|g| g.settings().len())
        .sum();
    assert_eq!(
        check_family(PlanePointGroup::ALL, &Matrix::new([[1, 1], [0, 1]])),
        plane
    );
    assert_eq!(
        check_family(
            CrystalClass::ALL,
            &Matrix::new([[1, 1, 0], [0, 1, 0], [0, 1, 1]])
        ),
        50
    );
}

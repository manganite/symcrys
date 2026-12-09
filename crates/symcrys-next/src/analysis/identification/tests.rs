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
            .plane_group()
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
        group.plane_group(),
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
        group.plane_group()
    else {
        panic!("a supercell is no conventional cell");
    };
    assert_eq!(group.reduced_operations()[index], ops[1]);
    // The centring of a rectangular group is allowed, of an oblique one not.
    let centring = op([[1, 0], [0, 1]], [(1, 2), (1, 2)]);
    let cm = [op([[-1, 0], [0, 1]], [(0, 1), (0, 1)]), centring];
    assert_eq!(
        AffineGroup::new(&cm).unwrap().plane_group().unwrap().key(),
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
        group.plane_group()
    else {
        panic!("a centred oblique group is in no conventional cell");
    };
    assert_eq!(group.reduced_operations()[index], centring);
    // A centred oblique group alone is refused too.
    let centred_p2 = [op([[-1, 0], [0, -1]], [(0, 1), (0, 1)]), centring];
    assert!(matches!(
        AffineGroup::new(&centred_p2).unwrap().plane_group(),
        Err(Error::NotConventional(
            ConventionalDefect::Translation { .. }
        ))
    ));
}

#[test]
fn the_axes_of_a_rectangular_group_are_exchanged_by_a_quarter_turn() {
    // pg with its glide line along a: x+1/2,-y.
    let ops = [op([[1, 0], [0, -1]], [(1, 2), (0, 1)])];
    let found = AffineGroup::new(&ops).unwrap().plane_group().unwrap();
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
    let key = |ops: &[AffineOp<2>]| AffineGroup::new(ops).unwrap().plane_group().unwrap().key();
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

/// Whether the change (P, p) carries the catalogue's operations onto the group.
fn carries(
    group: &AffineGroup<2>,
    key: PlaneGroup,
    linear: Matrix<i64, 2>,
    p: Vector<Rational, 2>,
) -> bool {
    let change = CoordinateChange::new(linear.to_rational().unwrap(), p).unwrap();
    key.default_setting().operations().iter().all(|op| {
        let changed = op.transformed(&change).unwrap();
        group.reduced_operations().iter().any(|e| {
            e.linear_part() == changed.linear_part()
                && *e.translation_part() == changed.translation_part().fract()
        })
    })
}

#[test]
fn the_origin_found_is_the_least_of_those_the_basis_admits() {
    // Every origin on the grid of 1/24 is tried: the valid origins of a change by a shift of
    // denominator at most 12 lie on it, the continuous ones of p1 and of the mirror groups
    // included at the coordinate 0.
    let grid: Vec<Rational> = (0..24).map(|n| Rational::new(n, 24).unwrap()).collect();
    let shifts = [(1, 12), (5, 12), (3, 4), (2, 3)];
    for &key in PlaneGroup::ALL {
        for &(a, b) in &shifts {
            for &(c, d) in &shifts {
                let p0 = Vector::new([Rational::new(a, b).unwrap(), Rational::new(c, d).unwrap()]);
                let change = CoordinateChange::new(Matrix::identity(), p0).unwrap();
                let ops: Vec<AffineOp<2>> = key
                    .default_setting()
                    .operations()
                    .iter()
                    .map(|o| o.transformed(&change).unwrap())
                    .collect();
                let group = AffineGroup::new(&ops).unwrap();
                let found = group.plane_group().unwrap();
                let linear = found.change().linear_part().to_integer().unwrap();
                let least = grid
                    .iter()
                    .flat_map(|&x| grid.iter().map(move |&y| Vector::new([x, y])))
                    .find(|&p| carries(&group, key, linear, p))
                    .expect("the shift made is on the grid");
                assert_eq!(
                    Some(found.change().origin_shift()),
                    Some(&least),
                    "{key:?} {p0:?}"
                );
            }
        }
    }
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
            let found = group.plane_group().unwrap();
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

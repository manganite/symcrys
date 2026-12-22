use super::{Basis, CartesianFamily, cartesian_operations_in, hexagonal, orthonormal};
use crate::cartesian::{CartesianGroup, CartesianOp};
use crate::catalogue::{
    AxialSystem, CatalogueKey, CrystalClass, CrystalSystem, LinePointGroup, MagneticPointGroup,
    PlanePointGroup, Setting,
};
use crate::math::Rational;
use crate::math::exact::product;
use crate::math::matrix::Ring;
use crate::math::root3::{Root3, inverse};
use crate::op::TimeReversal;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn same<const N: usize>(a: &Basis<N>, b: &Basis<N>) -> bool {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .all(|(x, y)| x.minus(y).is_zero())
}

fn transpose<const N: usize>(m: &Basis<N>) -> Basis<N> {
    std::array::from_fn(|i| std::array::from_fn(|j| m[j][i].clone()))
}

/// For every setting of a family: R = B·W·B⁻¹, computed exactly, is orthogonal exactly (R·Rᵀ = I),
/// and the Cartesian operations of the setting are R with each entry correctly rounded, bit for
/// bit, in the order of the operations and with their time reversal. The number of settings
/// checked.
fn check_family<K, const N: usize, T>(keys: &[K]) -> usize
where
    K: CartesianFamily<N, T>,
    T: TimeReversal,
{
    let mut settings = 0;
    for &key in keys {
        for &s in K::settings_of(key) {
            let b = K::exact_basis_of(s);
            let back = inverse(&b);
            let cartesian = s.cartesian_operations::<N, T>();
            assert_eq!(cartesian.len(), s.operations().len());
            for (op, c) in s.operations().iter().zip(cartesian) {
                let w = op
                    .linear_part()
                    .rows()
                    .map(|row| row.map(|x| Root3::rational(Rational::try_from(x).unwrap())));
                let exact = product(&product(&b, &w), &back);
                assert!(
                    same(&product(&exact, &transpose(&exact)), &orthonormal()),
                    "{key:?} {}",
                    s.number()
                );
                let rounded = exact
                    .each_ref()
                    .map(|row| row.each_ref().map(|x| x.to_f64().to_bits()));
                assert_eq!(c.matrix().rows().map(|row| row.map(f64::to_bits)), rounded);
                assert_eq!(c.time_reversal(), op.time_reversal());
            }
            settings += 1;
        }
    }
    settings
}

#[test]
fn the_operations_of_every_setting_are_orthogonal_in_the_frame_and_correctly_rounded() {
    assert_eq!(check_family::<_, 1, _>(LinePointGroup::ALL), 2);
    let plane: usize = PlanePointGroup::ALL
        .iter()
        .map(|k| k.settings().len())
        .sum();
    assert_eq!(check_family::<_, 2, _>(PlanePointGroup::ALL), plane);
    assert_eq!(check_family::<_, 3, _>(CrystalClass::ALL), 50);
    assert_eq!(check_family::<_, 3, _>(MagneticPointGroup::ALL), 206);
}

/// For every setting of a family: each Cartesian generator is, bit for bit and with its time
/// reversal, the Cartesian operation at the index of its generator among the operations and the
/// generator converted R = B·W·B⁻¹ on its own, and the group the Cartesian generators generate is
/// that of the Cartesian operations, as a set. The number of settings checked.
fn check_generators<K, const N: usize, T>(keys: &[K]) -> usize
where
    K: CartesianFamily<N, T>,
    T: TimeReversal,
{
    let mut settings = 0;
    for &key in keys {
        for &s in K::settings_of(key) {
            let label = format!("{key:?} {}", s.number());
            let operations = s.operations();
            let cartesian = s.cartesian_operations::<N, T>();
            let generators = s.cartesian_generators::<N, T>();
            let converted = cartesian_operations_in(s.generators(), &K::exact_basis_of(s));
            assert_eq!(generators.len(), s.generators().len(), "{label}");
            assert_eq!(converted.len(), s.generators().len(), "{label}");
            let bits = |op: &CartesianOp<N, T>| op.matrix().rows().map(|r| r.map(f64::to_bits));
            for ((g, c), alone) in s.generators().iter().zip(generators).zip(&converted) {
                let i = operations.iter().position(|op| op == g).unwrap();
                assert_eq!(bits(c), bits(&cartesian[i]), "{label}");
                assert_eq!(bits(c), bits(alone), "{label}");
                assert_eq!(c.time_reversal(), cartesian[i].time_reversal(), "{label}");
                assert_eq!(c.time_reversal(), alone.time_reversal(), "{label}");
            }
            let closure = CartesianGroup::new(generators).unwrap();
            let generated = closure.exact_operations();
            assert_eq!(generated.len(), cartesian.len(), "{label}");
            for c in cartesian {
                assert!(
                    generated
                        .iter()
                        .any(|g| g.time_reversal() == c.time_reversal()
                            && g.matrix().max_deviation(c.matrix()) < 1e-15),
                    "{label}"
                );
            }
            settings += 1;
        }
    }
    settings
}

#[test]
fn the_cartesian_generators_of_every_setting_are_its_cartesian_operations_and_generate_them() {
    assert_eq!(check_generators::<_, 1, _>(LinePointGroup::ALL), 2);
    let plane: usize = PlanePointGroup::ALL
        .iter()
        .map(|k| k.settings().len())
        .sum();
    assert_eq!(check_generators::<_, 2, _>(PlanePointGroup::ALL), plane);
    assert_eq!(check_generators::<_, 3, _>(CrystalClass::ALL), 50);
    assert_eq!(check_generators::<_, 3, _>(MagneticPointGroup::ALL), 206);
}

/// The angles that the restrictions on the cell parameters of the row of `system` fix, in
/// degrees, by name (`alpha = beta = 90 deg, gamma = 120 deg`).
fn fixed_angles(table: &crate::tests::markdown::Table, system: &str) -> Vec<(String, i64)> {
    let row = crate::tests::row(table, "Crystal system", system);
    let restrictions = &row[table.column("Restrictions on cell parameters").unwrap()];
    restrictions
        .split([';', ','])
        .filter_map(|part| part.trim().strip_suffix(" deg"))
        .flat_map(|equation| {
            let names: Vec<&str> = equation.split(" = ").collect();
            let degrees: i64 = names[names.len() - 1].parse().unwrap();
            names[..names.len() - 1]
                .iter()
                .map(move |n| ((*n).to_string(), degrees))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The cosine of an angle of 60°, 90° or 120°.
fn cosine(degrees: i64) -> Root3 {
    match degrees {
        60 => Root3::rational(r(1, 2)),
        90 => Root3::zero(),
        120 => Root3::rational(r(-1, 2)),
        _ => panic!("no angle {degrees} here"),
    }
}

/// The hexagonal basis has edges of length 1 at the angles of hexagonal axes, ITA 2016 Table
/// 2.1.1.1 (p. 143): its metric `Bᵀ·B` has the cosines of the printed angles off the diagonal, in
/// the plane (γ) and in space (α, β and γ).
#[test]
fn the_hexagonal_basis_has_the_metric_of_hexagonal_axes() {
    let space = fixed_angles(&crate::tests::table_2_1_1_1(3), "Hexagonal");
    let plane = fixed_angles(&crate::tests::table_2_1_1_1(2), "Hexagonal");
    let angle =
        |angles: &[(String, i64)], name: &str| angles.iter().find(|(n, _)| n == name).unwrap().1;
    // The angle between the edges i and j: γ between a and b, β between a and c, α between b
    // and c.
    let between = |i: usize, j: usize| match (i.min(j), i.max(j)) {
        (0, 1) => "gamma",
        (0, 2) => "beta",
        _ => "alpha",
    };
    let metric = |angles: &[(String, i64)], i: usize, j: usize| {
        if i == j {
            Root3::one()
        } else {
            cosine(angle(angles, between(i, j)))
        }
    };
    let g2: Basis<2> = std::array::from_fn(|i| std::array::from_fn(|j| metric(&plane, i, j)));
    let b2 = hexagonal::<2>();
    assert!(same(&product(&transpose(&b2), &b2), &g2));
    let b3 = hexagonal::<3>();
    let g3: Basis<3> = std::array::from_fn(|i| std::array::from_fn(|j| metric(&space, i, j)));
    assert!(same(&product(&transpose(&b3), &b3), &g3));
    // a along x.
    assert!(b2[1][0].is_zero() && b3[1][0].is_zero() && b3[2][0].is_zero());
}

/// The basis of rhombohedral axes is the obverse one of the hexagonal cell: the columns of Q of
/// ITA 2016 Table 1.5.1.1, row 16 (p. 78), P of the change from the triple hexagonal cell R₁,
/// obverse setting, to the primitive rhombohedral cell, `a_R` = (2a + b + c)/3,
/// `b_R` = (−a + b + c)/3, `c_R` = (−a − 2b + c)/3.
#[test]
fn the_rhombohedral_basis_is_the_obverse_one_of_the_hexagonal_cell() {
    let (_, q) = crate::tests::table_1_5_1_1(16);
    let p: Basis<3> = (*q.rows()).map(|row| row.map(Root3::rational));
    let expected = product(&hexagonal::<3>(), &p);
    let setting = CrystalClass::_3
        .setting_with(crate::SettingQuery::new().axes(AxialSystem::Rhombohedral))
        .unwrap();
    assert!(same(
        &<CrystalClass as CartesianFamily<3, _>>::exact_basis_of(setting),
        &expected
    ));
    // c_R = (0, −√3/3, 1/3), its entry y correctly rounded.
    let b = setting.lattice_basis();
    assert_eq!(b.basis().rows()[1][2], -(3.0_f64.sqrt() / 3.0));
}

/// The basis of every setting: hexagonal for the hexagonal crystal family of three dimensions
/// in hexagonal axes and the hexagonal system of the plane, obverse rhombohedral in rhombohedral
/// axes, the magnetic point groups that of their class, the identity otherwise.
#[test]
fn every_setting_has_the_basis_of_its_axes() {
    fn check<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(
        s: Setting<K>,
        expected: &Basis<N>,
    ) {
        assert!(
            same(&K::exact_basis_of(s), expected),
            "{:?} {}",
            s.key(),
            s.number()
        );
    }
    for &g in PlanePointGroup::ALL {
        for &s in g.settings() {
            let hexagonal_system = matches!(
                g,
                PlanePointGroup::_3
                    | PlanePointGroup::_3M
                    | PlanePointGroup::_6
                    | PlanePointGroup::_6Mm
            );
            check(
                s,
                &if hexagonal_system {
                    hexagonal()
                } else {
                    orthonormal()
                },
            );
        }
    }
    for &g in LinePointGroup::ALL {
        for &s in g.settings() {
            check(s, &orthonormal());
        }
    }
    for &c in CrystalClass::ALL {
        let hexagonal_family = matches!(
            c.crystal_system(),
            CrystalSystem::Trigonal | CrystalSystem::Hexagonal
        );
        for &s in c.settings() {
            match (hexagonal_family, s.axes()) {
                (true, Some(AxialSystem::Rhombohedral)) => {}
                (true, _) => check(s, &hexagonal()),
                (false, _) => check(s, &orthonormal()),
            }
        }
    }
    for &g in MagneticPointGroup::ALL {
        for &s in g.settings() {
            check(
                s,
                &<CrystalClass as CartesianFamily<3, _>>::exact_basis_of(
                    s.family_group_map().setting(),
                ),
            );
        }
    }
}

/// The public lattice basis of every setting of every family with a Cartesian frame is a lattice
/// basis, made of the matrix of the frame, whose Bravais group holds every operation of the
/// setting: the basis of a setting is never degenerate, so that `Setting::lattice_basis` never
/// panics.
#[test]
fn the_lattice_basis_of_every_setting_holds_its_operations_in_its_bravais_group() {
    fn check<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(keys: &[K]) -> usize {
        let mut settings = 0;
        for &key in keys {
            for &s in <K as crate::catalogue::sealed::Operations>::settings_of(key) {
                let basis = s.lattice_basis();
                assert_eq!(
                    *basis.basis(),
                    <K as super::family::CartesianFrame<N, T>>::lattice_basis_of(s),
                    "{key:?} {}",
                    s.number()
                );
                let held = basis.operations_in_bravais_group(s.operations()).unwrap();
                assert_eq!(held.len(), s.operations().len(), "{key:?} {}", s.number());
                settings += 1;
            }
        }
        settings
    }
    assert!(check(CrystalClass::ALL) > 32);
    assert!(check(MagneticPointGroup::ALL) > 122);
    assert!(check(PlanePointGroup::ALL) > 10);
    assert_eq!(check(LinePointGroup::ALL), 2);
}

/// Every setting of every family with a basis in the frame finds the basis of its
/// `Setting::lattice_basis` among the exact metrics of the catalogue, with the metric `BᵀB` of its
/// exact basis, computed here in ℚ(√3), and the inverse of that as the reciprocal metric: the
/// lookup of `LatticeBasis` answers every basis of the catalogue. They are the orthonormal bases
/// of one, two and three dimensions, the hexagonal ones of two and three and the rhombohedral
/// one, six in all, each once.
#[test]
fn every_basis_of_the_catalogue_has_its_exact_metric() {
    use crate::basis::metric::exact_metric_of;
    use crate::catalogue::exact_metrics;
    use crate::math::exact::BigFraction;
    fn check<K: CartesianFamily<N, T>, const N: usize, T: TimeReversal>(keys: &[K]) {
        for &key in keys {
            for &s in <K as crate::catalogue::sealed::Operations>::settings_of(key) {
                let case = format!("{key:?} {}", s.number());
                let exact = K::exact_basis_of(s);
                let found = exact_metric_of(s.lattice_basis().basis()).expect(&case);
                let metric = product(&transpose(&exact), &exact);
                for (x, y) in metric.iter().flatten().zip(found.direct()) {
                    let x = x.to_fraction().expect(&case);
                    assert!(x.minus(y).is_zero(), "{case}");
                }
                // G·G⁻¹ = I.
                let (g, h) = (found.direct(), found.reciprocal());
                for i in 0..N {
                    for j in 0..N {
                        let sum = (0..N).fold(BigFraction::zero(), |sum, k| {
                            sum.plus(&g[i * N + k].times(&h[k * N + j]))
                        });
                        let one = if i == j {
                            Rational::ONE
                        } else {
                            Rational::ZERO
                        };
                        assert!(sum.minus(&BigFraction::of(one)).is_zero(), "{case}");
                    }
                }
            }
        }
    }
    check(CrystalClass::ALL);
    check(MagneticPointGroup::ALL);
    check(PlanePointGroup::ALL);
    check(LinePointGroup::ALL);
    assert_eq!(exact_metrics().len(), 6);
}

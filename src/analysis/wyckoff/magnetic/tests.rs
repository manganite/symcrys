//! The Wyckoff positions of the magnetic point groups against their definition, on every setting:
//! the positions of F with the site symmetry of the magnetic group, the symbol of F with the
//! primes of its operations, and the moments invariant under the site symmetry at each coordinate;
//! in one and two dimensions on the magnetic superfamilies built from the generators of F.

use super::super::symbol::{Symbol, magnetic_oriented_symbol};
use super::magnetic_positions;
use crate::analysis::wyckoff::point::{Family, positions_of};
use crate::cartesian::{CartesianFamily, CartesianOp, cartesian_operations_in};
use crate::catalogue::line::LinePointGroup;
use crate::catalogue::{CatalogueKey, MagneticPointGroup, PlanePointGroup, Setting};
use crate::group::magnetic::{Member, generators};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::lattice::Coordinates;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{Magnetic, NonMagnetic, PointOp};
use crate::tensor::TensorForm;

/// The symbol without its primes and, of a grey group, without the `1'` of its site group.
fn unprimed(symbol: &str, grey: bool) -> String {
    let symbol = if grey {
        symbol
            .strip_suffix("1'")
            .expect("a grey site group ends with 1'")
    } else {
        symbol
    };
    symbol.replace('\'', "")
}

#[test]
fn the_positions_are_those_of_the_family_group_with_the_site_symmetry_of_the_magnetic_group() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let map = setting.family_group();
            let family = map.setting().wyckoff_positions();
            let positions = setting.wyckoff_positions();
            assert_eq!(positions.len(), family.len(), "{setting}");
            let grey = matches!(group, MagneticPointGroup::Grey(_));
            for (p, f) in positions.iter().zip(family) {
                let what = format!("{setting} {}", p.letter());
                assert_eq!(p.letter(), f.letter(), "{what}");
                assert_eq!(p.multiplicity(), f.multiplicity(), "{what}");
                assert_eq!(p.coordinates(), f.coordinates(), "{what}");
                // The operations of the magnetic group mapped onto those of F that fix the point.
                let preimage: Vec<usize> = (0..map.correspondence().len())
                    .filter(|&k| {
                        f.site_symmetry_operations()
                            .contains(&map.correspondence()[k])
                    })
                    .collect();
                assert_eq!(p.site_symmetry_operations(), preimage, "{what}");
                // The symbol of F, a prime where an operation of the site group carries time
                // reversal, `1'` appended where the site group is grey.
                assert_eq!(
                    unprimed(p.site_symmetry_symbol(), grey),
                    f.site_symmetry_symbol(),
                    "{what}"
                );
                let reversed = p
                    .site_symmetry_operations()
                    .iter()
                    .any(|&k| setting.operations()[k].has_time_reversal());
                assert_eq!(p.site_symmetry_symbol().contains('\''), reversed, "{what}");
            }
        }
    }
}

/// The operations (W, θ) of a setting that fix coordinates for every value of their parameters:
/// W·L = L and W·c = c for the coordinates L·x + c.
fn fixing(setting: Setting<MagneticPointGroup>, k: usize, letter: char) -> Vec<usize> {
    let p = setting
        .wyckoff_positions()
        .iter()
        .find(|p| p.letter() == letter)
        .unwrap();
    let c = &p.coordinates()[k];
    (0..setting.operations().len())
        .filter(|&i| {
            let op = &setting.operations()[i];
            op.linear_part().checked_mul(&c.linear).unwrap() == c.linear
                && op.point(c.constant).unwrap() == c.constant
        })
        .collect()
}

#[test]
fn the_moment_at_each_coordinate_is_the_axial_time_odd_vector_its_site_symmetry_keeps() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let cartesian = setting.cartesian_operations();
            for p in setting.wyckoff_positions() {
                assert_eq!(p.moments().len(), p.coordinates().len());
                for (k, moment) in p.moments().iter().enumerate() {
                    let what = format!("{setting} {} coordinate {k}", p.letter());
                    let site = fixing(setting, k, p.letter());
                    if k == 0 {
                        assert_eq!(site, p.site_symmetry_operations(), "{what}");
                    }
                    // R' = θ·det R·R per operation; the invariant vectors are the fixed space of
                    // their average, of dimension its trace.
                    let signed: Vec<[[f64; 3]; 3]> = site
                        .iter()
                        .map(|&i| {
                            let op = &cartesian[i];
                            let r = *op.matrix().rows();
                            let det = Matrix::new(r).det().unwrap();
                            let sign =
                                det.signum() * if op.has_time_reversal() { -1.0 } else { 1.0 };
                            r.map(|row| row.map(|x| sign * x))
                        })
                        .collect();
                    #[allow(clippy::cast_precision_loss)]
                    let order = site.len() as f64;
                    let trace: f64 = signed
                        .iter()
                        .map(|r| r[0][0] + r[1][1] + r[2][2])
                        .sum::<f64>()
                        / order;
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let dimension = trace.round() as usize;
                    assert_eq!(moment.basis().len(), dimension, "{what}");
                    for m in moment.basis() {
                        for r in &signed {
                            for i in 0..3 {
                                let image: f64 = (0..3).map(|j| r[i][j] * m[j]).sum();
                                assert!((image - m[i]).abs() < 1e-12, "{what}");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_point_is_answered_its_magnetic_position() {
    let setting = "4'/m"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .default_setting();
    let half = Rational::new(1, 2).unwrap();
    let on_axis = setting
        .wyckoff_position(Vector::new([Rational::ZERO, Rational::ZERO, half]))
        .unwrap();
    assert_eq!(
        (on_axis.letter(), on_axis.site_symmetry_symbol()),
        ('a', "4'..")
    );
    assert!(on_axis.moments().iter().all(|m| m.basis().is_empty()));
    let near = setting
        .wyckoff_position_with(Vector::new([0.3, 0.2, 1e-9]), crate::Tolerance::default())
        .unwrap();
    assert_eq!((near.letter(), near.site_symmetry_symbol()), ('b', "m.."));
    // On the mirror z = 0 the moment is along its normal, at every coordinate.
    assert!(
        near.moments()
            .iter()
            .all(|m| m.basis() == [Box::from([0.0, 0.0, 1.0])])
    );
}

/// The oriented symbols of the positions of a setting, with their letters, in ITA's order.
fn symbols(setting: Setting<MagneticPointGroup>) -> Vec<(char, &'static str)> {
    setting
        .wyckoff_positions()
        .iter()
        .map(|p| (p.letter(), p.site_symmetry_symbol()))
        .collect()
}

#[test]
fn the_symbols_carry_the_primes_of_their_operations() {
    // Derived by hand from the operations each site group holds: in the three settings of m'm'm,
    // where the mirrors m_x, m_y, m_z carry the primes of the symbol and a twofold axis is the
    // product of the two mirrors that contain it (2_z = m_x·m_y).
    let settings = "m'm'm".parse::<MagneticPointGroup>().unwrap().settings();
    let printed: [&[(char, &str)]; 3] = [
        &[
            ('g', "1"),
            ('f', "..m'"),
            ('e', ".m'."),
            ('d', "m.."),
            ('c', "mm'2'"),
            ('b', "m2'm'"),
            ('a', "2m'm'"),
            ('o', "mm'm'"),
        ],
        &[
            ('g', "1"),
            ('f', "..m'"),
            ('e', ".m."),
            ('d', "m'.."),
            ('c', "m'm2'"),
            ('b', "m'2m'"),
            ('a', "2'mm'"),
            ('o', "m'mm'"),
        ],
        &[
            ('g', "1"),
            ('f', "..m"),
            ('e', ".m'."),
            ('d', "m'.."),
            ('c', "m'm'2"),
            ('b', "m'2'm"),
            ('a', "2'm'm"),
            ('o', "m'm'm"),
        ],
    ];
    assert_eq!(settings.len(), 3);
    for (&setting, printed) in settings.iter().zip(printed) {
        assert_eq!(symbols(setting), printed, "{setting}");
    }
    // 6'/mmm': 6⁺ primed, m_z not; the mirrors normal to [100], [010], [-1-10] not, those normal
    // to [1-10], [120], [-2-10] primed (6'·m = m'), so 2 along [100] = m_z·m_[120] is primed.
    let hexagonal = "6'/mmm'"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .default_setting();
    assert_eq!(
        symbols(hexagonal),
        [
            ('g', "1"),
            ('f', "m.."),
            ('e', ".m."),
            ('d', "..m'"),
            ('c', "mm2"),
            ('b', "m2'm'"),
            ('a', "6'mm'"),
            ('o', "6'/mmm'"),
        ]
    );
    // m'-3'm: the mirrors normal to the axes primed, those normal to [110] not, so 4 along x =
    // m_z·m_[011] is primed and 3 = (-3')² is not.
    let cubic = "m'-3'm"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .default_setting();
    assert_eq!(
        symbols(cubic),
        [
            ('f', "1"),
            ('e', "..m"),
            ('d', "m'.."),
            ('c', "m'.m2'"),
            ('b', ".3m"),
            ('a', "4'm'.m"),
            ('o', "m'-3'm"),
        ]
    );
    let grey = "4mm1'"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .default_setting();
    assert_eq!(
        symbols(grey),
        [('d', "11'"), ('c', ".m.1'"), ('b', "..m1'"), ('a', "4mm1'")]
    );
}

/// The plane point group 4mm with the time-reversal assignment `reversed` of its generators.
fn plane_member(reversed: &[bool]) -> Vec<([[i64; 2]; 2], bool)> {
    let setting: Setting<PlanePointGroup> = PlanePointGroup::_4Mm.default_setting();
    let group = Group::from_generators(
        PointLaw::default(),
        &generators(setting.generators(), Member::BlackWhite(reversed)),
        16,
    )
    .unwrap();
    group
        .elements()
        .iter()
        .map(|op: &PointOp<2, Magnetic>| (*op.linear_part().rows(), op.has_time_reversal()))
        .collect()
}

#[test]
fn the_rotation_point_of_the_plane_carries_its_prime() {
    let setting = PlanePointGroup::_4Mm.default_setting();
    let symbol = <PlanePointGroup as Family<2>>::frame(setting).symbol;
    assert!(matches!(symbol, Symbol::Oriented { .. }));
    // The generators of 4mm in their order: 2, 4⁺ and the reflection -x,y; 2 = (4⁺)² carries no
    // time reversal.
    let generators: Vec<[[i64; 2]; 2]> = setting
        .generators()
        .iter()
        .map(|op| *op.linear_part().rows())
        .collect();
    assert_eq!(
        generators,
        [[[-1, 0], [0, -1]], [[0, -1], [1, 0]], [[-1, 0], [0, 1]]]
    );
    let cases = [
        ([false, false, false], "4mm"),
        ([false, true, false], "4'mm'"),
        ([false, false, true], "4m'm'"),
        ([false, true, true], "4'm'm"),
    ];
    for (reversed, printed) in cases {
        assert_eq!(
            magnetic_oriented_symbol(symbol, &plane_member(&reversed)),
            printed,
            "{reversed:?}"
        );
    }
}

/// The operations (W, θ) of a list that fix coordinates for every value of their parameters:
/// W·L = L and W·c = c for the coordinates L·x + c.
fn fixing_of<const N: usize>(ops: &[PointOp<N, Magnetic>], c: &Coordinates<N>) -> Vec<usize> {
    (0..ops.len())
        .filter(|&i| {
            ops[i].linear_part().checked_mul(&c.linear).unwrap() == c.linear
                && ops[i].point(c.constant).unwrap() == c.constant
        })
        .collect()
}

/// Whether `moment` is the space of the vectors m with θ·det R·R·m = m for every Cartesian
/// operation R of the site symmetry `site`, θ = −1 where it carries time reversal.
fn assert_moment<const N: usize>(
    moment: &TensorForm,
    site: &[usize],
    ops: &[PointOp<N, Magnetic>],
    cartesian: &[CartesianOp<N, Magnetic>],
    what: &str,
) {
    let signed: Vec<[[f64; N]; N]> = site
        .iter()
        .map(|&i| {
            let r = *cartesian[i].matrix().rows();
            let det = Matrix::new(r).det().unwrap();
            let theta = if ops[i].has_time_reversal() {
                -1.0
            } else {
                1.0
            };
            r.map(|row| row.map(|x| theta * det.signum() * x))
        })
        .collect();
    // The invariant vectors are the fixed space of the average of the signed matrices, of
    // dimension its trace.
    #[allow(clippy::cast_precision_loss)]
    let trace = signed
        .iter()
        .map(|r| (0..N).map(|i| r[i][i]).sum::<f64>())
        .sum::<f64>()
        / site.len() as f64;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let dimension = trace.round() as usize;
    assert_eq!(moment.basis().len(), dimension, "{what}");
    for m in moment.basis() {
        for r in &signed {
            for i in 0..N {
                let image: f64 = (0..N).map(|j| r[i][j] * m[j]).sum();
                assert!((image - m[i]).abs() < 1e-12, "{what}");
            }
        }
    }
}

/// The Wyckoff positions of every member of the magnetic superfamily of every setting of a
/// family of point groups, built from its generators ([`generators`]), against their definition:
/// the positions of F, the site symmetry of the magnetic group at each coordinate, the symbol of F
/// with the primes of its operations, and the moments, the vectors m with θ·det R·R·m = m for
/// every Cartesian operation R of the site symmetry, θ = −1 where it carries time reversal.
fn positions_of_the_superfamily_against_their_definition<K, const N: usize>()
where
    K: Family<N> + CartesianFamily<N, NonMagnetic>,
{
    for &key in K::ALL {
        for &setting in K::settings_of(key) {
            let family = positions_of(setting);
            let order = setting.operations().len();
            let count = setting.generators().len();
            let assignments = (0_u32..1 << count).filter_map(|flags| {
                let reversed: Vec<bool> = (0..count).map(|i| flags >> i & 1 == 1).collect();
                let group = Group::from_generators(
                    PointLaw::default(),
                    &generators(setting.generators(), Member::BlackWhite(&reversed)),
                    2 * order,
                )
                .unwrap();
                // An assignment that defines no homomorphism onto {1, 1′} generates F1′.
                (flags != 0 && group.order() == order).then_some(reversed)
            });
            let members: Vec<(Vec<bool>, bool)> = [(Vec::new(), false), (Vec::new(), true)]
                .into_iter()
                .chain(assignments.map(|r| (r, false)))
                .collect();
            for (reversed, grey) in &members {
                let member = match (reversed.is_empty(), grey) {
                    (_, true) => Member::Grey,
                    (true, false) => Member::White,
                    (false, false) => Member::BlackWhite(reversed),
                };
                let ops = Group::from_generators(
                    PointLaw::default(),
                    &generators(setting.generators(), member),
                    2 * order,
                )
                .unwrap()
                .elements()
                .to_vec();
                let cartesian = cartesian_operations_in(&ops, &K::exact_basis_of(setting));
                let positions = magnetic_positions(
                    &ops,
                    &cartesian,
                    TranslationLattice::ZERO,
                    family,
                    K::frame(setting).symbol,
                );
                assert_eq!(
                    positions.len(),
                    family.len(),
                    "{key:?} {} {reversed:?} {grey}",
                    setting.index()
                );
                for (p, f) in positions.iter().zip(family) {
                    let what = format!(
                        "{key:?} {} {reversed:?} {grey} {}",
                        setting.index(),
                        p.letter()
                    );
                    assert_eq!(p.letter(), f.letter(), "{what}");
                    assert_eq!(p.multiplicity(), f.multiplicity(), "{what}");
                    assert_eq!(p.coordinates(), f.coordinates(), "{what}");
                    assert_eq!(
                        unprimed(p.site_symmetry_symbol(), *grey),
                        f.site_symmetry_symbol(),
                        "{what}"
                    );
                    assert_eq!(p.moments().len(), p.coordinates().len(), "{what}");
                    for (k, (c, moment)) in p.coordinates().iter().zip(p.moments()).enumerate() {
                        let site = fixing_of(&ops, c);
                        if k == 0 {
                            assert_eq!(site, p.site_symmetry_operations(), "{what}");
                            let reversing = site.iter().any(|&i| ops[i].has_time_reversal());
                            assert_eq!(
                                p.site_symmetry_symbol().contains('\''),
                                reversing,
                                "{what}"
                            );
                        }
                        assert_moment(
                            moment,
                            &site,
                            &ops,
                            &cartesian,
                            &format!("{what} coordinate {k}"),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_magnetic_positions_of_the_line_are_those_of_their_definition() {
    positions_of_the_superfamily_against_their_definition::<LinePointGroup, 1>();
}

#[test]
fn the_magnetic_positions_of_the_plane_are_those_of_their_definition() {
    positions_of_the_superfamily_against_their_definition::<PlanePointGroup, 2>();
}

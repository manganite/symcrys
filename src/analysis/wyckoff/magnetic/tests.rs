//! The Wyckoff positions of the magnetic point groups against their definition, on every setting:
//! the positions of F with the site symmetry of the magnetic group, the symbol of F with the
//! primes of its operations, and the moments along the basis vectors, invariant under the site
//! symmetry at the first coordinates and their images at the others; in one and two dimensions on
//! the magnetic superfamilies built from the generators of F, and against the moments Litvin,
//! _Magnetic Space Groups_ (2007), prints for p4′mm′ and pm′.

use super::super::symbol::{Symbol, magnetic_oriented_symbol};
use super::magnetic_positions;
use crate::analysis::wyckoff::point::{Family, positions_of};
use crate::basis::Coordinates;
use crate::cartesian::{CartesianFamily, CartesianOp, cartesian_operations_in};
use crate::catalogue::line::LinePointGroup;
use crate::catalogue::{CatalogueKey, MagneticPointGroup, PlanePointGroup, Setting};
use crate::group::magnetic::{Member, generators};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{Magnetic, NonMagnetic, PointOp};

/// The symbol without its primes and, of a grey group, without the `1'` of its site-symmetry group.
fn unprimed(symbol: &str, grey: bool) -> String {
    let symbol = if grey {
        symbol
            .strip_suffix("1'")
            .expect("a grey site-symmetry group ends with 1'")
    } else {
        symbol
    };
    symbol.replace('\'', "")
}

#[test]
fn the_positions_are_those_of_the_family_group_with_the_site_symmetry_of_the_magnetic_group() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let map = setting.family_group_map();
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
                // The symbol of F, a prime where an operation of the site-symmetry group carries
                // time reversal, `1'` appended where the site-symmetry group is grey.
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
            let ops = setting.operations();
            let cartesian = setting.cartesian_operations();
            for p in setting.wyckoff_positions() {
                assert_eq!(p.moments().len(), p.coordinates().len());
                for (k, (c, moment)) in p.coordinates().iter().zip(p.moments()).enumerate() {
                    let what = format!("{setting} {} coordinate {k}", p.letter());
                    let site = fixing(setting, k, p.letter());
                    if k == 0 {
                        assert_eq!(site, p.site_symmetry_operations(), "{what}");
                    }
                    assert_moment(
                        moment,
                        &p.moments()[0],
                        (&p.coordinates()[0], c),
                        &site,
                        ops,
                        cartesian,
                        &what,
                    );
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
        .standard_setting();
    let half = Rational::new(1, 2).unwrap();
    let on_axis = setting
        .wyckoff_position(Vector::new([Rational::ZERO, Rational::ZERO, half]))
        .unwrap();
    assert_eq!(
        (on_axis.letter(), on_axis.site_symmetry_symbol()),
        ('a', "4'..")
    );
    assert!(on_axis.moments().iter().all(Matrix::is_zero));
    let near = setting
        .wyckoff_position_with(Vector::new([0.3, 0.2, 1e-9]), crate::Tolerance::default())
        .unwrap();
    assert_eq!((near.letter(), near.site_symmetry_symbol()), ('b', "m.."));
    // On the mirror z = 0 the moment is along its normal, w along c, at every coordinate; 4'
    // reverses it.
    let along = |w: i64| Matrix::new([[0, 0, 0], [0, 0, 0], [0, 0, w]]);
    assert_eq!(near.moments()[0], along(1));
    assert!(
        near.moments()
            .iter()
            .all(|m| *m == along(1) || *m == along(-1))
    );
    assert!(near.moments().contains(&along(-1)));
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
    // Derived by hand from the operations each site-symmetry group holds: in the three settings of
    // m'm'm, where the mirrors m_x, m_y, m_z carry the primes of the symbol and a twofold axis is
    // the product of the two mirrors that contain it (2_z = m_x·m_y).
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
        .standard_setting();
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
        .standard_setting();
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
        .standard_setting();
    assert_eq!(
        symbols(grey),
        [('d', "11'"), ('c', ".m.1'"), ('b', "..m1'"), ('a', "4mm1'")]
    );
}

/// The plane point group 4mm with the time-reversal assignment `reversed` of its generators.
fn plane_member(reversed: &[bool]) -> Vec<([[i64; 2]; 2], bool)> {
    let setting: Setting<PlanePointGroup> = PlanePointGroup::_4Mm.standard_setting();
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
    let setting = PlanePointGroup::_4Mm.standard_setting();
    let symbol = <PlanePointGroup as Family<2>>::frame(setting).symbol;
    assert!(matches!(symbol, Symbol::Oriented(_)));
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

/// θ·det(W)·W for an operation (W, θ), θ = −1 where it carries time reversal, computed here.
fn carried<const N: usize>(op: &PointOp<N, Magnetic>) -> Matrix<i64, N> {
    let w = op.linear_part();
    let sign = w.det().unwrap() * if op.has_time_reversal() { -1 } else { 1 };
    w.map(|x| sign * x)
}

/// Whether `moment`, the moment at the coordinates `at.1`, is the one its definition gives, with
/// `first` the moment at the first coordinates `at.0` and `site` the operations that fix `at.1`:
/// its columns are moments m with θ·det(W)·W·m = m for each operation of `site`, as many as the
/// invariant moments have dimensions, the trace of the average of the signed Cartesian
/// operations θ·det R·R; at the first coordinates in reduced echelon form, each parameter in the
/// column of its pivot, the pivot positive; at the others the image θ·det(W)·W·first under every
/// operation that carries the first coordinates onto them, the same under each.
fn assert_moment<const N: usize>(
    moment: &Matrix<i64, N>,
    first: &Matrix<i64, N>,
    at: (&Coordinates<N>, &Coordinates<N>),
    site: &[usize],
    ops: &[PointOp<N, Magnetic>],
    cartesian: &[CartesianOp<N, Magnetic>],
    what: &str,
) {
    for &i in site {
        assert_eq!(
            carried(&ops[i]).checked_mul(moment).unwrap(),
            *moment,
            "{what}"
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let trace = site
        .iter()
        .map(|&i| {
            let r = *cartesian[i].matrix().rows();
            let det = Matrix::new(r).det().unwrap();
            let theta = if ops[i].has_time_reversal() {
                -1.0
            } else {
                1.0
            };
            (0..N).map(|j| theta * det.signum() * r[j][j]).sum::<f64>()
        })
        .sum::<f64>()
        / site.len() as f64;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let dimension = trace.round() as usize;
    let rows = moment.rows();
    let nonzero: Vec<usize> = (0..N)
        .filter(|&j| (0..N).any(|i| rows[i][j] != 0))
        .collect();
    // The columns of the first moment are independent, being in echelon form, and the further
    // ones are their images under an invertible matrix.
    assert_eq!(nonzero.len(), dimension, "{what}");
    if at.0 == at.1 {
        assert_eq!(moment, first, "{what}");
        for &j in &nonzero {
            assert!((0..j).all(|i| rows[i][j] == 0), "{what}: the pivot of {j}");
            assert!(rows[j][j] > 0, "{what}: the pivot of {j}");
            assert!(
                nonzero.iter().all(|&l| l == j || rows[j][l] == 0),
                "{what}: reduced at {j}"
            );
        }
    } else {
        let carrying: Vec<&PointOp<N, Magnetic>> = ops
            .iter()
            .filter(|op| {
                op.linear_part().checked_mul(&at.0.linear).unwrap() == at.1.linear
                    && op.point(at.0.constant).unwrap() == at.1.constant
            })
            .collect();
        // The operations that carry them are a coset of the site symmetry of the first
        // coordinates, as many as that of `at.1` has, its conjugate.
        assert_eq!(carrying.len(), site.len(), "{what}");
        for image in carrying {
            assert_eq!(
                carried(image).checked_mul(first).unwrap(),
                *moment,
                "{what}: under {image:?}"
            );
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
                    TranslationLattice::ZERO,
                    family,
                    K::frame(setting).symbol,
                );
                assert_eq!(
                    positions.len(),
                    family.len(),
                    "{key:?} {} {reversed:?} {grey}",
                    setting.number()
                );
                for (p, f) in positions.iter().zip(family) {
                    let what = format!(
                        "{key:?} {} {reversed:?} {grey} {}",
                        setting.number(),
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
                            &p.moments()[0],
                            (&p.coordinates()[0], c),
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

/// The positions and magnetic moments Litvin, _Magnetic Space Groups_ (2007), prints for the
/// magnetic plane group p4′mm′ (No. 11.4.56, page "TABLE 3 - 2D -112"): its special positions.
const PLANE_POSITIONS: &str =
    include_str!("../../../../references/litvin/magnetic-space-groups-2007-positions.md");

/// Its general position, on the same page, with those of other groups.
const PLANE_GENERAL_POSITION: &str =
    include_str!("../../../../references/litvin/magnetic-space-groups-2007-general-positions.md");

/// Those it prints for the magnetic line group pm′ (No. 2.3.6, page "TABLE 3 - 1D -6").
const LINE_POSITIONS: &str = include_str!(
    "../../../../references/litvin/magnetic-space-groups-2007-magnetic-line-groups.md"
);

/// A printed moment `[u,-v]` as the matrix of the coefficients of u, v (w), one row per
/// component, read as coordinates in x, y (z) are.
fn printed_moment<const N: usize>(text: &str) -> Matrix<i64, N> {
    let inner = text
        .trim()
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .expect("a moment in brackets");
    let read: Coordinates<N> = inner
        .replace('u', "x")
        .replace('v', "y")
        .replace('w', "z")
        .parse()
        .unwrap();
    read.linear
}

/// A printed position: its label (`4 e`), its site symmetry, and its coordinates with their
/// moments.
type PrintedPosition<const N: usize> = (String, String, Vec<(Coordinates<N>, Matrix<i64, N>)>);

/// The printed positions whose coordinates have no constant term, the positions of the point group
/// at the origin of a symmorphic group, compared with `positions`: the same coordinates, the same
/// multiplicity, the same oriented site symmetry and the same moment at each coordinate; every
/// position of the point group printed.
fn compare_with_print<const N: usize>(
    positions: &[super::MagneticWyckoffPosition<N>],
    printed: &[PrintedPosition<N>],
    what: &str,
) {
    let through_origin: Vec<&PrintedPosition<N>> = printed
        .iter()
        .filter(|(_, _, rows)| {
            rows.iter()
                .all(|(c, _)| c.constant.components().iter().all(|x| x.is_zero()))
        })
        .collect();
    assert_eq!(positions.len(), through_origin.len(), "{what}");
    for (label, site_symmetry, rows) in through_origin {
        let what = format!("{what} {label}");
        let position = positions
            .iter()
            .find(|p| p.coordinates().contains(&rows[0].0))
            .unwrap_or_else(|| panic!("{what}: no position"));
        let multiplicity: usize = label.split(' ').next().unwrap().parse().unwrap();
        assert_eq!(position.multiplicity(), multiplicity, "{what}");
        assert_eq!(position.site_symmetry_symbol(), site_symmetry, "{what}");
        assert_eq!(position.coordinates().len(), rows.len(), "{what}");
        for (c, moment) in rows {
            let k = position
                .coordinates()
                .iter()
                .position(|x| x == c)
                .unwrap_or_else(|| panic!("{what}: no coordinates {c}"));
            assert_eq!(position.moments()[k], *moment, "{what} at {c}");
        }
    }
}

/// The magnetic positions of a member of the superfamily of a setting, built from its generators.
fn member_positions<K, const N: usize>(
    setting: Setting<K>,
    reversed: &[bool],
) -> Box<[super::MagneticWyckoffPosition<N>]>
where
    K: Family<N> + CartesianFamily<N, NonMagnetic>,
{
    let order = setting.operations().len();
    let ops = Group::from_generators(
        PointLaw::default(),
        &generators(setting.generators(), Member::BlackWhite(reversed)),
        2 * order,
    )
    .unwrap()
    .elements()
    .to_vec();
    assert_eq!(ops.len(), order);
    magnetic_positions(
        &ops,
        TranslationLattice::ZERO,
        positions_of(setting),
        K::frame(setting).symbol,
    )
}

#[test]
fn the_moments_of_the_plane_are_the_printed_ones_along_the_basis_vectors() {
    let section = PLANE_POSITIONS
        .split("\n## ")
        .find(|s| s.starts_with("11.4.56 p4'mm'"))
        .expect("p4'mm' is transcribed");
    let general = PLANE_GENERAL_POSITION
        .split("\n## ")
        .find(|s| s.starts_with("11.4.56 p4'mm'"))
        .and_then(|s| s.split("### General position").nth(1))
        .expect("the general position of p4'mm' is transcribed");
    let (label, site) = general
        .lines()
        .find_map(|l| l.strip_prefix("Position: "))
        .and_then(|l| l.rsplit_once(' '))
        .expect("the general position is named");
    // Its rows | No. | Coordinates | Moment |, after the header and the separator.
    let rows = general
        .lines()
        .filter(|l| l.starts_with("| "))
        .skip(2)
        .map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            (cells[2].parse().unwrap(), printed_moment(cells[3]))
        })
        .collect();
    let mut printed: Vec<PrintedPosition<2>> = vec![(label.into(), site.into(), rows)];
    for line in section.lines().filter(|l| l.starts_with("| ")).skip(2) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let row = (cells[3].parse().unwrap(), printed_moment(cells[4]));
        match printed.last_mut() {
            Some((label, _, rows)) if label == cells[1] => rows.push(row),
            _ => printed.push((cells[1].into(), cells[2].into(), vec![row])),
        }
    }
    assert_eq!(printed.len(), 7);
    // 4'mm' of the plane: 4⁺ primed, 2 and the reflection -x,y not, as the symbols of the
    // superfamily of 4mm are found above.
    let positions = member_positions(
        PlanePointGroup::_4Mm.standard_setting(),
        &[false, true, false],
    );
    assert_eq!(positions.last().unwrap().site_symmetry_symbol(), "4'mm'");
    compare_with_print(&positions, &printed, "p4'mm'");
}

#[test]
fn the_moments_of_the_line_are_the_printed_ones() {
    let section = LINE_POSITIONS
        .split("\n## ")
        .find(|s| s.starts_with("2.3.6"))
        .expect("pm' is transcribed");
    let mut printed: Vec<PrintedPosition<1>> = Vec::new();
    let table = section.split("Positions:").nth(1).unwrap();
    // The header is skipped; the separator, `|---|`, has no space after its first bar.
    for line in table.lines().filter(|l| l.starts_with("| ")).skip(1) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let rows = cells[4]
            .split(", ")
            .map(|entry| {
                let entry = entry.split_once(") ").map_or(entry, |(_, e)| e);
                let (c, m) = entry.split_once(' ').unwrap();
                (c.parse().unwrap(), printed_moment(m))
            })
            .collect();
        printed.push((format!("{} {}", cells[1], cells[2]), cells[3].into(), rows));
    }
    assert_eq!(printed.len(), 3);
    let positions = member_positions(LinePointGroup::M.standard_setting(), &[true]);
    assert_eq!(positions.last().unwrap().site_symmetry_symbol(), "m'");
    compare_with_print(&positions, &printed, "pm'");
}

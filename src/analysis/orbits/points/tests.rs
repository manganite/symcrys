//! The site symmetry, orbit and Wyckoff position of a point fit together, exactly and in floating
//! point, and bad input is refused.

use super::sealed::{Of, Point as _};
use crate::analysis::elements::fixed::tests::space_groups;
use crate::analysis::wyckoff::tests::{SYSTEMS, printed_special_positions};
use crate::analysis::wyckoff::{Conventions, Letters, SetOrder, Symbol};
use crate::basis::Coordinates;
use crate::catalogue::affine_group::AffineSetting;
use crate::catalogue::{CatalogueKey, LineGroup, PlaneGroup};
use crate::error::Error;
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group, PointGroupMap};
use crate::math::{Rational, Vector};
use crate::tolerances::{Points, Tolerance};
use std::sync::OnceLock;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// The points k/12, l/12 of the cell: every rotation point of a plane group and points on every
/// mirror line among them.
fn grid() -> impl Iterator<Item = Vector<Rational, 2>> {
    (0..12).flat_map(|k| (0..12).map(move |l| Vector::new([r(k, 12), r(l, 12)])))
}

#[test]
fn the_site_operations_with_their_translations_fix_the_point_exactly() {
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
        let ops = setting.operations();
        for x in grid() {
            let site = setting.site_symmetry(x).unwrap();
            assert_eq!(site.site, x);
            assert_eq!(site.operations.len(), site.translations.len());
            for (&i, t) in site.operations.iter().zip(&site.translations) {
                let image = ops[i].point(x).unwrap();
                let t = Vector::new(t.components().map(|v| Rational::try_from(v).unwrap()));
                assert_eq!(image.checked_add(&t).unwrap(), x, "{group:?} {x:?} {i}");
            }
            assert_eq!(site.multiplicity * site.operations.len(), ops.len());
            assert_eq!(site.is_general, site.operations == [0]);
        }
    }
}

#[test]
fn the_orbit_has_one_entry_per_coset_and_the_multiplicity_of_its_position() {
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
        let order = setting.operations().len();
        for x in grid() {
            let site = setting.site_symmetry(x).unwrap();
            let orbit = setting.orbit(x).unwrap();
            let position = setting.wyckoff_position(x).unwrap();
            assert_eq!(orbit.len(), site.multiplicity, "{group:?} {x:?}");
            assert_eq!(
                position.multiplicity(),
                site.multiplicity,
                "{group:?} {x:?}"
            );
            assert_eq!(orbit[0].image, x);
            assert_eq!(orbit[0].operations, site.operations);
            let mut all: Vec<usize> = orbit.iter().flat_map(|e| e.operations.clone()).collect();
            all.sort_unstable();
            assert_eq!(all, (0..order).collect::<Vec<_>>(), "{group:?} {x:?}");
            // Every image lies in the same position.
            for entry in &orbit {
                assert_eq!(setting.wyckoff_position(entry.image).unwrap(), position);
            }
        }
    }
}

#[test]
fn a_point_in_floating_point_on_an_element_is_decided_as_the_exact_point() {
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
        for x in grid() {
            let f = x.map(Rational::to_f64);
            let exact = setting.site_symmetry(x).unwrap();
            let float = setting.site_symmetry(f).unwrap();
            assert_eq!(float.operations, exact.operations, "{group:?} {x:?}");
            assert_eq!(float.translations, exact.translations, "{group:?} {x:?}");
            assert_eq!(
                setting.wyckoff_position(f).unwrap(),
                setting.wyckoff_position(x).unwrap()
            );
            let images: Vec<Vector<f64, 2>> = setting
                .orbit(x)
                .unwrap()
                .iter()
                .map(|e| e.image.map(Rational::to_f64))
                .collect();
            for (e, image) in setting.orbit(f).unwrap().iter().zip(images) {
                for k in 0..2 {
                    let d = e.image[k] - image[k];
                    assert!((d - d.round()).abs() < 1e-15, "{group:?} {x:?}");
                }
            }
        }
    }
}

#[test]
fn a_point_outside_the_cell_is_taken_modulo_the_lattice() {
    let p4mm = PlaneGroup::P4mm.standard_setting();
    let inside = p4mm.site_symmetry(Vector::new([r(1, 3), r(2, 3)])).unwrap();
    let outside = p4mm
        .site_symmetry(Vector::new([r(-5, 3), r(17, 3)]))
        .unwrap();
    assert_eq!(inside, outside);
    let far = p4mm.site_symmetry(Vector::new([2.5, -7.0])).unwrap();
    assert_eq!(far.site, Vector::new([0.5, 0.0]));
    assert_eq!(far.multiplicity, 2);
    // From 2⁵² on a double is an integer, so that such a coordinate is 0 modulo the lattice:
    // here both are, and the point is the origin; with one of them, the other is kept.
    let huge = p4mm.site_symmetry(Vector::new([1e300, -3e17])).unwrap();
    assert_eq!(huge.site, Vector::new([0.0, 0.0]));
    assert_eq!(huge.multiplicity, 1);
    let one = p4mm
        .site_symmetry(Vector::new([4_503_599_627_370_497.0, 0.3]))
        .unwrap();
    assert_eq!(one.site, Vector::new([0.0, 0.3]));
    // A number just below 0 is 0 modulo the lattice, not 1.
    let below = p4mm.site_symmetry(Vector::new([-1e-17, -5e-324])).unwrap();
    assert_eq!(below.site, Vector::new([0.0, 0.0]));
}

#[test]
fn a_coordinate_that_is_not_finite_is_refused() {
    let p2 = PlaneGroup::P2.standard_setting();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let point = Vector::new([0.25, bad]);
        assert!(matches!(
            p2.site_symmetry(point),
            Err(Error::NotFinite { .. })
        ));
        assert!(matches!(p2.orbit(point), Err(Error::NotFinite { .. })));
        assert!(matches!(
            p2.wyckoff_position(point),
            Err(Error::NotFinite { .. })
        ));
    }
}

#[test]
fn an_exact_point_is_decided_where_its_images_do_not_fit() {
    // 1/q with q = 2⁶³ − 1: −x + 1/2 has the denominator 2q, beyond i64.
    let q = i64::MAX;
    let x = Vector::new([r(1, q), r(0, 1)]);
    let p2gg = PlaneGroup::P2gg.standard_setting();
    let site = p2gg.site_symmetry(x).unwrap();
    assert!(site.is_general);
    assert!(matches!(p2gg.orbit(x), Err(Error::Overflow { .. })));
    // In p2 the images of the general point x fit; a point on the twofold point 1/2,1/2 with
    // large numbers in its coordinates is special.
    let p2 = PlaneGroup::P2.standard_setting();
    assert_eq!(p2.site_symmetry(x).unwrap().multiplicity, 2);
    let half = Vector::new([r(1, 2), r(q - 1, q).checked_add(r(1, q)).unwrap()]);
    assert_eq!(p2.site_symmetry(half).unwrap().operations, [0, 1]);
}

#[test]
fn an_orbit_is_given_where_the_reduced_images_fit_and_values_on_the_way_do_not() {
    // x + 1/2 of p2mg maps (d − 1)/d onto (3d − 2)/2d, beyond i64 for d = 7·10¹⁸; modulo the
    // lattice it is (d − 2)/2d = (d/2 − 1)/d, which fits.
    let d = 7_000_000_000_000_000_000;
    let x = Vector::new([r(d - 1, d), r(1, 3)]);
    let p2mg = PlaneGroup::P2mg.standard_setting();
    let orbit = p2mg.orbit(x).unwrap();
    assert_eq!(orbit.len(), p2mg.site_symmetry(x).unwrap().multiplicity);
    assert!(
        orbit.iter().any(|e| e.image[0] == r(d / 2 - 1, d)),
        "{orbit:?}"
    );
}

#[test]
fn the_tolerance_decides_which_element_holds_a_point() {
    let pm = PlaneGroup::Pm.standard_setting();
    let near = Vector::new([0.012, 0.3]);
    let at = |t: f64| pm.site_symmetry_with(near, Tolerance::<Points>::new(t).unwrap());
    // 0.012 from the mirror line 0,y: on it at 0.02, although its image is 0.024 away.
    let on = at(0.02).unwrap();
    assert_eq!(on.site, Vector::new([0.0, 0.3]));
    assert_eq!(on.multiplicity, 1);
    let off = at(0.005).unwrap();
    assert_eq!(off.site, near);
    assert!(off.is_general);
    // Below every internal constant a point exactly on an element stays on it.
    let tiny = Tolerance::<Points>::new(f64::MIN_POSITIVE).unwrap();
    let exact = pm
        .site_symmetry_with(Vector::new([0.5, 0.3]), tiny)
        .unwrap();
    assert_eq!(exact.multiplicity, 1);
    assert_eq!(
        pm.wyckoff_position_with(Vector::new([0.5, 0.3]), tiny)
            .unwrap()
            .letter(),
        'b'
    );
}

#[test]
fn the_most_special_position_within_the_tolerance_wins_and_the_nearest_of_equal_ones() {
    let p4mm = PlaneGroup::P4mm.standard_setting();
    let tolerance = Tolerance::<Points>::new(0.02).unwrap();
    // Near 1/2,0 (2mm., multiplicity 2) and on the line x,0 (multiplicity 4): the point wins.
    let p = Vector::new([0.51, 0.008]);
    let position = p4mm.wyckoff_position_with(p, tolerance).unwrap();
    assert_eq!((position.letter(), position.multiplicity()), ('c', 2));
    // 0.012 from the line x,0 (d) and 0.019 from x,x (f), both of multiplicity 4 and 0.05 from
    // the origin: the nearer line.
    let q = Vector::new([0.05, 0.012]);
    let position = p4mm.wyckoff_position_with(q, tolerance).unwrap();
    assert_eq!(position.letter(), 'd');
    let orbit = p4mm.orbit_with(q, tolerance).unwrap();
    assert_eq!(orbit[0].image, Vector::new([0.05, 0.0]));
    assert_eq!(orbit.len(), 4);
    // Exactly 1/64 from both lines per coordinate: the Euclidean nearer, 3/64,0 on x,0 (one
    // coordinate moves by 1/64), before 1/32,1/32 on x,x (both move by 1/64).
    let tie = Vector::new([3.0 / 64.0, 1.0 / 64.0]);
    let site = p4mm.site_symmetry_with(tie, tolerance).unwrap();
    assert_eq!(
        p4mm.wyckoff_position_with(tie, tolerance).unwrap().letter(),
        'd'
    );
    assert_eq!(site.site, Vector::new([3.0 / 64.0, 0.0]));
}

#[test]
fn the_wyckoff_position_of_the_origin_has_the_printed_site_symmetry() {
    // The printed position whose coordinates hold 0,0, or the general position where none does
    // (ITA 2016 Chapter 2.2, pp. 176–192).
    let printed = crate::tests::plane_groups();
    for group in [
        PlaneGroup::P4gm,
        PlaneGroup::Pg,
        PlaneGroup::C2mm,
        PlaneGroup::P31m,
    ] {
        let k = PlaneGroup::ALL.iter().position(|&g| g == group).unwrap();
        let positions = &printed[k].positions;
        let site = positions
            .iter()
            .find(|p| p.coordinates.iter().any(|c| c == "0,0"))
            .unwrap_or(&positions[0])
            .site
            .as_str();
        let origin = Vector::<Rational, 2>::zero();
        let position = group.standard_setting().wyckoff_position(origin).unwrap();
        assert_eq!(position.site_symmetry_symbol(), site, "{group:?}");
    }
}

// The frieze groups: modulo ℤa, y kept as it is.

use crate::catalogue::FriezeGroup;

#[test]
fn a_frieze_point_is_taken_modulo_a_only() {
    let p11m = FriezeGroup::P11m.standard_setting();
    // y = 1 is no translate of the mirror line y = 0: the point is general; x + 2 changes nothing.
    let up = Vector::new([r(9, 4), r(1, 1)]);
    let site = p11m.site_symmetry(up).unwrap();
    assert!(site.is_general);
    assert_eq!(site.site, Vector::new([r(1, 4), r(1, 1)]));
    let orbit = p11m.orbit(up).unwrap();
    assert_eq!(orbit.len(), 2);
    assert_eq!(orbit[1].image, Vector::new([r(1, 4), r(-1, 1)]));
    // In floating point 10⁻¹⁶ below y = 1 is as far from the line as y = 1; 10⁻¹⁷ above y = 0 is
    // on it.
    let below_one = p11m.site_symmetry(Vector::new([0.3, 1.0 - 1e-16])).unwrap();
    assert!(below_one.is_general);
    assert_eq!(below_one.site[1], 1.0 - 1e-16);
    let above_zero = p11m.site_symmetry(Vector::new([2.3, 1e-17])).unwrap();
    assert_eq!(above_zero.multiplicity, 1);
    assert_eq!(above_zero.site, Vector::new([0.299_999_999_999_999_8, 0.0]));
    assert_eq!(
        p11m.wyckoff_position(Vector::new([0.3, -1e-17]))
            .unwrap()
            .letter(),
        'a'
    );
}

#[test]
fn a_frieze_rotation_point_lies_on_y_0_only() {
    let p211 = FriezeGroup::P211.standard_setting();
    let half = r(1, 2);
    for (point, special) in [
        ([half, Rational::ZERO], true),
        ([Rational::ZERO, Rational::ZERO], true),
        ([Rational::ZERO, half], false),
        ([half, half], false),
    ] {
        let site = p211.site_symmetry(Vector::new(point)).unwrap();
        assert_eq!(!site.is_general, special, "{point:?}");
    }
    // The twofold point 1/2,0 is fixed by -x,-y with the translation (1, 0).
    let site = p211
        .site_symmetry(Vector::new([half, Rational::ZERO]))
        .unwrap();
    assert_eq!(site.translations, [Vector::zero(), Vector::new([1, 0])]);
}

#[test]
fn a_frieze_coordinate_that_is_not_finite_is_refused() {
    let p2mg = FriezeGroup::P2mg.standard_setting();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for point in [Vector::new([0.25, bad]), Vector::new([bad, 0.0])] {
            assert!(matches!(
                p2mg.site_symmetry(point),
                Err(Error::NotFinite { .. })
            ));
            assert!(matches!(p2mg.orbit(point), Err(Error::NotFinite { .. })));
            assert!(matches!(
                p2mg.wyckoff_position(point),
                Err(Error::NotFinite { .. })
            ));
        }
    }
}

#[test]
fn a_frieze_point_far_out_or_tiny_along_b_is_decided_exactly() {
    let p211 = FriezeGroup::P211.standard_setting();
    // y = 10²⁰⁰ is kept: the image under -x,-y is -10²⁰⁰, the point general.
    let far = p211.orbit(Vector::new([0.5, 1e200])).unwrap();
    assert_eq!(far.len(), 2);
    assert_eq!(far[1].image, Vector::new([0.5, -1e200]));
    // y = 10⁻²⁰⁰ and the subnormal 5·10⁻³²⁴ lie on the twofold point 1/2,0 of p211 at the
    // default tolerance. At the least normal tolerance, below 10⁻³⁰⁰, the subnormal lies on the
    // mirror line y = 0 of p11m and 10⁻³⁰⁰ does not.
    let p11m = FriezeGroup::P11m.standard_setting();
    for y in [1e-200, 5e-324] {
        let site = p211.site_symmetry(Vector::new([0.5, y])).unwrap();
        assert_eq!(site.site, Vector::new([0.5, 0.0]), "{y}");
    }
    let tiny = Tolerance::<Points>::new(f64::MIN_POSITIVE).unwrap();
    assert_eq!(
        p11m.site_symmetry_with(Vector::new([0.1, 5e-324]), tiny)
            .unwrap()
            .multiplicity,
        1
    );
    assert!(
        p11m.site_symmetry_with(Vector::new([0.1, 1e-300]), tiny)
            .unwrap()
            .is_general
    );
    // An exact y = 2⁶³ − 1 on the mirror line x = 0 of p2mm: its image -y fits.
    let p2mm = FriezeGroup::P2mm.standard_setting();
    let top = Vector::new([Rational::ZERO, r(i64::MAX, 1)]);
    assert_eq!(p2mm.wyckoff_position(top).unwrap().letter(), 'd');
    let orbit = p2mm.orbit(top).unwrap();
    assert_eq!(
        orbit[1].image,
        Vector::new([Rational::ZERO, r(-i64::MAX, 1)])
    );
    // x = (q − 1)/q with q = 2⁶³ − 1: x + 1/2 of p11g has the denominator 2q, beyond i64, which
    // the site symmetry does not need and the orbit does.
    let p11g = FriezeGroup::P11g.standard_setting();
    let x = Vector::new([r(i64::MAX - 1, i64::MAX), Rational::ZERO]);
    assert!(p11g.site_symmetry(x).unwrap().is_general);
    assert!(matches!(p11g.orbit(x), Err(Error::Overflow { .. })));
}

#[test]
fn a_frieze_point_equally_near_two_mirror_lines_goes_onto_the_least_point() {
    let p1m1 = FriezeGroup::P1m1.standard_setting();
    let tolerance = Tolerance::<Points>::new(0.3).unwrap();
    // 1/4 from x = 0 and from x = 1/2: onto 0,y.
    let site = p1m1
        .site_symmetry_with(Vector::new([0.25, 7.0]), tolerance)
        .unwrap();
    assert_eq!(site.site, Vector::new([0.0, 7.0]));
    assert_eq!(
        p1m1.wyckoff_position_with(Vector::new([0.25, 7.0]), tolerance)
            .unwrap()
            .letter(),
        'a'
    );
    // In p2mg the twofold points (a) and the mirror lines 1/4,y (b) both have the multiplicity 2:
    // a point on the line, 1/4 from either twofold point, goes onto the nearer, the line.
    let p2mg = FriezeGroup::P2mg.standard_setting();
    let near = Vector::new([0.25, -0.2]);
    assert_eq!(
        p2mg.wyckoff_position_with(near, tolerance)
            .unwrap()
            .letter(),
        'b'
    );
}

#[test]
fn a_point_of_a_setting_written_as_0_where_its_coordinate_rounds_to_1_has_the_translations_of_0() {
    // −2⁻⁶⁰ is 1 − 2⁻⁶⁰ modulo 1, which rounds to 1 and is written 0; the translations returned
    // must make the operations fix the point as written: W·x + w + t = x.
    for group in PlaneGroup::ALL {
        let setting = group.standard_setting();
        let ops = setting.operations();
        for y in [0.0, 0.5, -(2f64.powi(-60))] {
            let point = Vector::new([-(2f64.powi(-60)), y]);
            let site = setting
                .site_symmetry_with(point, Tolerance::<Points>::default())
                .unwrap();
            for (&i, t) in site.operations.iter().zip(&site.translations) {
                let image = ops[i].point(site.site).unwrap();
                #[allow(clippy::cast_precision_loss)]
                let moved = [image[0] + t[0] as f64, image[1] + t[1] as f64];
                assert!(
                    (moved[0] - site.site[0]).abs() < 1e-12
                        && (moved[1] - site.site[1]).abs() < 1e-12,
                    "{group} {y} operation {i}: {moved:?} for {:?}",
                    site.site
                );
            }
        }
    }
}

/// The point x of the line where printed coordinates are a number, 1/3 for x; and the images
/// those coordinates give it, modulo 1, sorted.
fn printed_point(coordinates: &[String]) -> (Rational, Vec<Rational>) {
    let at = |c: &str| -> Rational {
        let c: Coordinates<1> = c.parse().unwrap();
        let x = Vector::new([r(1, 3)]);
        let image = c.linear.to_rational().unwrap().checked_apply(&x).unwrap();
        image.checked_add(&c.constant).unwrap()[0].fract()
    };
    let mut images: Vec<Rational> = coordinates.iter().map(|c| at(c)).collect();
    images.sort();
    (at(&coordinates[0]), images)
}

#[test]
fn the_points_of_the_line_groups_have_the_positions_printed() {
    // Litvin (2007), Table 3 - 1D, the positions of p1 and pm (≡ p-1): a point of each, the
    // point printed or 1/3 for x, has the printed multiplicity and site symmetry, and its orbit
    // is the printed coordinates.
    let printed = crate::analysis::wyckoff::tests::printed_line_group_positions();
    assert_eq!(printed.len(), LineGroup::ALL.len());
    for (&group, rows) in LineGroup::ALL.iter().zip(&printed) {
        let setting = group.standard_setting();
        for (multiplicity, _, site, coordinates) in rows {
            let (x, expected) = printed_point(coordinates);
            let point = Vector::new([x]);
            let position = setting.wyckoff_position(point).unwrap();
            assert_eq!(
                (position.multiplicity(), position.site_symmetry_symbol()),
                (*multiplicity, site.as_str()),
                "{group:?} {x}"
            );
            let symmetry = setting.site_symmetry(point).unwrap();
            assert_eq!(symmetry.multiplicity, *multiplicity, "{group:?} {x}");
            let mut images: Vec<Rational> = setting
                .orbit(point)
                .unwrap()
                .iter()
                .map(|e| e.image[0])
                .collect();
            images.sort();
            assert_eq!(images, expected, "{group:?} {x}");
        }
    }
}

/// The four space groups of ITA 2006, Part 7, pp. 299, 469, 601, 717, as settings with the
/// oriented symbols of their systems, each with its printed special positions (label, site
/// symbol, the coordinates of the (0,0,0)+ set). Made once for all tests.
/// Each of four space groups: its heading, its setting, and its printed special positions (label,
/// site symbol, coordinates).
pub(crate) type SpaceGroupSettings = Vec<(
    String,
    Of<3, crate::op::NonMagnetic, Vector<Rational, 3>>,
    Vec<(String, String, Vec<String>)>,
)>;

pub(crate) fn space_group_settings() -> SpaceGroupSettings {
    static MADE: OnceLock<SpaceGroupSettings> = OnceLock::new();
    MADE.get_or_init(made).clone()
}

fn made() -> SpaceGroupSettings {
    space_groups()
        .into_iter()
        .zip(printed_special_positions())
        .zip(SYSTEMS)
        .map(|((group, (heading, printed)), system)| {
            assert_eq!(heading, group.heading);
            let law = AffineLaw::new(TranslationLattice::full());
            let all = Group::from_elements(law, &group.ops, group.ops.len()).unwrap();
            let affine: &'static AffineSetting<3> = Box::leak(Box::new(AffineSetting {
                generators: group.ops.clone().into(),
                point_group_map: PointGroupMap::of(all.elements()),
                change: crate::basis::CoordinateChange::identity(),
                group: all,
                centring: group.centring.clone().into(),
                descriptions: OnceLock::new(),
                elements: OnceLock::new(),
                positions: OnceLock::new(),
                asymmetric_unit: OnceLock::new(),
            }));
            let of = Of::from_affine(affine, || Conventions {
                symbol: Symbol::oriented(system, SetOrder::Kind),
                letters: Letters::Rule,
                first: Vec::new(),
            });
            (group.heading.clone(), of, printed)
        })
        .collect()
}

#[test]
fn the_special_points_of_four_space_groups_have_the_positions_and_orbits_printed() {
    // ITA 2006, Part 7, pp. 299, 469, 601, 717: each printed special position, its first
    // coordinates at generic values of the parameters, lies in a position of the multiplicity
    // and site symbol printed, with the site symmetry of that multiplicity, and its orbit holds
    // the printed coordinates of the (0,0,0)+ set at the same values.
    let parameters = [r(1, 17), r(3, 23), r(7, 29)];
    let at = |text: &str| -> Vector<Rational, 3> {
        let c: Coordinates<3> = text.parse().unwrap();
        Vector::new(std::array::from_fn(|i| {
            (0..3).fold(c.constant[i], |sum, j| {
                let term = Rational::try_from(c.linear.rows()[i][j])
                    .unwrap()
                    .checked_mul(parameters[j])
                    .unwrap();
                sum.checked_add(term).unwrap()
            })
        }))
    };
    let modulo = |x: Vector<Rational, 3>| {
        x.map(|c| {
            c.checked_sub(Rational::try_from(c.floor()).unwrap())
                .unwrap()
        })
    };
    for (name, of, printed) in space_group_settings() {
        for (label, site, coordinates) in printed {
            let multiplicity: usize = label[..label.len() - 1].parse().unwrap();
            let point = at(&coordinates[0]);
            let placed = point.locate(of, Tolerance::default()).unwrap();
            let position = &of.wyckoff_positions()[placed.position];
            assert_eq!(
                (position.multiplicity(), position.site_symmetry_symbol()),
                (multiplicity, site.as_str()),
                "{name} {label}"
            );
            assert_eq!(
                of.group().order() / placed.operations.len(),
                multiplicity,
                "{name} {label}"
            );
            let orbit: Vec<Vector<Rational, 3>> = point
                .orbit_in(of, Tolerance::default())
                .unwrap()
                .into_iter()
                .map(|e| e.image)
                .collect();
            assert_eq!(orbit.len(), multiplicity, "{name} {label}");
            for text in &coordinates {
                assert!(orbit.contains(&modulo(at(text))), "{name} {label} {text}");
            }
        }
    }
}

/// A printed coordinate triplet at the values `parameters` of x, y, z.
fn printed_at(text: &str, parameters: [Rational; 3]) -> Vector<Rational, 3> {
    let c: Coordinates<3> = text.parse().unwrap();
    Vector::new(std::array::from_fn(|i| {
        (0..3).fold(c.constant[i], |sum, j| {
            let term = Rational::try_from(c.linear.rows()[i][j])
                .unwrap()
                .checked_mul(parameters[j])
                .unwrap();
            sum.checked_add(term).unwrap()
        })
    }))
}

#[test]
fn a_point_in_floating_point_near_a_printed_special_position_of_a_space_group_lies_on_it() {
    // ITA 2006, Part 7, pp. 299, 469, 601, 717: each printed special position at generic values of
    // its parameters, moved by less than 10⁻⁶ per coordinate, lies in a position of the
    // multiplicity and site symbol printed at the default tolerance; the point set onto it is
    // fixed by its site symmetry, and a point position gives back its printed point. At a
    // tolerance below the move the point lies in the general position.
    let parameters = [r(1, 17), r(3, 23), r(7, 29)];
    let moves = [[3e-7, -2e-7, 1e-7], [-4e-7, 5e-7, -6e-7]];
    for (name, of, printed) in space_group_settings() {
        for (label, site, coordinates) in printed {
            let multiplicity: usize = label[..label.len() - 1].parse().unwrap();
            let exact = printed_at(&coordinates[0], parameters);
            let point_position = !coordinates[0].contains(['x', 'y', 'z']);
            for m in moves {
                let p: Vector<f64, 3> =
                    Vector::new(std::array::from_fn(|i| exact[i].to_f64() + m[i]));
                let placed = p.locate(of, Tolerance::default()).unwrap();
                let position = &of.wyckoff_positions()[placed.position];
                assert_eq!(
                    (position.multiplicity(), position.site_symmetry_symbol()),
                    (multiplicity, site.as_str()),
                    "{name} {label} {m:?}"
                );
                for (&i, t) in placed.operations.iter().zip(&placed.translations) {
                    let image = of.operations()[i].point(placed.point).unwrap();
                    for k in 0..3 {
                        #[allow(clippy::cast_precision_loss)]
                        let moved = image[k] + t[k] as f64;
                        assert!(
                            (moved - placed.point[k]).abs() < 1e-12,
                            "{name} {label} {i}"
                        );
                    }
                }
                if point_position {
                    for k in 0..3 {
                        let printed = exact[k].fract().to_f64();
                        assert!((placed.point[k] - printed).abs() < 1e-15, "{name} {label}");
                    }
                }
                let general = p
                    .locate(of, Tolerance::<Points>::new(1e-8).unwrap())
                    .unwrap();
                assert_eq!(general.position, 0, "{name} {label} {m:?}");
                let orbit = p.orbit_in(of, Tolerance::default()).unwrap();
                assert_eq!(orbit.len(), multiplicity, "{name} {label}");
            }
        }
    }
}

#[test]
fn a_point_of_a_line_group_in_floating_point_is_set_onto_its_reflection_point() {
    // pm (Litvin (2007), Table 3 - 1D): the reflection points of its special positions, 0 and
    // 1/2, hold the site symmetry m; a point within the tolerance of one, on either side and
    // modulo 1, is set onto it; 1/3 of the general position stays.
    let pm = LineGroup::Pm.standard_setting();
    let k = LineGroup::ALL
        .iter()
        .position(|&g| g == LineGroup::Pm)
        .unwrap();
    let mut cases: Vec<(f64, f64, usize)> = Vec::new();
    for (multiplicity, _, _, coordinates) in
        &crate::analysis::wyckoff::tests::printed_line_group_positions()[k]
    {
        match coordinates[0].parse::<Rational>() {
            Ok(p) => {
                let p = p.to_f64();
                for x in [p + 1e-7, p - 1e-7, p + 1.0 - 1e-7] {
                    cases.push((x, p, *multiplicity));
                }
            }
            Err(_) => cases.push((1.0 / 3.0, 1.0 / 3.0, *multiplicity)),
        }
    }
    assert_ne!(cases, []);
    for (x, point, multiplicity) in cases {
        let site = pm
            .site_symmetry_with(Vector::new([x]), Tolerance::default())
            .unwrap();
        assert_eq!(site.site, Vector::new([point]), "{x}");
        assert_eq!(site.multiplicity, multiplicity, "{x}");
        let position = pm
            .wyckoff_position_with(Vector::new([x]), Tolerance::default())
            .unwrap();
        assert_eq!(position.multiplicity(), multiplicity, "{x}");
        let orbit = pm
            .orbit_with(Vector::new([x]), Tolerance::default())
            .unwrap();
        assert_eq!(orbit.len(), multiplicity, "{x}");
    }
}

mod chosen;
mod magnetic;

//! The site symmetry, orbit and Wyckoff position of a point fit together, exactly and in floating
//! point, and bad input is refused.

use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::error::Error;
use crate::math::{Rational, Vector};
use crate::tolerances::{Points, Tolerance};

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
        let setting = group.default_setting();
        let ops = setting.operations();
        for x in grid() {
            let site = setting.site_symmetry(x).unwrap();
            assert_eq!(site.point, x);
            assert_eq!(site.operations.len(), site.translations.len());
            for (&i, t) in site.operations.iter().zip(&site.translations) {
                let image = ops[i].point(&x).unwrap();
                let t = Vector::new(t.components().map(|v| Rational::integer(v).unwrap()));
                assert_eq!(image.checked_add(&t).unwrap(), x, "{group:?} {x:?} {i}");
            }
            assert_eq!(site.multiplicity * site.operations.len(), ops.len());
            assert_eq!(site.general, site.operations == [0]);
        }
    }
}

#[test]
fn the_orbit_has_one_entry_per_coset_and_the_multiplicity_of_its_position() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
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
        let setting = group.default_setting();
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
    let p4mm = PlaneGroup::P4mm.default_setting();
    let inside = p4mm.site_symmetry(Vector::new([r(1, 3), r(2, 3)])).unwrap();
    let outside = p4mm
        .site_symmetry(Vector::new([r(-5, 3), r(17, 3)]))
        .unwrap();
    assert_eq!(inside, outside);
    let far = p4mm.site_symmetry(Vector::new([2.5, -7.0])).unwrap();
    assert_eq!(far.point, Vector::new([0.5, 0.0]));
    assert_eq!(far.multiplicity, 2);
    // Beyond 2⁵³ a double is an integer: the point is the origin.
    let huge = p4mm.site_symmetry(Vector::new([1e300, -3e17])).unwrap();
    assert_eq!(huge.point, Vector::new([0.0, 0.0]));
    assert_eq!(huge.multiplicity, 1);
    // A number just below 0 is 0 modulo the lattice, not 1.
    let below = p4mm.site_symmetry(Vector::new([-1e-17, -5e-324])).unwrap();
    assert_eq!(below.point, Vector::new([0.0, 0.0]));
}

#[test]
fn a_coordinate_that_is_not_finite_is_refused() {
    let p2 = PlaneGroup::P2.default_setting();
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
    let p2gg = PlaneGroup::P2gg.default_setting();
    let site = p2gg.site_symmetry(x).unwrap();
    assert!(site.general);
    assert!(matches!(p2gg.orbit(x), Err(Error::Overflow { .. })));
    // In p2 the images of the general point x fit; a point on the twofold point 1/2,1/2 with
    // large numbers in its coordinates is special.
    let p2 = PlaneGroup::P2.default_setting();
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
    let p2mg = PlaneGroup::P2mg.default_setting();
    let orbit = p2mg.orbit(x).unwrap();
    assert_eq!(orbit.len(), p2mg.site_symmetry(x).unwrap().multiplicity);
    assert!(
        orbit.iter().any(|e| e.image[0] == r(d / 2 - 1, d)),
        "{orbit:?}"
    );
}

#[test]
fn the_tolerance_decides_which_element_holds_a_point() {
    let pm = PlaneGroup::Pm.default_setting();
    let near = Vector::new([0.012, 0.3]);
    let at = |t: f64| pm.site_symmetry_with(near, Tolerance::<Points>::new(t).unwrap());
    // 0.012 from the mirror line 0,y: on it at 0.02, although its image is 0.024 away.
    let on = at(0.02).unwrap();
    assert_eq!(on.point, Vector::new([0.0, 0.3]));
    assert_eq!(on.multiplicity, 1);
    let off = at(0.005).unwrap();
    assert_eq!(off.point, near);
    assert!(off.general);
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
    let p4mm = PlaneGroup::P4mm.default_setting();
    let tolerance = Tolerance::<Points>::new(0.02).unwrap();
    // Near 1/2,0 (2mm., multiplicity 2) and on the line x,0 (multiplicity 4): the point wins.
    let p = Vector::new([0.51, 0.008]);
    let position = p4mm.wyckoff_position_with(p, tolerance).unwrap();
    assert_eq!((position.letter(), position.multiplicity()), ('c', 2));
    // 0.012 from the line x,0 (d) and 0.019 from x,x (f), both of multiplicity 4 and 0.05 from
    // the origin: the nearer line, although f comes first in ITA's order.
    let q = Vector::new([0.05, 0.012]);
    let position = p4mm.wyckoff_position_with(q, tolerance).unwrap();
    assert_eq!(position.letter(), 'd');
    let orbit = p4mm.orbit_with(q, tolerance).unwrap();
    assert_eq!(orbit[0].image, Vector::new([0.05, 0.0]));
    assert_eq!(orbit.len(), 4);
    // Exactly 1/64 from both lines: the first in ITA's order, x,x, onto which both coordinates
    // move by 1/64.
    let tie = Vector::new([3.0 / 64.0, 1.0 / 64.0]);
    let site = p4mm.site_symmetry_with(tie, tolerance).unwrap();
    assert_eq!(
        p4mm.wyckoff_position_with(tie, tolerance).unwrap().letter(),
        'f'
    );
    assert_eq!(site.point, Vector::new([1.0 / 32.0, 1.0 / 32.0]));
}

#[test]
fn the_origin_has_the_site_symmetry_of_its_position() {
    assert_eq!(PlaneGroup::P4gm.origin_site_symmetry(), "4..");
    assert_eq!(PlaneGroup::Pg.origin_site_symmetry(), "1");
    assert_eq!(PlaneGroup::C2mm.origin_site_symmetry(), "2mm");
    assert_eq!(PlaneGroup::P31m.origin_site_symmetry(), "3.m");
}

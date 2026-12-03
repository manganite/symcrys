//! A Cartesian direction on a setting is decided as the lattice direction it is: for every setting
//! of every crystal class and magnetic point group, a lattice direction [uvw] taken to Cartesian
//! coordinates, B·[uvw], has the site symmetry, orbit and Wyckoff position of [uvw]; moved by less
//! than the tolerance it keeps them. Where the basis is the identity, B·[uvw] is exact and this
//! holds at tolerances below every internal constant too; in hexagonal axes B·[uvw] is rounded, by
//! about 10⁻¹⁶, so that the tolerance must exceed the rounding.

use symcrys_next::magnetic::MagneticPointGroup;
use symcrys_next::{CatalogueKey, CrystalClass, Directions, Tolerance, Uvw, Vector};

fn directions() -> Vec<[i64; 3]> {
    let mut out = Vec::new();
    for u in -2..=2_i64 {
        for v in -2..=2_i64 {
            for w in -2..=2_i64 {
                if [u, v, w] != [0, 0, 0] {
                    out.push([u, v, w]);
                }
            }
        }
    }
    out
}

/// B·[uvw], the Cartesian direction of a lattice direction, moved by `delta` along a fixed
/// direction off every symmetry element of a crystallographic point group.
fn cartesian(basis: &symcrys_next::Matrix<f64, 3>, uvw: [i64; 3], delta: f64) -> Vector<f64, 3> {
    let b = basis.rows();
    #[allow(clippy::cast_precision_loss)]
    let v: [f64; 3] = std::array::from_fn(|i| (0..3).map(|k| b[i][k] * uvw[k] as f64).sum());
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let off = [0.123, -0.456, 0.789];
    Vector::new(std::array::from_fn(|i| v[i] / n + delta * off[i]))
}

#[test]
fn a_lattice_direction_in_cartesian_coordinates_is_decided_as_the_lattice_direction() {
    let mut compared = 0;
    for &c in CrystalClass::ALL {
        for s in c.settings() {
            let b = s.lattice_basis();
            let exact = b == symcrys_next::Matrix::identity();
            let tolerances: &[f64] = if exact {
                &[f64::MIN_POSITIVE, 1e-12, 1e-5, 1e-3]
            } else {
                &[1e-12, 1e-5, 1e-3]
            };
            for uvw in directions() {
                let on = s.site_symmetry(Uvw(uvw)).unwrap();
                let position = s.wyckoff_position(Uvw(uvw)).unwrap();
                let orbit_len = s.orbit(Uvw(uvw)).unwrap().len();
                for &t in tolerances {
                    let tolerance = Tolerance::<Directions>::new(t).unwrap();
                    // On it, and moved by a tenth of the tolerance where that is a number.
                    for delta in [0.0, t / 10.0] {
                        let v = cartesian(&b, uvw, delta);
                        let site = s.site_symmetry_with(v, tolerance).unwrap();
                        assert_eq!(site.operations, on.operations, "{c:?} {uvw:?} {t}");
                        assert_eq!(site.multiplicity, on.multiplicity);
                        assert_eq!(s.orbit_with(v, tolerance).unwrap().len(), orbit_len);
                        assert_eq!(s.wyckoff_position_with(v, tolerance).unwrap(), position);
                        compared += 1;
                    }
                }
            }
        }
    }
    // 50 settings, 124 directions, 3 or 4 tolerances, twice each.
    assert!(compared > 50 * 124 * 3 * 2, "{compared}");
}

#[test]
fn a_magnetic_setting_decides_a_cartesian_direction_as_its_crystal_class() {
    let tolerance = Tolerance::<Directions>::default();
    for &g in MagneticPointGroup::ALL {
        for s in g.settings() {
            let b = s.lattice_basis();
            let c = s.class_setting();
            for uvw in directions() {
                let v = cartesian(&b, uvw, 0.0);
                let ours = s.site_symmetry_with(v, tolerance).unwrap();
                assert_eq!(
                    ours.operations,
                    s.site_symmetry(Uvw(uvw)).unwrap().operations
                );
                assert_eq!(
                    s.orbit_with(v, tolerance).unwrap().len(),
                    s.orbit(Uvw(uvw)).unwrap().len()
                );
                assert_eq!(
                    ours.direction,
                    c.site_symmetry_with(v, tolerance).unwrap().direction
                );
            }
        }
    }
}

#[test]
fn a_direction_beyond_the_tolerance_from_an_element_is_general_and_bad_input_is_refused() {
    let mmm = CrystalClass::Mmm.default_setting();
    let near = Vector::new([2e-5, 0.0, 1.0]);
    let small = Tolerance::<Directions>::new(1e-5).unwrap();
    let large = Tolerance::<Directions>::new(1e-4).unwrap();
    // Off the twofold axis along z by 2·10⁻⁵, in the mirror y = 0.
    assert_eq!(
        mmm.site_symmetry_with(near, small)
            .unwrap()
            .operations
            .len(),
        2
    );
    assert_eq!(
        mmm.site_symmetry_with(near, large)
            .unwrap()
            .operations
            .len(),
        4
    );
    assert_eq!(
        mmm.wyckoff_position_with(near, large)
            .unwrap()
            .multiplicity(),
        2
    );
    for bad in [
        [0.0, 0.0, 0.0],
        [f64::NAN, 0.0, 1.0],
        [f64::INFINITY, 0.0, 0.0],
    ] {
        assert!(
            mmm.site_symmetry_with(Vector::new(bad), small).is_err(),
            "{bad:?}"
        );
        assert!(
            mmm.wyckoff_position_with(Vector::new(bad), small).is_err(),
            "{bad:?}"
        );
        assert!(mmm.orbit_with(Vector::new(bad), small).is_err(), "{bad:?}");
    }
}

//! A Cartesian direction under the Cartesian group of a setting (`Setting::cartesian_group`) is
//! decided as the lattice direction it is, exhaustively over every setting of the crystal classes
//! and the magnetic point groups: a lattice direction [uvw] taken to Cartesian coordinates,
//! B·[uvw], has the site symmetry and orbit of [uvw], and so has the direction moved by less than
//! the tolerance; moved by more than the tolerance, on a setting of a crystal class, it has those
//! that a caller's Cartesian group of the same operations gives. Where B·[uvw] is exact (a basis that is the identity, or a direction such
//! as the c axis), this holds at tolerances below every internal constant too; in hexagonal axes
//! B·[uvw] is otherwise rounded, by about 10⁻¹⁶, and the tolerance must exceed the rounding.

use symcrys_next::crystal_classes::CrystalClass;
use symcrys_next::magnetic_point_groups::MagneticPointGroup;
use symcrys_next::{CartesianGroup, CatalogueKey, Directions, Matrix, Tolerance, Uvw, Vector};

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

/// A direction off every symmetry element of a crystallographic point group.
const OFF: [f64; 3] = [0.123, -0.456, 0.789];

/// B·v and the unit vector along it.
fn unit(basis: &Matrix<f64, 3>, v: [f64; 3]) -> [f64; 3] {
    let b = basis.rows();
    let w: [f64; 3] = std::array::from_fn(|i| (0..3).map(|k| b[i][k] * v[k]).sum());
    let n = w.iter().map(|x| x * x).sum::<f64>().sqrt();
    w.map(|x| x / n)
}

#[allow(clippy::cast_precision_loss)]
fn float(uvw: [i64; 3]) -> [f64; 3] {
    uvw.map(|x| x as f64)
}

/// The unit vector of B·[uvw] moved by `delta` along [`OFF`].
fn cartesian(basis: &Matrix<f64, 3>, uvw: [i64; 3], delta: f64) -> Vector<f64, 3> {
    let u = unit(basis, float(uvw));
    Vector::new(std::array::from_fn(|i| u[i] + delta * OFF[i]))
}

/// Whether B·[uvw] is exact: a basis that is the identity, or a direction along c.
fn exact(basis: &Matrix<f64, 3>, uvw: [i64; 3]) -> bool {
    *basis == Matrix::identity() || (uvw[0] == 0 && uvw[1] == 0)
}

fn close(a: &Vector<f64, 3>, b: [f64; 3]) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1e-12)
}

#[test]
fn a_lattice_direction_in_cartesian_coordinates_is_decided_as_the_lattice_direction() {
    let mut compared = 0;
    for &c in CrystalClass::ALL {
        for s in c.settings() {
            let b = s.lattice_basis();
            for uvw in directions() {
                let on = s.site_symmetry(Uvw(uvw)).unwrap();
                let orbit = s.orbit(Uvw(uvw)).unwrap();
                let tolerances: &[f64] = if exact(&b, uvw) {
                    &[f64::MIN_POSITIVE, 1e-300, 1e-12, 1e-5, 1e-3]
                } else {
                    &[1e-12, 1e-5, 1e-3]
                };
                for &t in tolerances {
                    let tolerance = Tolerance::<Directions>::new(t).unwrap();
                    // On it, and moved by a tenth of the tolerance where that is a number.
                    for delta in [0.0, t / 10.0] {
                        let v = cartesian(&b, uvw, delta);
                        let site = s
                            .cartesian_group()
                            .site_symmetry_with(&v, tolerance)
                            .unwrap();
                        assert_eq!(site.operations, on.operations, "{c:?} {uvw:?} {t}");
                        assert_eq!(site.multiplicity, on.multiplicity);
                        let cartesian_orbit =
                            s.cartesian_group().orbit_with(&v, tolerance).unwrap();
                        assert_eq!(cartesian_orbit.len(), orbit.len());
                        for (entry, lattice) in cartesian_orbit.iter().zip(&orbit) {
                            assert_eq!(entry.operations, lattice.operations, "{c:?} {uvw:?}");
                            // On the direction the images are those of [uvw]; moved off it, a
                            // general direction keeps its offset.
                            if delta == 0.0 {
                                let image = unit(&b, float(lattice.image.0));
                                assert!(close(&entry.image, image), "{c:?} {uvw:?}");
                            }
                        }
                        compared += 1;
                    }
                }
            }
        }
    }
    assert!(compared > 50 * 124 * 3 * 2, "{compared}");
}

#[test]
fn beyond_the_tolerance_a_setting_answers_as_a_caller_s_group_of_its_operations() {
    // The orbit of a Cartesian direction on a setting is that of a caller's group of the
    // operations.
    // Moved by ten times the tolerance from B·[uvw]: the site symmetry and orbit of a caller's
    // Cartesian group of the same operations, made exact without any deviation.
    let t = 1e-4;
    let tolerance = Tolerance::<Directions>::new(t).unwrap();
    for &c in CrystalClass::ALL {
        for s in c.settings() {
            let group = CartesianGroup::new(s.cartesian_operations()).unwrap();
            assert_eq!(group.operator_deviation(), 0.0, "{c:?}");
            let b = s.lattice_basis();
            for uvw in directions() {
                for delta in [t / 10.0, 10.0 * t] {
                    let v = cartesian(&b, uvw, delta);
                    let ours = s
                        .cartesian_group()
                        .site_symmetry_with(&v, tolerance)
                        .unwrap();
                    assert_eq!(
                        ours,
                        group.site_symmetry_with(&v, tolerance).unwrap(),
                        "{c:?}"
                    );
                    assert_eq!(
                        s.cartesian_group().orbit_with(&v, tolerance).unwrap(),
                        group.orbit_with(&v, tolerance).unwrap()
                    );
                }
                // Ten times the tolerance off: the site symmetry is that of the direction off
                // every element, a subgroup of that of [uvw].
                let far = s
                    .cartesian_group()
                    .site_symmetry_with(&cartesian(&b, uvw, 10.0 * t), tolerance)
                    .unwrap();
                let on = s.site_symmetry(Uvw(uvw)).unwrap();
                assert!(far.operations.iter().all(|i| on.operations.contains(i)));
            }
        }
    }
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
                let ours = s
                    .cartesian_group()
                    .site_symmetry_with(&v, tolerance)
                    .unwrap();
                assert_eq!(
                    ours.operations,
                    s.site_symmetry(Uvw(uvw)).unwrap().operations
                );
                assert_eq!(
                    ours.direction,
                    c.cartesian_group()
                        .site_symmetry_with(&v, tolerance)
                        .unwrap()
                        .direction
                );
                let orbit = s.orbit(Uvw(uvw)).unwrap();
                let cartesian_orbit = s.cartesian_group().orbit_with(&v, tolerance).unwrap();
                assert_eq!(cartesian_orbit.len(), orbit.len());
                for (entry, lattice) in cartesian_orbit.iter().zip(&orbit) {
                    assert_eq!(entry.operations, lattice.operations, "{g:?} {uvw:?}");
                }
            }
        }
    }
}

#[test]
fn a_direction_beyond_the_tolerance_from_an_axis_keeps_the_mirror_it_lies_in() {
    let mmm = CrystalClass::Mmm.default_setting();
    let near = Vector::new([2e-5, 0.0, 1.0]);
    let small = Tolerance::<Directions>::new(1e-5).unwrap();
    let large = Tolerance::<Directions>::new(1e-4).unwrap();
    // Off the twofold axis along z by 2·10⁻⁵, in the mirror y = 0.
    assert_eq!(
        mmm.cartesian_group()
            .site_symmetry_with(&near, small)
            .unwrap()
            .operations
            .len(),
        2
    );
    assert_eq!(
        mmm.cartesian_group()
            .site_symmetry_with(&near, large)
            .unwrap()
            .operations
            .len(),
        4
    );
    assert_eq!(
        mmm.cartesian_group()
            .site_symmetry_with(&near, large)
            .unwrap()
            .multiplicity,
        2
    );
}

#[test]
fn zero_and_non_finite_directions_are_refused_and_extreme_ones_decided() {
    let mmm = CrystalClass::Mmm.default_setting();
    let small = Tolerance::<Directions>::new(1e-5).unwrap();
    for bad in [
        [0.0, 0.0, 0.0],
        [f64::NAN, 0.0, 1.0],
        [f64::INFINITY, 0.0, 0.0],
    ] {
        assert!(
            mmm.cartesian_group()
                .site_symmetry_with(&Vector::new(bad), small)
                .is_err(),
            "{bad:?}"
        );
        assert!(
            mmm.cartesian_group()
                .orbit_with(&Vector::new(bad), small)
                .is_err(),
            "{bad:?}"
        );
    }
    // 10²⁰⁰, f64::MAX, 10⁻²⁰⁰ and a subnormal along z: the twofold axis; a general direction
    // scaled by 10²⁰⁰ or 10⁻²⁰⁰ (a subnormal scale would round its components to zero): general.
    for scale in [1e200, f64::MAX, 1e-200, 5e-324] {
        let axis = mmm
            .cartesian_group()
            .site_symmetry_with(&Vector::new([0.0, 0.0, scale]), small)
            .unwrap();
        assert_eq!(axis.operations.len(), 4, "{scale}");
        assert_eq!(axis.direction, Vector::new([0.0, 0.0, 1.0]));
        let general = mmm
            .cartesian_group()
            .site_symmetry_with(
                &Vector::new(OFF.map(|x| x * scale.clamp(1e-200, 1e200))),
                small,
            )
            .unwrap();
        assert!(general.general, "{scale}");
        assert_eq!(axis.multiplicity, 2, "{scale}");
    }
}

#[test]
fn a_direction_far_from_an_axis_by_a_tiny_amount_is_not_set_onto_it() {
    // [10⁻²⁰⁰, 0, 1] is 10⁻²⁰⁰ from the twofold axis along z: at the least normal tolerance it is
    // not on the axis but in the mirror y = 0, although the square of its distance underflows.
    let mmm = CrystalClass::Mmm.default_setting();
    let tiny = Tolerance::<Directions>::new(f64::MIN_POSITIVE).unwrap();
    let site = mmm
        .cartesian_group()
        .site_symmetry_with(&Vector::new([1e-200, 0.0, 1.0]), tiny)
        .unwrap();
    assert_eq!((site.operations.len(), site.multiplicity), (2, 4));
    let large = Tolerance::<Directions>::new(1e-199).unwrap();
    let on = mmm
        .cartesian_group()
        .site_symmetry_with(&Vector::new([1e-200, 0.0, 1.0]), large)
        .unwrap();
    assert_eq!((on.operations.len(), on.multiplicity), (4, 2));
}

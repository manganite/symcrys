//! A Cartesian direction under the Cartesian group of a setting (`Setting::cartesian_group`) is
//! decided as the lattice direction it is, exhaustively over every setting of the crystal classes
//! and the magnetic point groups: a lattice direction [uvw] taken to Cartesian coordinates,
//! B·[uvw], has the site symmetry and orbit of [uvw], and so has the direction moved by less than
//! the tolerance; moved by more than the tolerance, on a setting of a crystal class, it has those
//! that a caller's Cartesian group of the same operations gives. Where B·[uvw] is exact (a basis that is the identity, or a direction such
//! as the c axis), this holds at tolerances below every internal constant too; in hexagonal axes
//! B·[uvw] is otherwise rounded, by about 10⁻¹⁶, and the tolerance must exceed the rounding.

use symcrys::crystal_classes::CrystalClass;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{
    CartesianGroup, CatalogueKey, Directions, Error, Matrix, PointOp, Rational, TimeReversal,
    Tolerance, Uvw, Vector,
};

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
            let b = *s.lattice_basis().basis();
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
                            .site_symmetry_with(v, tolerance)
                            .unwrap();
                        assert_eq!(site.operations, on.operations, "{c:?} {uvw:?} {t}");
                        assert_eq!(site.multiplicity, on.multiplicity);
                        let cartesian_orbit = s.cartesian_group().orbit_with(v, tolerance).unwrap();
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
            let b = *s.lattice_basis().basis();
            for uvw in directions() {
                for delta in [t / 10.0, 10.0 * t] {
                    let v = cartesian(&b, uvw, delta);
                    let ours = s
                        .cartesian_group()
                        .site_symmetry_with(v, tolerance)
                        .unwrap();
                    assert_eq!(
                        ours,
                        group.site_symmetry_with(v, tolerance).unwrap(),
                        "{c:?}"
                    );
                    assert_eq!(
                        s.cartesian_group().orbit_with(v, tolerance).unwrap(),
                        group.orbit_with(v, tolerance).unwrap()
                    );
                }
                // Ten times the tolerance off: the site symmetry is that of the direction off
                // every element, a subgroup of that of [uvw].
                let far = s
                    .cartesian_group()
                    .site_symmetry_with(cartesian(&b, uvw, 10.0 * t), tolerance)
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
            let b = *s.lattice_basis().basis();
            let c = s.family_group_map().setting();
            for uvw in directions() {
                let v = cartesian(&b, uvw, 0.0);
                let ours = s
                    .cartesian_group()
                    .site_symmetry_with(v, tolerance)
                    .unwrap();
                assert_eq!(
                    ours.operations,
                    s.site_symmetry(Uvw(uvw)).unwrap().operations
                );
                assert_eq!(
                    ours.site,
                    c.cartesian_group()
                        .site_symmetry_with(v, tolerance)
                        .unwrap()
                        .site
                );
                let orbit = s.orbit(Uvw(uvw)).unwrap();
                let cartesian_orbit = s.cartesian_group().orbit_with(v, tolerance).unwrap();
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
    let mmm = CrystalClass::Mmm.standard_setting();
    let near = Vector::new([2e-5, 0.0, 1.0]);
    let small = Tolerance::<Directions>::new(1e-5).unwrap();
    let large = Tolerance::<Directions>::new(1e-4).unwrap();
    // Off the twofold axis along z by 2·10⁻⁵, in the mirror y = 0.
    assert_eq!(
        mmm.cartesian_group()
            .site_symmetry_with(near, small)
            .unwrap()
            .operations
            .len(),
        2
    );
    assert_eq!(
        mmm.cartesian_group()
            .site_symmetry_with(near, large)
            .unwrap()
            .operations
            .len(),
        4
    );
    assert_eq!(
        mmm.cartesian_group()
            .site_symmetry_with(near, large)
            .unwrap()
            .multiplicity,
        2
    );
}

#[test]
fn zero_and_non_finite_directions_are_refused_and_extreme_ones_decided() {
    let mmm = CrystalClass::Mmm.standard_setting();
    let small = Tolerance::<Directions>::new(1e-5).unwrap();
    for bad in [
        [0.0, 0.0, 0.0],
        [f64::NAN, 0.0, 1.0],
        [f64::INFINITY, 0.0, 0.0],
    ] {
        assert!(
            mmm.cartesian_group()
                .site_symmetry_with(Vector::new(bad), small)
                .is_err(),
            "{bad:?}"
        );
        assert!(
            mmm.cartesian_group()
                .orbit_with(Vector::new(bad), small)
                .is_err(),
            "{bad:?}"
        );
    }
    // 10²⁰⁰, f64::MAX, 10⁻²⁰⁰ and a subnormal along z: the twofold axis; a general direction
    // scaled by 10²⁰⁰ or 10⁻²⁰⁰ (a subnormal scale would round its components to zero): general.
    for scale in [1e200, f64::MAX, 1e-200, 5e-324] {
        let axis = mmm
            .cartesian_group()
            .site_symmetry_with(Vector::new([0.0, 0.0, scale]), small)
            .unwrap();
        assert_eq!(axis.operations.len(), 4, "{scale}");
        assert_eq!(axis.site, Vector::new([0.0, 0.0, 1.0]));
        let general = mmm
            .cartesian_group()
            .site_symmetry_with(
                Vector::new(OFF.map(|x| x * scale.clamp(1e-200, 1e200))),
                small,
            )
            .unwrap();
        assert!(general.is_general, "{scale}");
        assert_eq!(axis.multiplicity, 2, "{scale}");
    }
}

#[test]
fn a_direction_far_from_an_axis_by_a_tiny_amount_is_not_set_onto_it() {
    // [10⁻²⁰⁰, 0, 1] is 10⁻²⁰⁰ from the twofold axis along z: at the least normal tolerance it is
    // not on the axis but in the mirror y = 0, although the square of its distance underflows.
    let mmm = CrystalClass::Mmm.standard_setting();
    let tiny = Tolerance::<Directions>::new(f64::MIN_POSITIVE).unwrap();
    let site = mmm
        .cartesian_group()
        .site_symmetry_with(Vector::new([1e-200, 0.0, 1.0]), tiny)
        .unwrap();
    assert_eq!((site.operations.len(), site.multiplicity), (2, 4));
    let large = Tolerance::<Directions>::new(1e-199).unwrap();
    let on = mmm
        .cartesian_group()
        .site_symmetry_with(Vector::new([1e-200, 0.0, 1.0]), large)
        .unwrap();
    assert_eq!((on.operations.len(), on.multiplicity), (4, 2));
}

/// The exact point u,v,w, or u,v of the plane, u of the line, on the direction of the integers.
fn point<const N: usize>(indices: [i64; N]) -> Vector<Rational, N> {
    Vector::new(indices.map(|x| Rational::try_from(x).unwrap()))
}

/// The unit vector of B·`indices`, moved by `delta` along the first components of [`OFF`].
#[allow(clippy::cast_precision_loss)]
fn moved<const N: usize>(basis: &Matrix<f64, N>, indices: [i64; N], delta: f64) -> Vector<f64, N> {
    let b = basis.rows();
    let v: [f64; N] =
        std::array::from_fn(|i| (0..N).map(|k| b[i][k] * indices[k] as f64).sum::<f64>());
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    Vector::new(std::array::from_fn(|i| v[i] / n + delta * OFF[i]))
}

/// The Wyckoff position of a Cartesian direction is that of the exact points on it, on the
/// direction and moved by a tenth of the tolerance: every setting of a family.
macro_rules! positions_of_directions {
    ($keys:expr, $directions:expr, $compared:ident) => {
        for &key in $keys {
            for s in key.settings() {
                let b = *s.lattice_basis().basis();
                for indices in $directions {
                    let expected = s.wyckoff_position(point(indices)).unwrap();
                    for t in [1e-12, 1e-5, 1e-3] {
                        let tolerance = Tolerance::<Directions>::new(t).unwrap();
                        for delta in [0.0, t / 10.0] {
                            let v = moved(&b, indices, delta);
                            let got = s.cartesian_wyckoff_position_with(v, tolerance).unwrap();
                            assert!(
                                std::ptr::eq(got, expected),
                                "{key:?} {indices:?} {t} {delta}"
                            );
                            $compared += 1;
                        }
                    }
                }
            }
        }
    };
}

#[test]
fn the_wyckoff_position_of_a_cartesian_direction_is_that_of_the_points_on_it() {
    let mut compared = 0;
    positions_of_directions!(CrystalClass::ALL, directions(), compared);
    positions_of_directions!(MagneticPointGroup::ALL, directions(), compared);
    let plane = || {
        directions()
            .into_iter()
            .filter(|d| d[2] == 0)
            .map(|[u, v, _]| [u, v])
    };
    positions_of_directions!(PlanePointGroup::ALL, plane(), compared);
    positions_of_directions!(LinePointGroup::ALL, [[1], [-1], [2]], compared);
    assert!(compared > 100_000, "{compared}");
}

/// Whether a group of `operations` holds an element that carries the subgroup of the indices `a`
/// into that of the indices `b` by conjugation.
fn conjugate<T: TimeReversal>(operations: &[PointOp<3, T>], a: &[usize], b: &[usize]) -> bool {
    let subgroup = |indices: &[usize]| -> Vec<PointOp<3, T>> {
        indices.iter().map(|&i| operations[i]).collect()
    };
    let (a, b) = (subgroup(a), subgroup(b));
    a.len() == b.len()
        && operations.iter().any(|g| {
            let back = g.inverse().unwrap();
            a.iter()
                .all(|s| b.contains(&g.compose(s).unwrap().compose(&back).unwrap()))
        })
}

/// The Wyckoff position of a Cartesian direction near an element belongs to the site symmetry
/// found there: the same multiplicity, and groups that an operation carries into each other. Counts
/// in `$differs` the directions that a comparison of coordinates puts elsewhere.
macro_rules! agrees_with_the_site_symmetry {
    ($keys:expr, $differs:ident) => {
        let t = 1e-4;
        let tolerance = Tolerance::<Directions>::new(t).unwrap();
        for &key in $keys {
            for s in key.settings() {
                let b = *s.lattice_basis().basis();
                let to_coordinates = s.lattice_basis().reciprocal().unwrap().transpose();
                for uvw in directions() {
                    for factor in [0.5, 0.8, 0.95, 1.05, 1.2, 1.5, 2.0] {
                        let v = moved(&b, uvw, factor * t);
                        let site = s
                            .cartesian_group()
                            .site_symmetry_with(v, tolerance)
                            .unwrap();
                        let position = s.cartesian_wyckoff_position_with(v, tolerance).unwrap();
                        let what = format!("{key:?} {uvw:?} {factor}");
                        assert_eq!(position.multiplicity(), site.multiplicity, "{what}");
                        let of_position = position.site_symmetry_operations();
                        assert!(
                            conjugate(s.operations(), &site.operations, of_position),
                            "{what}"
                        );
                        // The point at the end of the unit vector, compared by its coordinates.
                        let x = Vector::new(std::array::from_fn(|i| {
                            (0..3).map(|k| to_coordinates[(i, k)] * v[k]).sum::<f64>()
                        }));
                        let by_coordinates = s
                            .wyckoff_position_with(x, Tolerance::new(t).unwrap())
                            .unwrap();
                        $differs += usize::from(by_coordinates.letter() != position.letter());
                    }
                }
            }
        }
    };
}

#[test]
fn the_wyckoff_position_agrees_with_the_site_symmetry_at_every_distance_from_an_element() {
    // Directions at 0.5 to 2 times the tolerance from a mirror plane or an axis, where the distance
    // of the unit vector and that of the coordinates decide differently.
    let mut differs = 0;
    agrees_with_the_site_symmetry!(CrystalClass::ALL, differs);
    assert!(differs > 100, "the two distances differ: {differs}");
    agrees_with_the_site_symmetry!(MagneticPointGroup::ALL, differs);
    assert!(differs > 500, "the two distances differ: {differs}");
}

#[test]
fn the_zero_vector_and_numbers_that_are_not_finite_have_no_position() {
    let s = CrystalClass::Mmm.standard_setting();
    let operation = "Setting::cartesian_wyckoff_position";
    assert_eq!(
        s.cartesian_wyckoff_position(Vector::new([0.0; 3])),
        Err(Error::ZeroVector { operation })
    );
    assert_eq!(
        s.cartesian_wyckoff_position(Vector::new([0.0, f64::NAN, 1.0])),
        Err(Error::NotFinite { operation })
    );
}

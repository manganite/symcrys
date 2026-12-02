use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::error::Error;
use crate::group::AffineGroup;
use crate::lattice::{Hkl, Uvw};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::{Points, Tolerance};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn op(w: [[i64; 2]; 2], t: [Rational; 2]) -> AffineOp<2> {
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

fn catalogue(group: PlaneGroup) -> AffineGroup<2> {
    AffineGroup::new(group.default_setting().operations()).unwrap()
}

#[test]
fn an_exact_point_has_the_site_symmetry_the_catalogue_gives() {
    let thirds = [0, 1, 2].map(|n| r(n, 3));
    let quarters = [0, 1, 2, 3].map(|n| r(n, 4));
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let caller = catalogue(group);
        for x in thirds.iter().chain(&quarters) {
            for y in thirds.iter().chain(&quarters) {
                let p = Vector::new([*x, *y]);
                assert_eq!(
                    caller.site_symmetry(p).unwrap(),
                    setting.site_symmetry(p).unwrap(),
                    "{group:?} {p:?}"
                );
                assert_eq!(caller.orbit(p).unwrap(), setting.orbit(p).unwrap());
            }
        }
    }
}

#[test]
fn a_point_in_floating_point_is_set_onto_the_most_special_element_within_the_tolerance() {
    let p4mm = catalogue(PlaneGroup::P4mm);
    let setting = PlaneGroup::P4mm.default_setting();
    // Near the fourfold point at the origin and near the mirror x,x, at two tolerances.
    for (point, tolerance) in [
        ([1e-7, -2e-7], 1e-5),
        ([0.3 + 1e-7, 0.3], 1e-5),
        ([0.3 + 1e-3, 0.3], 1e-2),
        ([0.3 + 1e-3, 0.3], 1e-5),
        ([0.49, 0.02], 0.05),
    ] {
        let p = Vector::new(point);
        let t = Tolerance::<Points>::new(tolerance).unwrap();
        let caller = p4mm.site_symmetry_with(p, t).unwrap();
        let own = setting.site_symmetry_with(p, t).unwrap();
        assert_eq!(caller.operations, own.operations, "{point:?} {tolerance}");
        assert_eq!(
            caller.translations, own.translations,
            "{point:?} {tolerance}"
        );
        assert_eq!(caller.multiplicity, own.multiplicity);
        for k in 0..2 {
            assert!(
                (caller.point[k] - own.point[k]).abs() < 1e-15,
                "{caller:?} {own:?}"
            );
        }
    }
}

#[test]
fn a_point_near_a_mirror_line_away_from_the_rotation_points_has_the_site_of_the_line() {
    // p4mm: the point 0.3,0.3 + 10⁻⁷ lies on the mirror x,x within the tolerance.
    let site = catalogue(PlaneGroup::P4mm)
        .site_symmetry(Vector::new([0.3 + 1e-7, 0.3]))
        .unwrap();
    assert_eq!(site.operations.len(), 2);
    assert!((site.point[0] - site.point[1]).abs() < 1e-15);
}

#[test]
fn a_direction_and_an_edge_are_moved_by_the_linear_parts_alone() {
    // c2mm: x,y, -x,-y, -x,y, x,-y and the same + (1/2, 1/2).
    let c2mm = catalogue(PlaneGroup::C2mm);
    let site = c2mm.site_symmetry(Uvw([0, 1])).unwrap();
    assert_eq!(site.multiplicity, 2);
    assert_eq!(site.operations.len(), 4);
    assert!(!site.general);
    let orbit = c2mm.orbit(Hkl([1, 1])).unwrap();
    assert_eq!(orbit.len(), 4);
    assert_eq!(orbit.iter().map(|e| e.operations.len()).sum::<usize>(), 8);
    assert_eq!(
        c2mm.site_symmetry(Uvw([0, 0])),
        Err(Error::ZeroVector {
            operation: "site symmetry and orbit"
        })
    );
}

/// The mirror P·diag(−1, 1)·P⁻¹ for P = [[N, N + 1], [N − 1, N]], det P = 1, N = 10⁹: entries of
/// about 2·10¹⁸, whose products need more than 64 bits on the way.
fn sheared_mirror() -> AffineOp<2> {
    let n: i64 = 1_000_000_000;
    // P·m·P⁻¹ with P⁻¹ = [[N, −(N + 1)], [−(N − 1), N]].
    let p = [[n, n + 1], [n - 1, n]];
    let q = [[n, -(n + 1)], [-(n - 1), n]];
    let pm = [[-p[0][0], p[0][1]], [-p[1][0], p[1][1]]];
    let w =
        std::array::from_fn(|i| std::array::from_fn(|j| (0..2).map(|k| pm[i][k] * q[k][j]).sum()));
    op(w, [Rational::ZERO; 2])
}

#[test]
fn a_mirror_with_entries_near_the_end_of_the_integers_gives_the_right_site_symmetry() {
    let n = 1_000_000_000;
    let group = AffineGroup::new(&[sheared_mirror()]).unwrap();
    assert_eq!(group.reduced_operations().len(), 2);
    // The direction P·e₂ lies on the mirror, [1, 0] does not.
    assert_eq!(
        group.site_symmetry(Uvw([n + 1, n])).unwrap().operations,
        [0, 1]
    );
    assert_eq!(group.orbit(Uvw([1, 0])).unwrap().len(), 2);
    // n·x = 0 with n = (N, −(N + 1)) holds for the origin, not for 1/3,1/5.
    assert_eq!(
        group
            .site_symmetry(Vector::new([Rational::ZERO; 2]))
            .unwrap()
            .operations,
        [0, 1]
    );
    let off = Vector::new([r(1, 3), r(1, 5)]);
    assert_eq!(group.site_symmetry(off).unwrap().operations, [0]);
    let orbit = group.orbit(off).unwrap();
    assert_eq!(orbit.len(), 2);
    assert_eq!(
        orbit[1].image,
        group.reduced_operations()[1].point(&off).unwrap().fract()
    );
    // The mirror lines are 1/(2N + 1) apart per coordinate: every point lies within 10⁻⁵ of one.
    let site = group.site_symmetry(Vector::new([0.3, 0.7])).unwrap();
    assert_eq!(site.operations, [0, 1]);
    assert_eq!(site.multiplicity, 1);
}

#[test]
fn a_point_at_the_distance_of_the_tolerance_is_not_within_it() {
    // pm: the point 1/4,0.3 is 1/4 from the mirror lines x = 0 and x = 1/2.
    let pm = catalogue(PlaneGroup::Pm);
    let point = Vector::new([0.25, 0.3]);
    let at = Tolerance::<Points>::new(0.25).unwrap();
    assert!(pm.site_symmetry_with(point, at).unwrap().general);
    let above = Tolerance::<Points>::new(0.250_000_1).unwrap();
    assert!(!pm.site_symmetry_with(point, above).unwrap().general);
    assert!(
        PlaneGroup::Pm
            .default_setting()
            .site_symmetry_with(point, at)
            .unwrap()
            .general
    );
}

use crate::analysis::elements::fixed::FixedSet;
use crate::basis::{Hkl, Uvw};
use crate::catalogue::FriezeGroup;
use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::error::Error;
use crate::group::AffineGroup;
use crate::group::translations::TranslationLattice;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::{CALLER_GROUP_ORDER, Points, Tolerance};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn op(w: [[i64; 2]; 2], t: [Rational; 2]) -> AffineOp<2> {
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

fn catalogue(group: PlaneGroup) -> AffineGroup<2> {
    AffineGroup::new(group.standard_setting().operations()).unwrap()
}

#[test]
fn an_exact_point_has_the_site_symmetry_the_catalogue_gives() {
    let thirds = [0, 1, 2].map(|n| r(n, 3));
    let quarters = [0, 1, 2, 3].map(|n| r(n, 4));
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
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
    let setting = PlaneGroup::P4mm.standard_setting();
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
                (caller.site[k] - own.site[k]).abs() < 1e-15,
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
    assert!((site.site[0] - site.site[1]).abs() < 1e-15);
}

#[test]
fn a_direction_and_an_edge_are_moved_by_the_linear_parts_alone() {
    // c2mm: x,y, -x,-y, -x,y, x,-y and the same + (1/2, 1/2); its point group 2mm.
    let c2mm = catalogue(PlaneGroup::C2mm);
    let map = c2mm.point_group_map();
    assert_eq!(map.operations().len(), 4);
    let site = map.site_symmetry(Uvw([0, 1])).unwrap();
    assert_eq!(site.multiplicity, 2);
    assert_eq!(site.operations, [0, 2]);
    assert!(!site.is_general);
    // The point group answers a direction, with the zero translations of a lattice of rank 0.
    assert_eq!(site.translations, [Vector::zero(); 2]);
    // The operations of the group that fix it: the cosets of x,y and -x,y.
    let fixing: Vec<usize> = site.operations.iter().flat_map(|&i| map.coset(i)).collect();
    assert_eq!(fixing, [0, 4, 2, 6]);
    let orbit = map.orbit(Hkl([1, 1])).unwrap();
    assert_eq!(orbit.len(), 4);
    assert_eq!(orbit.iter().map(|e| e.operations.len()).sum::<usize>(), 4);
    assert_eq!(
        map.site_symmetry(Uvw([0, 0])),
        Err(Error::ZeroVector {
            operation: "PointGroupMap::site_symmetry"
        })
    );
}

#[test]
fn a_list_that_is_not_the_whole_group_is_closed_and_indexed_by_its_reduced_operations() {
    let identity = op([[1, 0], [0, 1]], [Rational::ZERO; 2]);
    let mirror = op([[-1, 0], [0, 1]], [Rational::ZERO; 2]);
    let glide = op([[-1, 0], [0, 1]], [r(1, 2), Rational::ZERO]);
    // The mirror and the glide close with the translation 1/2,0 into four elements modulo ℤ²,
    // which the point group maps onto its two operations, two elements each.
    let group = AffineGroup::new(&[identity, mirror, glide]).unwrap();
    assert!(!group.is_complete());
    assert_eq!(group.reduced_operations().len(), 4);
    let map = group.point_group_map();
    assert_eq!(map.operations().len(), 2);
    assert_eq!(map.site_symmetry(Uvw([0, 1])).unwrap().operations, [0, 1]);
    for (element, &i) in group.reduced_operations().iter().zip(map.correspondence()) {
        assert_eq!(element.linear_part(), map.operations()[i].linear_part());
    }
    assert_eq!(map.coset(0).count() + map.coset(1).count(), 4);
    // A list that repeats an operation is the group of its distinct elements.
    let twofold = op([[-1, 0], [0, -1]], [Rational::ZERO; 2]);
    let group = AffineGroup::new(&[identity, twofold, twofold]).unwrap();
    assert!(!group.is_complete());
    let map = group.point_group_map();
    let site = map.site_symmetry(Uvw([0, 1])).unwrap();
    assert_eq!((site.operations, site.multiplicity), (vec![0], 2));
    // The orbit names each distinct operation once: the twofold rotation given twice is [1]; the
    // identity given twice is one operation, [0].
    assert_eq!(map.orbit(Uvw([0, 1])).unwrap()[1].operations, [1]);
    let twice = AffineGroup::new(&[identity, identity, twofold]).unwrap();
    let map = twice.point_group_map();
    assert_eq!(map.site_symmetry(Uvw([0, 1])).unwrap().operations, [0]);
    assert_eq!(map.correspondence(), [0, 1]);
    // The empty list is the group 1: its identity has the index 0.
    let one = AffineGroup::new(&[]).unwrap();
    let map = one.point_group_map();
    assert_eq!(map.correspondence(), [0]);
    assert_eq!(map.site_symmetry(Uvw([0, 1])).unwrap().operations, [0]);
    assert_eq!(
        one.site_symmetry(Vector::new([r(1, 3), r(1, 5)]))
            .unwrap()
            .operations,
        [0]
    );
    assert_eq!(map.orbit(Hkl([1, 2])).unwrap()[0].operations, [0]);
}

#[test]
fn a_whole_group_of_more_elements_than_the_bound_is_refused() {
    // The 288 operations of 2 with the translations i/12, j/12: a whole group, each element
    // once modulo ℤ², but of more elements than a caller's group may have.
    let twelfths: Vec<Rational> = (0..12).map(|n| r(n, 12)).collect();
    let mut list = Vec::new();
    for w in [[[1, 0], [0, 1]], [[-1, 0], [0, -1]]] {
        for x in &twelfths {
            for y in &twelfths {
                list.push(op(w, [*x, *y]));
            }
        }
    }
    assert_eq!(list.len(), 288);
    assert_eq!(
        AffineGroup::new(&list).map(|_| ()),
        Err(Error::OrderExceeded {
            operation: "AffineGroup::new",
            bound: CALLER_GROUP_ORDER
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
    let map = group.point_group_map();
    assert_eq!(
        map.site_symmetry(Uvw([n + 1, n])).unwrap().operations,
        [0, 1]
    );
    assert_eq!(map.orbit(Uvw([1, 0])).unwrap().len(), 2);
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
        group.reduced_operations()[1].point(off).unwrap().fract()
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
    assert!(pm.site_symmetry_with(point, at).unwrap().is_general);
    let above = Tolerance::<Points>::new(0.250_000_1).unwrap();
    assert!(!pm.site_symmetry_with(point, above).unwrap().is_general);
    assert!(
        PlaneGroup::Pm
            .standard_setting()
            .site_symmetry_with(point, at)
            .unwrap()
            .is_general
    );
}

#[test]
fn a_point_that_is_not_finite_is_refused_and_any_finite_one_is_taken() {
    let p4mm = catalogue(PlaneGroup::P4mm);
    for bad in [
        [f64::NAN, 0.0],
        [0.0, f64::INFINITY],
        [f64::NEG_INFINITY, 1.0],
    ] {
        assert!(matches!(
            p4mm.site_symmetry(Vector::new(bad)),
            Err(Error::NotFinite { .. })
        ));
        assert!(matches!(
            p4mm.orbit(Vector::new(bad)),
            Err(Error::NotFinite { .. })
        ));
    }
    // 10²⁰⁰ is an integer, so the origin, a fourfold point; 10⁻²⁰⁰ and a subnormal number lie
    // within the tolerance of it.
    for point in [[1e200, -1e200], [1e-200, 0.0], [5e-324, -5e-324]] {
        let site = p4mm.site_symmetry(Vector::new(point)).unwrap();
        assert_eq!(site.operations.len(), 8, "{point:?}");
        assert_eq!(site.site, Vector::new([0.0, 0.0]));
        assert_eq!(
            PlaneGroup::P4mm
                .standard_setting()
                .site_symmetry(Vector::new(point))
                .unwrap(),
            site
        );
    }
    // Below a subnormal tolerance a point a subnormal away from the mirror x,0 is general.
    let tiny = Tolerance::<Points>::new(1e-320).unwrap();
    let site = p4mm
        .site_symmetry_with(Vector::new([0.3, 1e-310]), tiny)
        .unwrap();
    assert!(site.is_general);
}

#[test]
fn a_key_and_a_list_agree_on_both_sides_of_the_tolerance() {
    // p3m1: 0.0063,0.9857 lies 0.004 − 1.04·10⁻¹⁷ from the mirror line x,2x (through the origin)
    // for the binary numbers given, so within 0.004 and not within 0.004 − 2·10⁻¹⁷.
    let setting = PlaneGroup::P3m1.standard_setting();
    let caller = catalogue(PlaneGroup::P3m1);
    let point = Vector::new([0.0063, 0.9857]);
    for (tolerance, on) in [
        (0.004, true),
        (0.004 - 2e-17, false),
        (0.005, true),
        (0.003, false),
    ] {
        let t = Tolerance::<Points>::new(tolerance).unwrap();
        let list = caller.site_symmetry_with(point, t).unwrap();
        let key = setting.site_symmetry_with(point, t).unwrap();
        assert_eq!(list, key, "{tolerance}");
        assert_eq!(!list.is_general, on, "{tolerance}");
    }
    // p2: 0.25,0.1 is 1/4 from the twofold points 0,0 and 1/2,0 per coordinate: of the two the
    // least, for the key and the list alike.
    let p2 = PlaneGroup::P2.standard_setting();
    let point = Vector::new([0.25, 0.1]);
    let t = Tolerance::<Points>::new(0.3).unwrap();
    let list = catalogue(PlaneGroup::P2)
        .site_symmetry_with(point, t)
        .unwrap();
    assert_eq!(list, p2.site_symmetry_with(point, t).unwrap());
    assert_eq!(list.site, Vector::new([0.0, 0.0]));
    // The images of an orbit are computed exactly from the point set onto its element and rounded
    // once, so a key and a list give the same doubles: pg at 0,2/3 (its image 0,1/6 is no double),
    // and every group at a few points.
    let pg = PlaneGroup::Pg.standard_setting();
    let near = Tolerance::<Points>::new(0.1).unwrap();
    let third = Vector::new([0.0, 2.0 / 3.0]);
    assert_eq!(
        catalogue(PlaneGroup::Pg).orbit_with(third, near).unwrap(),
        pg.orbit_with(third, near).unwrap()
    );
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
        for point in [
            [0.1, 0.7],
            [1.0 / 3.0, 2.0 / 3.0],
            [0.49, 0.01],
            [-0.3, 2.2],
        ] {
            let point = Vector::new(point);
            let t = Tolerance::<Points>::new(0.05).unwrap();
            assert_eq!(
                catalogue(group).orbit_with(point, t).unwrap(),
                setting.orbit_with(point, t).unwrap(),
                "{group:?} {point:?}"
            );
        }
    }
    // Listed in another order, the operations give the same point.
    let reversed: Vec<AffineOp<2>> = p2.operations().iter().rev().copied().collect();
    let site = AffineGroup::new(&reversed)
        .unwrap()
        .site_symmetry_with(point, t)
        .unwrap();
    assert_eq!(site.site, Vector::new([0.0, 0.0]));
}

#[test]
fn a_group_in_a_basis_of_large_entries_with_another_origin_is_closed() {
    // pg in the basis [[n, n + 1], [n − 1, n]], n = 10⁹, with its origin at 1/3,0: the products
    // of the glide reflection have translations that fit only once reduced modulo ℤ².
    let n: i64 = 1_000_000_000;
    let linear = Matrix::new([[n, n + 1], [n - 1, n]]).to_rational().unwrap();
    let change =
        crate::basis::CoordinateChange::new(linear, Vector::new([r(1, 3), Rational::ZERO]))
            .unwrap();
    for group in [
        PlaneGroup::Pg,
        PlaneGroup::P2gg,
        PlaneGroup::P3,
        PlaneGroup::P4,
    ] {
        let ops: Vec<AffineOp<2>> = group
            .standard_setting()
            .operations()
            .iter()
            .map(|op| op.transformed(&change).unwrap())
            .collect();
        let caller = AffineGroup::new(&ops[1..]).unwrap();
        assert_eq!(caller.reduced_operations().len(), ops.len(), "{group:?}");
        assert_eq!(
            caller.point_group().unwrap().key(),
            group.standard_setting().point_group().key()
        );
        let x = Vector::new([r(1, 5), r(2, 7)]);
        let own = group.standard_setting().site_symmetry(x).unwrap();
        let site = caller.site_symmetry(change.point(x).unwrap()).unwrap();
        assert_eq!(site.multiplicity, own.multiplicity);
    }
}

#[test]
fn of_two_equally_near_translates_of_a_line_the_least_point_is_taken() {
    // x,y and y,x: the mirror lines x − y = m. The points 1/2,0 and 0,1/2 lie halfway between two
    // of them, at 1/4 per coordinate; set onto either, the least point is 1/4,1/4.
    let group = AffineGroup::new(&[op([[0, 1], [1, 0]], [Rational::ZERO; 2])]).unwrap();
    let t = Tolerance::<Points>::new(0.3).unwrap();
    for p in [[0.5, 0.0], [0.0, 0.5]] {
        let site = group.site_symmetry_with(Vector::new(p), t).unwrap();
        assert_eq!(site.site, Vector::new([0.25, 0.25]), "{p:?}");
        assert_eq!(site.operations, [0, 1]);
    }
}

#[test]
fn of_two_equally_near_mirror_lines_the_least_point_decides_the_site_symmetry_and_the_orbit() {
    // p4gm: 3/8,0 is 1/16 per coordinate from the mirror lines x + y = 1/2 and x − y = 1/2, both of
    // the position c, both coordinates moving by 1/16: of 7/16,1/16 and 7/16,−1/16 the first is the
    // least modulo the lattice. It lies on x + y = 1/2, which the operation 7 fixes, −y+1/2,−x+1/2.
    let setting = PlaneGroup::P4gm.standard_setting();
    assert_eq!(setting.operations()[7].to_string(), "-y+1/2,-x+1/2");
    let point = Vector::new([0.375, 0.0]);
    let t = Tolerance::<Points>::new(0.1).unwrap();
    let on = Vector::new([7.0 / 16.0, 1.0 / 16.0]);
    let site = setting.site_symmetry_with(point, t).unwrap();
    assert_eq!((site.site, &site.operations[..]), (on, &[0, 7][..]));
    let orbit = setting.orbit_with(point, t).unwrap();
    assert_eq!(orbit.len(), 4);
    assert_eq!(
        (orbit[0].image, &orbit[0].operations[..]),
        (on, &[0, 7][..])
    );
    let position = setting.wyckoff_position_with(point, t).unwrap();
    assert_eq!(position.letter(), 'c');
    let caller = catalogue(PlaneGroup::P4gm);
    assert_eq!(caller.site_symmetry_with(point, t).unwrap(), site);
    assert_eq!(caller.orbit_with(point, t).unwrap(), orbit);
}

/// The fixed sets of one operation modulo the lattice, as (directions, constant), sorted.
fn elements_of(
    w: [[i64; 2]; 2],
    t: [Rational; 2],
    translations: &TranslationLattice<2>,
) -> Vec<(Vec<[i64; 2]>, [Rational; 2])> {
    let mut out: Vec<(Vec<[i64; 2]>, [Rational; 2])> = FixedSet::whole()
        .fixed_by(&op(w, t), translations)
        .unwrap()
        .iter()
        .map(|e| (e.directions(), *e.constant().components()))
        .collect();
    out.sort();
    out
}

#[test]
fn modulo_za_an_operation_has_the_elements_of_its_translations_along_a_only() {
    let (zero, half) = (Rational::ZERO, r(1, 2));
    // -x,-y: the twofold points 0,0 and 1/2,0; modulo ℤ² also 0,1/2 and 1/2,1/2.
    let twofold = [[-1, 0], [0, -1]];
    assert_eq!(
        elements_of(twofold, [zero, zero], &FriezeGroup::lattice()),
        [(vec![], [zero, zero]), (vec![], [half, zero])]
    );
    assert_eq!(
        elements_of(twofold, [zero, zero], &TranslationLattice::full()).len(),
        4
    );
    // x,-y: the line y = 0; modulo ℤ² also y = 1/2. x+1/2,-y: none, a glide reflection.
    let mirror_y = [[1, 0], [0, -1]];
    assert_eq!(
        elements_of(mirror_y, [zero, zero], &FriezeGroup::lattice()),
        [(vec![[1, 0]], [zero, zero])]
    );
    assert_eq!(
        elements_of(mirror_y, [zero, zero], &TranslationLattice::full()).len(),
        2
    );
    assert_eq!(
        elements_of(mirror_y, [half, zero], &FriezeGroup::lattice()),
        []
    );
    // x,-y+1/2: the line y = 1/4, its constant kept.
    assert_eq!(
        elements_of(mirror_y, [zero, half], &FriezeGroup::lattice()),
        [(vec![[1, 0]], [zero, r(1, 4)])]
    );
    // -x+1/2,y: the lines x = 1/4 and x = 3/4. -x,y+1/2: none, a translation along b being no
    // lattice vector of ℤa.
    let mirror_x = [[-1, 0], [0, 1]];
    assert_eq!(
        elements_of(mirror_x, [half, zero], &FriezeGroup::lattice()),
        [
            (vec![[0, 1]], [r(1, 4), zero]),
            (vec![[0, 1]], [r(3, 4), zero])
        ]
    );
    assert_eq!(
        elements_of(mirror_x, [zero, half], &FriezeGroup::lattice()),
        []
    );
}

#[test]
fn a_point_written_as_0_where_its_coordinate_rounds_to_1_has_the_translations_of_0() {
    // The mirror −x + (D − 1)/D, y with D = 10¹⁸ is the line x = (D − 1)/(2D), and its translate
    // x = (D − 1)/(2D) + 1/2 = 1 − 1/(2D), which rounds to 1 and is written 0. The translations
    // returned must make the operations fix the point as written: W·x + w + t = x.
    let d = 1_000_000_000_000_000_000;
    let mirror = op([[-1, 0], [0, 1]], [r(d - 1, d), Rational::ZERO]);
    let group = AffineGroup::new(&[mirror]).unwrap();
    let site = group.site_symmetry(Vector::new([0.0, 0.3])).unwrap();
    assert_eq!(site.site, Vector::new([0.0, 0.3]));
    assert_eq!(site.operations, [0, 1]);
    let ops = group.reduced_operations();
    for (&i, t) in site.operations.iter().zip(&site.translations) {
        let image = ops[i].point(site.site).unwrap();
        #[allow(clippy::cast_precision_loss)]
        let moved = [image[0] + t[0] as f64, image[1] + t[1] as f64];
        assert!(
            (moved[0] - site.site[0]).abs() < 1e-12 && (moved[1] - site.site[1]).abs() < 1e-12,
            "{i}: {moved:?}"
        );
    }
}

#[test]
fn exact_points_have_their_site_symmetry_and_orbit_in_one_two_and_three_dimensions() {
    // The space group pm of one dimension, x and −x: the point 1/2 is fixed by −x with the
    // translation 1; 1/3 has the orbit 1/3, 2/3.
    let m = AffineOp::new(Matrix::new([[-1]]), Vector::zero(), NonMagnetic).unwrap();
    let line = AffineGroup::new(&[m]).unwrap();
    let half = line.site_symmetry(Vector::new([r(1, 2)])).unwrap();
    assert_eq!(half.operations, [0, 1]);
    assert_eq!(half.translations[1], Vector::new([1]));
    let third: Vec<Vector<Rational, 1>> = line
        .orbit(Vector::new([r(1, 3)]))
        .unwrap()
        .into_iter()
        .map(|e| e.image)
        .collect();
    assert_eq!(third, [Vector::new([r(1, 3)]), Vector::new([r(2, 3)])]);
    // P-1 in three dimensions: (1/2, 0, 1/2) is a centre of inversion with the translation
    // (1, 0, 1); a general point has two images, the second −x modulo ℤ³.
    let inversion = AffineOp::new(
        Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, -1]]),
        Vector::zero(),
        NonMagnetic,
    )
    .unwrap();
    let p1 = AffineGroup::new(&[inversion]).unwrap();
    let centre = p1
        .site_symmetry(Vector::new([r(1, 2), Rational::ZERO, r(1, 2)]))
        .unwrap();
    assert_eq!(centre.operations, [0, 1]);
    assert_eq!(centre.translations[1], Vector::new([1, 0, 1]));
    assert_eq!(centre.multiplicity, 1);
    let general = p1.orbit(Vector::new([r(1, 5), r(2, 7), r(-1, 3)])).unwrap();
    assert_eq!(general.len(), 2);
    assert_eq!(general[1].image, Vector::new([r(4, 5), r(5, 7), r(1, 3)]));
    // A direction of three dimensions by the point group.
    let map = p1.point_group_map();
    assert_eq!(map.correspondence(), [0, 1]);
    assert_eq!(map.site_symmetry(Uvw([1, 0, 0])).unwrap().multiplicity, 2);
}

#[test]
fn modulo_the_lattice_zero_a_point_group_fixes_the_origin_only() {
    use super::exactly_at;
    use crate::math::exact;
    // The operations x and −x of the plane as a group of rank 0: the origin is fixed by both,
    // (1/2, 0) only by the identity, for no lattice vector brings −1/2 back.
    let ops = [
        op([[1, 0], [0, 1]], [Rational::ZERO; 2]),
        op([[-1, 0], [0, -1]], [Rational::ZERO; 2]),
    ];
    let zero = TranslationLattice::zero();
    let origin = exactly_at(&ops, exact::components(&[Rational::ZERO; 2]), &zero).unwrap();
    assert_eq!(origin.operations, [0, 1]);
    let off = exactly_at(&ops, exact::components(&[r(1, 2), Rational::ZERO]), &zero).unwrap();
    assert_eq!(off.operations, [0]);
}

#[test]
fn directions_and_faces_in_one_and_three_dimensions() {
    let m = AffineOp::new(Matrix::new([[-1]]), Vector::zero(), NonMagnetic).unwrap();
    let line = AffineGroup::new(&[m]).unwrap().point_group_map().clone();
    assert_eq!(line.site_symmetry(Uvw([1])).unwrap().operations, [0]);
    assert_eq!(line.orbit(Hkl([1])).unwrap().len(), 2);
    let two_z = AffineOp::new(
        Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]),
        Vector::zero(),
        NonMagnetic,
    )
    .unwrap();
    let p2 = AffineGroup::new(&[two_z])
        .unwrap()
        .point_group_map()
        .clone();
    assert_eq!(p2.site_symmetry(Hkl([0, 0, 1])).unwrap().operations, [0, 1]);
    let faces: Vec<Hkl<3>> = p2
        .orbit(Hkl([1, 1, 0]))
        .unwrap()
        .into_iter()
        .map(|e| e.image)
        .collect();
    assert_eq!(faces, [Hkl([1, 1, 0]), Hkl([-1, -1, 0])]);
}

#[test]
fn site_symmetry_and_orbit_modulo_lattices_of_every_rank() {
    use super::{exactly_at, fixing, image};
    use crate::math::exact;
    let x3 = |v: [Rational; 3]| exact::components(&v);
    // The twofold rotation about c in three dimensions modulo the layer lattice ℤa + ℤb: the
    // point (1/2, 0, 5) is fixed with the translation (1, 0, 0); modulo ℤ³ also, z kept.
    let two_z = AffineOp::new(
        Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]),
        Vector::zero(),
        NonMagnetic,
    )
    .unwrap();
    let layer = TranslationLattice::new(&[Vector::new([1, 0, 0]), Vector::new([0, 1, 0])]).unwrap();
    let p = x3([r(1, 2), Rational::ZERO, Rational::from(5)]);
    assert_eq!(
        fixing(&two_z, &p, &layer).unwrap(),
        Some(Vector::new([1, 0, 0]))
    );
    // Modulo the rod lattice ℤc the same point is not fixed: −1/2 differs from 1/2 along a.
    let rod = TranslationLattice::new(&[Vector::new([0, 0, 1])]).unwrap();
    assert_eq!(fixing(&two_z, &p, &rod).unwrap(), None);
    // The image of (1/3, 1/4, 7/2) modulo the rod lattice keeps x and y and reduces z.
    let q = x3([r(1, 3), r(1, 4), r(7, 2)]);
    let reduced = exact::to_rationals(&image(&two_z, &q, &rod), "test").unwrap();
    assert_eq!(reduced, [r(-1, 3), r(-1, 4), r(1, 2)]);
    // A lattice not spanned by unit vectors, ⟨(2, 0), (0, 1)⟩ in the plane: x = 1 is fixed by −x
    // with the translation (2, 0); x = 1/2 is not, for 1 is no vector of the lattice.
    let doubled = TranslationLattice::new(&[Vector::new([2, 0]), Vector::new([0, 1])]).unwrap();
    let minus_x = op([[-1, 0], [0, 1]], [Rational::ZERO; 2]);
    let one = exact::components(&[Rational::ONE, Rational::ZERO]);
    assert_eq!(
        fixing(&minus_x, &one, &doubled).unwrap(),
        Some(Vector::new([2, 0]))
    );
    let half = exact::components(&[r(1, 2), Rational::ZERO]);
    assert_eq!(fixing(&minus_x, &half, &doubled).unwrap(), None);
    // Modulo the lattice zero, the orbit of (1/2, 0) under x and −x has two points.
    let ops = [op([[1, 0], [0, 1]], [Rational::ZERO; 2]), minus_x];
    let zero = TranslationLattice::zero();
    let group =
        crate::group::Group::from_elements(crate::group::AffineLaw::new(zero.clone()), &ops, 2)
            .unwrap();
    let found = exactly_at(&ops, half.clone(), &zero).unwrap();
    let images = super::orbit(group.elements(), &group, &zero, &found, |x| {
        exact::to_rationals(x, "test")
    })
    .unwrap();
    assert_eq!(images.len(), 2);
    assert_eq!(images[1].image, [r(-1, 2), Rational::ZERO]);
}

fn op3(w: [[i64; 3]; 3], t: [Rational; 3]) -> AffineOp<3> {
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

#[test]
fn a_point_in_floating_point_near_where_twofold_axes_meet_is_set_onto_that_point() {
    // P222 (ITA 2006, No. 16): the axes 2 along x, y and z meet at the origin, the fixed set of the
    // site-symmetry group 222, which no single operation has as its fixed set. A point 10⁻⁷ from
    // the origin is set onto it; one near the axis 0,y,0 onto the axis, its y kept; one near
    // 1/2,1/2,z onto that axis.
    let x2 = op3([[1, 0, 0], [0, -1, 0], [0, 0, -1]], [Rational::ZERO; 3]);
    let y2 = op3([[-1, 0, 0], [0, 1, 0], [0, 0, -1]], [Rational::ZERO; 3]);
    let group = AffineGroup::new(&[x2, y2]).unwrap();
    assert_eq!(group.reduced_operations().len(), 4);
    for (p, point, multiplicity) in [
        ([1e-7, -2e-7, 3e-7], [0.0, 0.0, 0.0], 1),
        ([1e-7, 0.3, -1e-7], [0.0, 0.3, 0.0], 2),
        ([0.5 + 1e-7, 0.5, 0.3], [0.5, 0.5, 0.3], 2),
        ([0.1, 0.2, 0.3], [0.1, 0.2, 0.3], 4),
    ] {
        let site = group
            .site_symmetry_with(Vector::new(p), Tolerance::default())
            .unwrap();
        assert_eq!(site.site, Vector::new(point), "{p:?}");
        assert_eq!(site.multiplicity, multiplicity, "{p:?}");
        let orbit = group
            .orbit_with(Vector::new(p), Tolerance::default())
            .unwrap();
        assert_eq!(orbit.len(), multiplicity, "{p:?}");
    }
}

#[test]
fn a_point_in_floating_point_of_one_dimension_is_set_onto_its_reflection_point() {
    // x and −x + 1/2: the reflection points 1/4 and 3/4.
    let m = AffineOp::new(Matrix::new([[-1]]), Vector::new([r(1, 2)]), NonMagnetic).unwrap();
    let line = AffineGroup::new(&[m]).unwrap();
    for (x, point, multiplicity) in [
        (0.25 + 1e-8, 0.25, 1),
        (0.75 - 1e-8, 0.75, 1),
        (0.1, 0.1, 2),
    ] {
        let site = line
            .site_symmetry_with(Vector::new([x]), Tolerance::default())
            .unwrap();
        assert_eq!(site.site, Vector::new([point]), "{x}");
        assert_eq!(site.multiplicity, multiplicity, "{x}");
    }
}

#[test]
fn the_point_group_of_a_site_of_a_caller_is_carried_onto_its_linear_parts() {
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    use crate::op::PointOp;
    // The reflection y,x, which interchanges the two basis vectors: the point group m in a
    // primitive basis of a centred lattice. The point 1/3,1/3 lies on its line x,x.
    let swap = op([[0, 1], [1, 0]], [Rational::ZERO; 2]);
    let group = AffineGroup::new(&[swap]).unwrap();
    let site = group.site_symmetry(Vector::new([r(1, 3); 2])).unwrap();
    assert_eq!(
        site.group,
        [op([[1, 0], [0, 1]], [Rational::ZERO; 2]), swap]
    );
    let found = site.point_group().unwrap();
    assert_eq!(found.key(), PlanePointGroup::M);
    // No setting of m has the reflection y,x; the change has two lattice points in its cell.
    assert_eq!(found.setting(), None);
    assert_eq!(
        found.change_from_standard().linear_part().det().unwrap(),
        r(1, 2)
    );
    let standard = PlanePointGroup::M.standard_setting();
    for (g, &j) in site.group.iter().zip(found.correspondence()) {
        let linear = PointOp::new(*g.linear_part(), (), NonMagnetic).unwrap();
        let carried = standard.operations()[j].transformed(found.change_from_standard());
        assert_eq!(carried.unwrap(), linear);
    }
    // The reflection −x of the line fixes 1/2 with the translation 1: the site-symmetry group
    // holds −x + 1, which fixes the point itself.
    let m = AffineOp::new(Matrix::new([[-1]]), Vector::zero(), NonMagnetic).unwrap();
    let line = AffineGroup::new(&[m]).unwrap();
    let site = line.site_symmetry(Vector::new([r(1, 2)])).unwrap();
    let moved = AffineOp::new(Matrix::new([[-1]]), Vector::new([r(1, 1)]), NonMagnetic).unwrap();
    assert_eq!(site.group, [AffineOp::identity(), moved]);
    assert_eq!(site.point_group().unwrap().key(), LinePointGroup::M);
}

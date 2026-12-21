//! Laws of a caller's group of the plane, on generated input: the plane group of the catalogue in
//! another origin and orientation, given by any generators in any order, is identified, and the
//! change of coordinates found carries the catalogue's operations onto it; the site symmetry of a
//! point of the catalogue's coordinates corresponds to that of its image, and its translations
//! make each operation fix the point, in any origin and orientation; the catalogue's own
//! operations give the catalogue's site symmetry and orbit, to the bit, for points in floating
//! point; and a group in a basis with entries near the end of the integers gives the right answer
//! or an overflow, never a panic.

use proptest::prelude::*;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlaneCrystalSystem;
use symcrys::{
    AffineGroup, AffineOp, CatalogueKey, ConventionalDefect, CoordinateChange, Error, Matrix,
    Points, Rational, SiteSymmetry, Tolerance, Vector,
};

fn group() -> impl Strategy<Value = PlaneGroup> {
    prop::sample::select(PlaneGroup::ALL.to_vec())
}

fn rational(max_den: i64) -> impl Strategy<Value = Rational> {
    (1..=max_den).prop_flat_map(|d| (0..d).prop_map(move |n| Rational::new(n, d).unwrap()))
}

fn shift() -> impl Strategy<Value = Vector<Rational, 2>> {
    prop_oneof![
        3 => prop::array::uniform2(rational(12)),
        1 => prop::array::uniform2(rational(1_000_003)),
    ]
    .prop_map(Vector::new)
}

const QUARTER_TURN: [[i64; 2]; 2] = [[0, -1], [1, 0]];

/// The matrices of determinant 1 with entries from {−1, 0, 1}.
fn small_bases() -> Vec<[[i64; 2]; 2]> {
    let mut bases = Vec::new();
    for a in -1..=1 {
        for b in -1..=1 {
            for c in -1..=1 {
                for d in -1..=1 {
                    if a * d - b * c == 1 {
                        bases.push([[a, b], [c, d]]);
                    }
                }
            }
        }
    }
    bases
}

fn product(a: [[i64; 2]; 2], b: [[i64; 2]; 2]) -> [[i64; 2]; 2] {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

/// The distinct linear parts of operations.
fn linear_parts(ops: &[AffineOp<2>]) -> Vec<[[i64; 2]; 2]> {
    let mut parts = Vec::new();
    for op in ops {
        let w: [[i64; 2]; 2] = (*op.linear_part()).into();
        if !parts.contains(&w) {
            parts.push(w);
        }
    }
    parts
}

/// Whether a matrix P of determinant 1 with entries from {−1, 0, 1} carries the linear parts of
/// the standard setting of a plane group of the point group of the group onto its own (P⁻¹WP),
/// and whether one of these also carries the translations of the group besides ℤ² onto the
/// centring translations of that plane group (P·t modulo ℤ²).
fn reached(caller: &AffineGroup<2>) -> (bool, bool) {
    let point = caller.point_group().unwrap().key();
    let own = linear_parts(caller.reduced_operations());
    let pure: Vec<Vector<Rational, 2>> = caller
        .reduced_operations()
        .iter()
        .filter(|e| {
            e.linear_part() == &Matrix::identity() && e.translation_part() != &Vector::zero()
        })
        .map(|e| *e.translation_part())
        .collect();
    let mut admitted = false;
    let mut lattice = false;
    for &key in PlaneGroup::ALL {
        let setting = key.standard_setting();
        if setting.point_group().key() != point {
            continue;
        }
        let theirs = linear_parts(setting.operations());
        for p in small_bases() {
            let inverse = [[p[1][1], -p[0][1]], [-p[1][0], p[0][0]]];
            let carried = theirs.len() == own.len()
                && theirs
                    .iter()
                    .all(|&w| own.contains(&product(product(inverse, w), p)));
            if !carried {
                continue;
            }
            admitted = true;
            let basis = Matrix::new(p).to_rational().unwrap();
            let centring = key.centring_translations();
            lattice |= pure.len() == centring.len()
                && pure
                    .iter()
                    .all(|t| centring.contains(&basis.checked_apply(t).unwrap().fract()));
        }
    }
    (admitted, lattice)
}

/// The operations of the standard setting changed by (P, p).
fn changed(group: PlaneGroup, change: &CoordinateChange<2>) -> Vec<AffineOp<2>> {
    group
        .standard_setting()
        .operations()
        .iter()
        .map(|op| op.transformed(change).unwrap())
        .collect()
}

/// Whether two operations are equal modulo ℤ².
fn same_coset(a: &AffineOp<2>, b: &AffineOp<2>) -> bool {
    a.linear_part() == b.linear_part()
        && a.translation_part().fract() == b.translation_part().fract()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn a_plane_group_in_another_origin_and_orientation_is_identified(
        group in group(),
        turn in any::<bool>(),
        p in shift(),
        order in any::<prop::sample::Index>(),
        keep in prop::collection::vec(any::<bool>(), 24),
    ) {
        let rectangular = group.crystal_system() == PlaneCrystalSystem::Rectangular;
        let linear = if turn && rectangular { Matrix::new(QUARTER_TURN) } else { Matrix::identity() };
        let change = CoordinateChange::new(linear.to_rational().unwrap(), p).unwrap();
        let mut ops = changed(group, &change);
        // A rotation of the list and a subset of it as generators.
        let n = ops.len();
        ops.rotate_left(order.index(n));
        let generators: Vec<AffineOp<2>> =
            ops.iter().zip(&keep).filter(|(_, k)| **k).map(|(op, _)| *op).collect();
        // Generators of a subgroup are replaced by the whole list.
        let mut caller = AffineGroup::new(&generators).unwrap();
        if caller.reduced_operations().len() < n {
            caller = AffineGroup::new(&ops).unwrap();
        }
        let elements = caller.reduced_operations();
        let found = caller.space_group().unwrap();
        prop_assert_eq!(found.key(), group);
        let own = group.standard_setting().operations();
        for (i, &j) in found.correspondence().iter().enumerate() {
            let image = own[j].transformed(found.change_from_standard()).unwrap();
            prop_assert!(same_coset(&image, &elements[i]), "{:?} {:?}", image, elements[i]);
        }
        let identity = *found.change_from_standard() == CoordinateChange::identity();
        prop_assert_eq!(found.setting().is_some(), identity);
        if linear == Matrix::identity() && p == Vector::zero() {
            prop_assert!(identity);
        }
        let shift = found.change_from_standard().origin_shift();
        prop_assert!(shift.components().iter().all(|c| *c >= Rational::ZERO && *c < Rational::from(1)));
    }

    #[test]
    fn the_site_symmetry_of_a_point_corresponds_to_that_of_its_image(
        group in group(),
        p in prop::array::uniform2(rational(12)).prop_map(Vector::new),
        x in prop::array::uniform2(rational(24)).prop_map(Vector::new),
    ) {
        let change = CoordinateChange::new(Matrix::identity(), p).unwrap();
        let caller = AffineGroup::new(&changed(group, &change)).unwrap();
        let found = caller.space_group().unwrap();
        let setting = group.standard_setting();
        let own = setting.site_symmetry(x).unwrap();
        // x in the new coordinates.
        let image = change.point(x).unwrap();
        let site = caller.site_symmetry(image).unwrap();
        prop_assert_eq!(site.operations.len(), own.operations.len());
        prop_assert_eq!(site.multiplicity, own.multiplicity);
        // The change found carries the catalogue's coordinates y onto those of the group: the site
        // of the image is that of y, element for element through the correspondence.
        let y = found.change_from_standard().inverse().unwrap().point(image).unwrap();
        let at_y = setting.site_symmetry(y).unwrap();
        let mut mapped: Vec<usize> =
            site.operations.iter().map(|&i| found.correspondence()[i]).collect();
        mapped.sort_unstable();
        prop_assert_eq!(mapped, at_y.operations);
        let orbit = caller.orbit(image).unwrap();
        prop_assert_eq!(orbit.len(), own.multiplicity);
        for entry in &orbit {
            for &i in &entry.operations {
                let moved = caller.reduced_operations()[i].point(image).unwrap().fract();
                prop_assert_eq!(moved, entry.image);
            }
        }
        prop_assert_eq!(found.key(), group);
    }

    #[test]
    fn the_translations_of_a_site_symmetry_make_each_operation_fix_the_point(
        group in group(),
        turn in any::<bool>(),
        p in shift(),
        x in prop::array::uniform2(rational(24)).prop_map(Vector::new),
        y in prop::array::uniform2(-2.0..2.0f64),
    ) {
        let rectangular = group.crystal_system() == PlaneCrystalSystem::Rectangular;
        let linear = if turn && rectangular { Matrix::new(QUARTER_TURN) } else { Matrix::identity() };
        let change = CoordinateChange::new(linear.to_rational().unwrap(), p).unwrap();
        let caller = AffineGroup::new(&changed(group, &change)).unwrap();
        let elements = caller.reduced_operations();
        // An exact point: W·x + w + t = x exactly.
        let site = caller.site_symmetry(x).unwrap();
        for (&i, t) in site.operations.iter().zip(&site.translations) {
            let t = Vector::new(t.components().map(|c| Rational::try_from(c).unwrap()));
            let fixed = elements[i].point(x).unwrap().checked_add(&t).unwrap();
            prop_assert_eq!(fixed, x);
        }
        // A point in floating point, set onto its element: to rounding.
        let site = caller.site_symmetry(Vector::new(y)).unwrap();
        for (&i, t) in site.operations.iter().zip(&site.translations) {
            let image = elements[i].point(site.site).unwrap();
            for k in 0..2 {
                #[allow(clippy::cast_precision_loss)]
                let shifted = image[k] + t[k] as f64;
                prop_assert!((shifted - site.site[k]).abs() < 1e-12, "{:?}", site);
            }
        }
    }

    #[test]
    fn the_catalogue_operations_give_the_catalogue_site_symmetry_in_floating_point(
        group in group(),
        x in prop::array::uniform2(-2.0..2.0f64),
        tolerance in prop_oneof![Just(1e-5), 1e-4..0.05f64],
    ) {
        let setting = group.standard_setting();
        let caller = AffineGroup::new(setting.operations()).unwrap();
        let point = Vector::new(x);
        let t = Tolerance::<Points>::new(tolerance).unwrap();
        let site: SiteSymmetry<Vector<f64, 2>, AffineOp<2>> = caller.site_symmetry_with(point, t).unwrap();
        let own = setting.site_symmetry_with(point, t).unwrap();
        prop_assert_eq!(&site.operations, &own.operations);
        prop_assert_eq!(&site.translations, &own.translations);
        prop_assert_eq!(site.multiplicity, own.multiplicity);
        prop_assert_eq!(site.site, own.site);
        prop_assert_eq!(caller.orbit_with(point, t).unwrap(), setting.orbit_with(point, t).unwrap());
    }

    #[test]
    fn a_group_in_a_basis_of_large_entries_gives_the_right_answer_or_an_overflow(
        group in group(),
        n in prop_oneof![1i64..100, 1_000_000i64..1_100_000_000],
        origin in prop::array::uniform2(rational(12)).prop_map(Vector::new),
        x in prop::array::uniform2(rational(12)).prop_map(Vector::new),
        point in prop::array::uniform2(0.0..1.0f64).prop_map(Vector::new),
    ) {
        // P = [[n, n + 1], [n − 1, n]], det P = 1: a basis of the same lattice, with another
        // origin.
        let linear = Matrix::new([[n, n + 1], [n - 1, n]]).to_rational().unwrap();
        let change = CoordinateChange::new(linear, origin).unwrap();
        let ops = match group
            .standard_setting()
            .operations()
            .iter()
            .map(|op| op.transformed(&change))
            .collect::<Result<Vec<_>, _>>()
        {
            Ok(ops) => ops,
            Err(e) => {
                prop_assert!(matches!(e, Error::Overflow { .. }), "{:?}", e);
                return Ok(());
            }
        };
        let caller = match AffineGroup::new(&ops) {
            Ok(caller) => caller,
            Err(e) => {
                prop_assert!(matches!(e, Error::Overflow { .. }), "{:?}", e);
                return Ok(());
            }
        };
        prop_assert_eq!(caller.reduced_operations().len(), ops.len());
        prop_assert_eq!(caller.point_group().unwrap().key(), group.standard_setting().point_group().key());
        let own = group.standard_setting().site_symmetry(x).unwrap();
        match caller.site_symmetry(change.point(x).unwrap()) {
            Ok(site) => {
                // The group lists the catalogue's operations changed, in their order.
                prop_assert!(caller.is_complete());
                prop_assert_eq!(&site.operations, &own.operations);
                prop_assert_eq!(site.multiplicity, own.multiplicity);
            }
            Err(e) => prop_assert!(matches!(e, Error::Overflow { .. }), "{:?}", e),
        }
        match caller.site_symmetry(point) {
            Ok(site) => {
                // A subgroup, whose cosets the orbit lists.
                let elements = caller.reduced_operations();
                for &a in &site.operations {
                    for &b in &site.operations {
                        let product = elements[a].compose(&elements[b]).unwrap();
                        let in_site = site.operations.iter().any(|&c| same_coset(&elements[c], &product));
                        prop_assert!(in_site, "{} · {} is not in {:?}", a, b, site.operations);
                    }
                }
                prop_assert_eq!(site.is_general, site.operations.len() == 1);
                let orbit = caller.orbit(point).unwrap();
                prop_assert_eq!(orbit.len(), site.multiplicity);
                let mut covered: Vec<usize> = orbit.iter().flat_map(|e| e.operations.clone()).collect();
                covered.sort_unstable();
                prop_assert_eq!(covered, (0..elements.len()).collect::<Vec<_>>());
            }
            Err(e) => prop_assert!(matches!(e, Error::Overflow { .. }), "{:?}", e),
        }
        // In the basis of P the group is found where a change of basis of determinant 1 with
        // entries from {−1, 0, 1} carries the linear parts of a group of its point group onto
        // its own and its translations besides ℤ² onto the centring translations of that group;
        // otherwise it is refused, for the linear parts where no change carries them.
        let (admitted, lattice) = reached(&caller);
        match caller.space_group() {
            Ok(found) => {
                prop_assert!(lattice);
                prop_assert_eq!(found.key(), group);
            }
            Err(Error::NotConventional {
                conventional_defect: ConventionalDefect::LinearParts,
                ..
            }) => prop_assert!(!admitted),
            Err(Error::NotConventional {
                conventional_defect: ConventionalDefect::Translation { index },
                ..
            }) => {
                prop_assert!(admitted && !lattice);
                let element = &caller.reduced_operations()[index];
                prop_assert!(element.linear_part() == &Matrix::identity());
                prop_assert!(element.translation_part() != &Vector::zero());
            }
            Err(e) => prop_assert!(false, "{:?}", e),
        }
    }
}

#[test]
fn a_mirror_in_a_basis_of_entries_near_a_billion_gives_the_right_site_symmetry_and_orbit() {
    // (#3) The mirror -x,y of pm in the basis of P = [[n, n + 1], [n − 1, n]], n = 10⁹, det P = 1:
    // coordinates x′ = P⁻¹x with P⁻¹ = [[n, −(n + 1)], [−(n − 1), n]], and the linear part
    // W′ = P⁻¹WP = [[−(2n² − 1), −2n(n + 1)], [2n(n − 1), 2n² − 1]], entries near 2·10¹⁸. Products
    // of these entries with each other do not fit in an i64. The answers are those of -x,y in the
    // standard basis, carried by P⁻¹: it fixes x modulo ℤ² where (W − I)x = (−2x, 0) is integral,
    // on the mirror lines x = 0 and x = 1/2, and maps (x, y) to (−x, y) elsewhere. Modulo ℤ²,
    // P⁻¹(1/2, 1/5) ≡ (4/5, 1/2), P⁻¹(1/3, 1/5) ≡ (2/15, 0) and P⁻¹(−1/3, 1/5) ≡ (7/15, 0).
    let n: i64 = 1_000_000_000;
    let inverse = Matrix::new([[n, -(n + 1)], [-(n - 1), n]]);
    let mirror = Matrix::new([
        [-(2 * n * n - 1), -2 * n * (n + 1)],
        [2 * n * (n - 1), 2 * n * n - 1],
    ]);
    let r = |p, q| Rational::new(p, q).unwrap();
    let new_coordinates = |x: [Rational; 2]| {
        inverse
            .to_rational()
            .unwrap()
            .checked_apply(&Vector::new(x))
            .unwrap()
    };
    let op = AffineOp::new(mirror, Vector::zero(), symcrys::NonMagnetic).unwrap();
    let group = AffineGroup::new(&[op]).unwrap();
    assert_eq!(group.reduced_operations().len(), 2);
    assert_eq!(group.reduced_operations()[1].linear_part(), &mirror);

    // On the mirror line x = 1/2: both operations fix the point, the mirror with a lattice
    // translation, and its orbit is the point itself.
    let on = new_coordinates([r(1, 2), r(1, 5)]);
    let site = group.site_symmetry(on).unwrap();
    assert_eq!(site.site, Vector::new([r(4, 5), r(1, 2)]));
    assert_eq!(site.operations, [0, 1]);
    assert_eq!((site.multiplicity, site.is_general), (1, false));
    assert_eq!(site.translations.len(), 2);
    assert_eq!(site.translations[0], Vector::zero());
    let fixing = AffineOp::new(
        mirror,
        site.translations[1].to_rational().unwrap(),
        symcrys::NonMagnetic,
    )
    .unwrap();
    assert_eq!(fixing.point(site.site).unwrap(), site.site);
    let orbit = group.orbit(on).unwrap();
    assert_eq!(orbit.len(), 1);
    assert_eq!(
        (orbit[0].image, &orbit[0].operations[..]),
        (Vector::new([r(4, 5), r(1, 2)]), &[0, 1][..])
    );

    // In the general position: the identity alone, and the orbit of the point and its mirror
    // image -x,y.
    let general = new_coordinates([r(1, 3), r(1, 5)]);
    let site = group.site_symmetry(general).unwrap();
    assert_eq!(site.operations, [0]);
    assert_eq!(site.translations, [Vector::zero()]);
    assert_eq!((site.multiplicity, site.is_general), (2, true));
    let orbit = group.orbit(general).unwrap();
    let images: Vec<_> = orbit
        .iter()
        .map(|e| (e.image, e.operations.clone()))
        .collect();
    assert_eq!(
        images,
        [
            (Vector::new([r(2, 15), Rational::ZERO]), vec![0]),
            (Vector::new([r(7, 15), Rational::ZERO]), vec![1])
        ]
    );

    // A point in floating point: x = n·x′₁ + (n + 1)·x′₂ changes by n·δ where x′₁ changes by δ,
    // so that the mirror lines lie 1/(2n) apart along x′₁ and every point lies within 1/(4n) of
    // one, far within the tolerance per coordinate EPSILON = 10⁻⁵: both operations fix it.
    let point = Vector::new([0.3, 0.7]);
    let site = group.site_symmetry(point).unwrap();
    assert_eq!(site.operations, [0, 1]);
    assert_eq!((site.multiplicity, site.is_general), (1, false));
    for (set, given) in site.site.components().iter().zip(point.components()) {
        assert!((set - given).abs() <= 1e-9, "{:?}", site.site);
    }
    let orbit = group.orbit(point).unwrap();
    assert_eq!(orbit.len(), 1);
    assert_eq!(
        (orbit[0].image, &orbit[0].operations[..]),
        (site.site, &[0, 1][..])
    );
}

#[test]
fn an_overflow_of_a_product_reaches_the_caller() {
    // Two twofold rotations whose translations have coprime denominators near 2⁶²: their product
    // is a translation of a denominator near 2¹²⁴.
    let big = (1_i64 << 62) - 1;
    let other = (1_i64 << 62) - 3;
    let rotation = |d| {
        AffineOp::new(
            Matrix::new([[-1, 0], [0, -1]]),
            Vector::new([Rational::new(1, d).unwrap(), Rational::ZERO]),
            symcrys::NonMagnetic,
        )
        .unwrap()
    };
    assert!(matches!(
        AffineGroup::new(&[rotation(big), rotation(other)]),
        Err(Error::Overflow { .. })
    ));
    let identity = AffineOp::identity();
    assert!(matches!(
        AffineGroup::new(&[identity, rotation(big), rotation(other)]),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn a_translation_is_read_as_the_fraction_it_is_with_no_tolerance() {
    // A glide reflection by 1/3 squares to a translation by 2/3: three cosets of ℤ², a supercell.
    let glide = |t: Rational| {
        AffineOp::new(
            Matrix::new([[-1, 0], [0, 1]]),
            Vector::new([Rational::ZERO, t]),
            symcrys::NonMagnetic,
        )
        .unwrap()
    };
    let third = AffineGroup::new(&[glide(Rational::new(1, 3).unwrap())]).unwrap();
    assert_eq!(third.reduced_operations().len(), 6);
    // 333333/1000000 is not 1/3: its translations modulo ℤ² exceed the bound.
    assert!(matches!(
        AffineGroup::new(&[glide(Rational::new(333_333, 1_000_000).unwrap())]),
        Err(Error::OrderExceeded { .. })
    ));
}

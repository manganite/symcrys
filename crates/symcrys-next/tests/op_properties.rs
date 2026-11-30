//! Operations form a group and act on points, directions and faces: the product is associative,
//! the identity is neutral, an operation times its inverse is the identity, the product applied to
//! a point is the two applied in turn, and a face holds a direction after the operation where it
//! held it before. A change of coordinates is a homomorphism (the change of a product is the
//! product of the changes), commutes with the action on points, and is undone by the inverse
//! change; it agrees with the current crate.

use proptest::prelude::*;
use symcrys_next::lattice::CoordinateChange;
use symcrys_next::math::{Matrix, Rational, Vector};
use symcrys_next::op::{AffineOp, Magnetic, NonMagnetic, PointOp, SymOp};

/// Generators of integer matrices of determinant ±1: the cubic and hexagonal point operations and
/// a shear, so that products leave the orthogonal matrices.
const GENERATORS: [[[i64; 3]; 3]; 6] = [
    [[0, 0, 1], [1, 0, 0], [0, 1, 0]],
    [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
    [[-1, 0, 0], [0, -1, 0], [0, 0, -1]],
    [[1, -1, 0], [1, 0, 0], [0, 0, 1]],
    [[0, 1, 0], [1, 0, 0], [0, 0, 1]],
    [[1, 1, 0], [0, 1, 0], [0, 0, 1]],
];

/// The generators of the cubic point group m-3m among them: 3 along [111], 4 along [001], -1 and
/// m along [1-10]. The group keeps the face-centred and the body-centred cubic lattices.
const CUBIC: [usize; 4] = [0, 1, 2, 4];

/// Products of up to four of the generators `among`.
fn word(among: &'static [usize]) -> impl Strategy<Value = Matrix<i64, 3>> {
    prop::collection::vec(prop::sample::select(among), 0..5).prop_map(|word| {
        word.iter().fold(Matrix::<i64, 3>::identity(), |m, &g| {
            m.checked_mul(&Matrix::new(GENERATORS[g])).unwrap()
        })
    })
}

fn linear() -> impl Strategy<Value = Matrix<i64, 3>> {
    word(&[0, 1, 2, 3, 4, 5])
}

fn rational() -> impl Strategy<Value = Rational> {
    (-6_i64..=6, prop::sample::select(vec![1_i64, 2, 3, 4, 6]))
        .prop_map(|(n, d)| Rational::new(n, d).unwrap())
}

fn rational_vector() -> impl Strategy<Value = Vector<Rational, 3>> {
    prop::array::uniform3(rational()).prop_map(Vector::new)
}

fn operation_of(
    linear: impl Strategy<Value = Matrix<i64, 3>>,
) -> impl Strategy<Value = AffineOp<3, Magnetic>> {
    (linear, rational_vector(), any::<bool>())
        .prop_map(|(w, t, r)| SymOp::new(w, t, Magnetic(r)).unwrap())
}

fn operation() -> impl Strategy<Value = AffineOp<3, Magnetic>> {
    operation_of(linear())
}

/// An operation of the cubic point group m-3m with a rational translation.
fn cubic_operation() -> impl Strategy<Value = AffineOp<3, Magnetic>> {
    operation_of(word(&CUBIC))
}

/// A change of coordinates (P, p) with P of determinant ±1 and p rational: every operation is an
/// integer matrix in the new basis.
fn change() -> impl Strategy<Value = CoordinateChange<3>> {
    (linear(), rational_vector())
        .prop_map(|(p, s)| CoordinateChange::new(p.to_rational().unwrap(), s).unwrap())
}

/// A change of coordinates (P, p) between a cubic cell and a cell of the lattice it spans or of
/// one of its sublattices, p rational, under which the operations of m-3m stay integer matrices:
/// F → P and I → P (ITA 2016 Table 1.5.1.1), and the P of determinant 2 of a pin of symcrys.
fn centring_change() -> impl Strategy<Value = CoordinateChange<3>> {
    let h = Rational::new(1, 2).unwrap();
    let (z, o, m) = (Rational::ZERO, Rational::ONE, -h);
    let cells = vec![
        Matrix::new([[z, h, h], [h, z, h], [h, h, z]]),
        Matrix::new([[m, h, h], [h, m, h], [h, h, m]]),
        Matrix::new([[z, o, o], [o, z, o], [o, o, z]]),
    ];
    (prop::sample::select(cells), rational_vector())
        .prop_map(|(p, s)| CoordinateChange::new(p, s).unwrap())
}

/// The change of a product is the product of the changes; the change commutes with the action on
/// points and is undone by the inverse change.
fn check_homomorphism(
    a: &AffineOp<3, Magnetic>,
    b: &AffineOp<3, Magnetic>,
    c: &CoordinateChange<3>,
    x: &Vector<Rational, 3>,
) -> Result<(), TestCaseError> {
    let (a2, b2) = (a.transformed(c).unwrap(), b.transformed(c).unwrap());
    let ab = a.compose(b).unwrap();
    prop_assert_eq!(ab.transformed(c), a2.compose(&b2));
    // The image of a point, in the new coordinates.
    let image = c.point(&a.point(x).unwrap()).unwrap();
    prop_assert_eq!(a2.point(&c.point(x).unwrap()), Ok(image));
    prop_assert_eq!(a2.transformed(&c.inverse().unwrap()), Ok(*a));
    prop_assert_eq!(a2.reverses_time(), a.reverses_time());
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn operations_form_a_group(a in operation(), b in operation(), c in operation()) {
        let ab_c = a.compose(&b).unwrap().compose(&c).unwrap();
        let a_bc = a.compose(&b.compose(&c).unwrap()).unwrap();
        prop_assert_eq!(ab_c, a_bc);
        prop_assert_eq!(a.compose(&SymOp::identity()), Ok(a));
        prop_assert_eq!(SymOp::identity().compose(&a), Ok(a));
        let inverse = a.inverse().unwrap();
        prop_assert_eq!(a.compose(&inverse), Ok(SymOp::identity()));
        prop_assert_eq!(inverse.compose(&a), Ok(SymOp::identity()));
        prop_assert_eq!(inverse.inverse(), Ok(a));
    }

    #[test]
    fn operations_act_on_points_directions_and_faces(
        a in operation(),
        b in operation(),
        x in rational_vector(),
        u in prop::array::uniform3(-3_i64..=3),
        h in prop::array::uniform3(-3_i64..=3),
    ) {
        let ab = a.compose(&b).unwrap();
        prop_assert_eq!(ab.point(&x), a.point(&b.point(&x).unwrap()));
        let (u, h) = (Vector::new(u), Vector::new(h));
        prop_assert_eq!(ab.direction(&u), a.direction(&b.direction(&u).unwrap()));
        prop_assert_eq!(ab.face(&h), a.face(&b.face(&h).unwrap()));
        // h · u is kept: a face holds a direction after the operation where it held it before.
        let (h2, u2) = (a.face(&h).unwrap(), a.direction(&u).unwrap());
        prop_assert_eq!(h2.dot(&u2), h.dot(&u));
        // In floating point, the image is the exact image to rounding.
        let exact = a.point(&x).unwrap().map(Rational::to_f64);
        let float = a.point_f64(&x.map(Rational::to_f64)).unwrap();
        for (e, f) in exact.components().iter().zip(float.components()) {
            prop_assert!((e - f).abs() <= 1e-14 * e.abs().max(1.0), "{e} against {f}");
        }
    }

    #[test]
    fn a_change_of_coordinates_is_a_homomorphism(
        a in operation(),
        b in operation(),
        c in change(),
        x in rational_vector(),
    ) {
        check_homomorphism(&a, &b, &c, &x)?;
    }

    #[test]
    fn a_change_to_a_centred_or_primitive_cubic_cell_is_a_homomorphism(
        a in cubic_operation(),
        b in cubic_operation(),
        c in centring_change(),
        x in rational_vector(),
    ) {
        check_homomorphism(&a, &b, &c, &x)?;
    }

    #[test]
    fn point_operations_change_as_affine_ones(
        w in word(&CUBIC),
        c in prop_oneof![change(), centring_change()],
    ) {
        let point = PointOp::<3>::new(w, (), NonMagnetic).unwrap();
        let changed = point.transformed(&c);
        prop_assert!(changed.is_ok());
        prop_assert_eq!(changed, point.to_affine().transformed(&c));
    }

    #[test]
    fn a_change_that_keeps_no_lattice_of_the_operation_is_refused(w in word(&CUBIC)) {
        // P = diag(2, 1, 1) doubles a: an operation that maps a onto b or c is no integer matrix
        // in the new basis.
        let two = Rational::integer(2).unwrap();
        let (z, o) = (Rational::ZERO, Rational::ONE);
        let c = CoordinateChange::of_basis(Matrix::new([[two, z, z], [z, o, z], [z, z, o]])).unwrap();
        let point = PointOp::<3>::new(w, (), NonMagnetic).unwrap();
        let keeps_a = w[(1, 0)] == 0 && w[(2, 0)] == 0;
        prop_assert_eq!(point.transformed(&c).is_ok(), keeps_a, "{:?}", w);
    }

    #[test]
    fn operations_change_as_in_the_current_crate(
        a in operation(),
        p in linear(),
        s in rational_vector(),
    ) {
        let c = CoordinateChange::new(p.to_rational().unwrap(), s).unwrap();
        let new = a.transformed(&c).unwrap();
        // The entries are small: exact in f64.
        #[allow(clippy::cast_precision_loss)]
        let to_f64 = |m: &Matrix<i64, 3>| m.rows().map(|r| r.map(|x| x as f64));
        let transformation = symcrys::CoordinateTransformation {
            linear_part: to_f64(&p),
            origin_shift: Some(*s.map(Rational::to_f64).components()),
        };
        let quantities = symcrys::CoordinateQuantities {
            operations: Some(vec![symcrys::AffineOperation {
                matrix: *a.linear_part().rows(),
                translation: Some(*a.translation_part().map(Rational::to_f64).components()),
            }]),
            ..symcrys::CoordinateQuantities::new()
        };
        let old = symcrys::change_of_coordinates(&transformation, &quantities).unwrap();
        let old = &old.operations.unwrap()[0];
        prop_assert_eq!(*new.linear_part().rows(), old.matrix);
        let w = new.translation_part().map(Rational::to_f64);
        for (x, y) in w.components().iter().zip(old.translation) {
            prop_assert!((x - y).abs() <= 1e-12 * x.abs().max(1.0), "{x} against {y}");
        }
    }
}

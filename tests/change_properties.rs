//! Changes of coordinates (P, p) form a group: composition is associative, the identity is
//! neutral, and a change followed by its inverse, or the inverse followed by the change, is the
//! identity. Read from floating point, a change carries points, directions, planes and the metric
//! as the textbook computation in plain floating point does, and its inverse carries them back.
//! Every change, its entries anywhere in the range of a fraction, is read back from its text.

use proptest::prelude::*;
use symcrys::{CoordinateChange, Error, Hkl, Matrix, Rational, Tolerance, Uvw, Vector};

/// Entries of a change between lattice bases, written in floating point.
fn entry() -> impl Strategy<Value = f64> {
    prop::sample::select(vec![
        0.0,
        1.0,
        -1.0,
        2.0,
        -2.0,
        0.5,
        -0.5,
        1.0 / 3.0,
        -1.0 / 3.0,
        2.0 / 3.0,
        -2.0 / 3.0,
        0.333_333_3,
        1.5,
    ])
}

/// The largest magnitude of the entries.
fn size(a: &[f64]) -> f64 {
    a.iter().fold(0.0_f64, |m, x| m.max(x.abs()))
}

/// Two computations agree within a few hundred units of rounding of `scale`, the size of the
/// terms they sum.
fn near(a: &[f64], b: &[f64], scale: f64) -> bool {
    a.iter()
        .zip(b)
        .all(|(&x, &y)| (x - y).abs() <= 1e-13 * scale.max(f64::MIN_POSITIVE))
}

/// The textbook computation in plain floating point (ITA 2016 eqs. (1.5.1.7), (1.5.2.2)–(1.5.2.4),
/// pp. 83–84): x′ = Q(x − p), u′ = Qu, h′ = hP, G′ = `PᵀGP`, with Q = P⁻¹ by cofactors.
mod plain {
    pub type M = [[f64; 3]; 3];

    pub fn inverse(m: &M) -> M {
        let c = |i: usize, j: usize| {
            let (r, s) = ((i + 1) % 3, (i + 2) % 3);
            let (u, v) = ((j + 1) % 3, (j + 2) % 3);
            m[r][u] * m[s][v] - m[r][v] * m[s][u]
        };
        let det = m[0][0] * c(0, 0) + m[0][1] * c(0, 1) + m[0][2] * c(0, 2);
        std::array::from_fn(|i| std::array::from_fn(|j| c(j, i) / det))
    }

    pub fn apply(m: &M, v: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| (0..3).map(|k| m[i][k] * v[k]).sum())
    }

    /// The row vector h times m.
    pub fn row_times(h: [f64; 3], m: &M) -> [f64; 3] {
        std::array::from_fn(|j| (0..3).map(|k| h[k] * m[k][j]).sum())
    }

    pub fn product(a: &M, b: &M) -> M {
        std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
    }

    pub fn transpose(m: &M) -> M {
        std::array::from_fn(|i| std::array::from_fn(|j| m[j][i]))
    }
}

fn rational() -> impl Strategy<Value = Rational> {
    (-6_i64..=6, 1_i64..=4).prop_map(|(n, d)| Rational::new(n, d).unwrap())
}

/// An index anywhere in the range of `i64`, its ends included.
fn index() -> impl Strategy<Value = i64> {
    prop_oneof![
        Just(i64::MIN),
        Just(i64::MAX),
        Just(i64::MIN + 1),
        -3_i64..=3,
        any::<i64>(),
    ]
}

/// The exact image `Σ_k m[k]·v[k]` of integer indices v under the rationals m of a row of a matrix,
/// computed in `i128` on the common denominator of the row, independently of the crate's
/// arithmetic: `Some` of numerator and denominator in lowest terms where both have a magnitude
/// below 2⁶³, the range of a `Rational`, and `None` where they do not.
fn exact_image(m: [Rational; 3], v: [i64; 3]) -> Option<Rational> {
    fn gcd(a: i128, b: i128) -> i128 {
        if b == 0 { a.abs() } else { gcd(b, a % b) }
    }
    let lcm = |a: i128, b: i128| a / gcd(a, b) * b;
    let den = m.iter().fold(1_i128, |d, x| lcm(d, i128::from(x.denom())));
    // The entries of the rows of the changes of `change()` are small: each term is below 2¹⁰⁵.
    assert!(den < 1 << 40);
    let num: i128 = m
        .iter()
        .zip(v)
        .map(|(x, c)| i128::from(x.numer()) * (den / i128::from(x.denom())) * i128::from(c))
        .sum();
    let g = gcd(num, den).max(1);
    let (num, den) = (num / g, den / g);
    let fits = |x: i128| x.unsigned_abs() < 1 << 63;
    (fits(num) && fits(den))
        .then(|| Rational::new(i64::try_from(num).unwrap(), i64::try_from(den).unwrap()).unwrap())
}

fn change() -> impl Strategy<Value = CoordinateChange<3>> {
    (
        prop::array::uniform3(prop::array::uniform3(rational())),
        prop::array::uniform3(rational()),
    )
        .prop_filter_map("not singular", |(p, shift)| {
            CoordinateChange::new(Matrix::new(p), Vector::new(shift)).ok()
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn changes_of_coordinates_form_a_group(a in change(), b in change(), c in change()) {
        let identity = CoordinateChange::identity();
        prop_assert_eq!(a.then(&identity).unwrap(), a);
        prop_assert_eq!(identity.then(&a).unwrap(), a);
        let inverse = a.inverse().unwrap();
        prop_assert_eq!(a.then(&inverse).unwrap(), identity);
        prop_assert_eq!(inverse.then(&a).unwrap(), identity);
        prop_assert_eq!(inverse.inverse().unwrap(), a);
        let ab = a.then(&b).unwrap();
        prop_assert_eq!(ab.then(&c).unwrap(), a.then(&b.then(&c).unwrap()).unwrap());
        prop_assert_eq!(ab.inverse().unwrap(), b.inverse().unwrap().then(&inverse).unwrap());
        // The new origin p, in the new coordinates, is the origin: Q·p + q = 0.
        let back = inverse.linear_part().checked_apply(a.origin_shift()).unwrap();
        prop_assert!(back.checked_add(inverse.origin_shift()).unwrap().is_zero());
    }

    #[test]
    fn a_change_read_from_floats_agrees_with_the_textbook_computation(
        p in prop::array::uniform3(prop::array::uniform3(entry())),
        shift in prop::array::uniform3(prop::sample::select(vec![0.0, 0.25, -0.5, 1.0 / 3.0, -2.0 / 3.0, 0.1234, 1e-4, 0.414_213_562_373_095_1])),
        x in prop::array::uniform3(-10.0..10.0_f64),
        h in prop::array::uniform3(-5_i32..=5),
    ) {
        let change = match CoordinateChange::read_with(Matrix::new(p), Vector::new(shift), Tolerance::default()) {
            Ok(change) => change,
            Err(e) => {
                // The entries are fractions of small denominators: only a singular P is refused,
                // and a shift that is no fraction written to rounding.
                let written = |x: f64| [0.0, 0.25, -0.5, 1.0 / 3.0, -2.0 / 3.0].contains(&x);
                prop_assert!(
                    matches!(e, Error::Singular { .. })
                        || matches!(e, Error::NotWrittenFraction { value, .. } if !written(value)),
                    "{e:?}"
                );
                return Ok(());
            }
        };
        prop_assert!(shift.iter().all(|&x| [0.0, 0.25, -0.5, 1.0 / 3.0, -2.0 / 3.0].contains(&x)));
        // P as the change reads it: each entry the fraction it is written to.
        let pf = *change.linear_part().map(Rational::to_f64).rows();
        let origin = *change.origin_shift().map(Rational::to_f64).components();
        let q = plain::inverse(&pf);
        // Indices are carried exactly, as the exact vectors of their integers.
        let indices = h.map(i64::from);
        let exact = Vector::new(h.map(Rational::from));
        prop_assert_eq!(change.direction(Uvw(indices)), change.direction(exact));
        prop_assert_eq!(change.face(Hkl(indices)), change.face(exact));
        let h = h.map(f64::from);
        let g = [[1.0, 0.2, 0.0], [0.2, 2.0, 0.3], [0.0, 0.3, 3.0]];
        let moved: [f64; 3] = std::array::from_fn(|i| x[i] - origin[i]);
        // Q from cofactors carries a relative error of about the condition of P times ε: the
        // bounds of what goes through Q grow with it.
        let condition = 3.0 * size(pf.as_flattened()) * size(q.as_flattened());
        let point = change.point(Vector::new(x)).unwrap();
        let scale = condition * 3.0 * size(q.as_flattened()) * size(&moved);
        prop_assert!(near(point.components(), &plain::apply(&q, moved), scale), "{point:?}");
        let direction = change.direction(Vector::new(x)).unwrap();
        let scale = condition * 3.0 * size(q.as_flattened()) * size(&x);
        prop_assert!(near(direction.components(), &plain::apply(&q, x), scale), "{direction:?}");
        let face = change.face(Vector::new(h)).unwrap();
        let scale = 3.0 * size(&h) * size(pf.as_flattened());
        prop_assert!(near(face.components(), &plain::row_times(h, &pf), scale), "{face:?}");
        let metric = change.metric(&Matrix::new(g)).unwrap();
        let expected = plain::product(&plain::transpose(&pf), &plain::product(&g, &pf));
        let scale = 9.0 * size(pf.as_flattened()).powi(2) * size(g.as_flattened());
        prop_assert!(near(metric.rows().as_flattened(), expected.as_flattened(), scale), "{metric:?}");
        // The inverse change (Q, −Qp) carries the point back.
        let back = change.inverse().unwrap();
        let inverse = back.linear_part().map(Rational::to_f64);
        prop_assert!(near(inverse.rows().as_flattened(), q.as_flattened(), condition * size(q.as_flattened())));
        let again = back.point(point).unwrap();
        let scale = condition * 9.0 * (size(&x) + size(&origin) + 1.0);
        prop_assert!(near(again.components(), &x, scale), "{again:?} against {x:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn indices_anywhere_in_the_range_of_i64_change_exactly_or_overflow(
        change in change(),
        u in prop::array::uniform3(index()),
        h in prop::array::uniform3(index()),
    ) {
        // [uvw]′ = Q[uvw], row i of Q; (hkl)′ = (hkl)P, column j of P.
        let q = *change.inverse_linear_part().rows();
        let p = *change.linear_part().rows();
        let expected = |images: [Option<Rational>; 3], operation: &'static str| {
            if images.iter().all(Option::is_some) {
                Ok(Vector::new(images.map(Option::unwrap)))
            } else {
                Err(Error::Overflow { operation })
            }
        };
        let directions = std::array::from_fn(|i| exact_image(q[i], u));
        prop_assert_eq!(
            change.direction(Uvw(u)),
            expected(directions, "CoordinateChange::direction")
        );
        let faces = std::array::from_fn(|j| exact_image(std::array::from_fn(|k| p[k][j]), h));
        prop_assert_eq!(change.face(Hkl(h)), expected(faces, "CoordinateChange::face"));
    }
}

/// A fraction anywhere in the range of `Rational`: zero, small ones, and numerators and
/// denominators at its ends.
fn any_rational() -> impl Strategy<Value = Rational> {
    let part = || {
        prop_oneof![
            1_i64..=12,
            Just(i64::MAX),
            Just(i64::MAX - 1),
            (1_i64 << 62)..=i64::MAX
        ]
    };
    (part(), part(), any::<bool>(), 0_u8..4).prop_map(|(n, d, negative, kind)| {
        let n = if negative { -n } else { n };
        match kind {
            0 => Rational::ZERO,
            1 => Rational::try_from(n).unwrap(),
            _ => Rational::new(n, d).unwrap(),
        }
    })
}

/// A change in one, two or three dimensions whose entries are fractions anywhere in their range,
/// most of those off the diagonal zero or small, so that Q fits.
fn any_change<const N: usize>() -> impl Strategy<Value = CoordinateChange<N>> {
    let off = prop_oneof![
        4 => Just(Rational::ZERO),
        2 => rational(),
        1 => any_rational(),
    ];
    (
        prop::collection::vec(any_rational(), N),
        prop::collection::vec(off, N * N),
        prop::collection::vec(any_rational(), N),
    )
        .prop_filter_map("not singular, Q fits", |(diagonal, p, shift)| {
            let entry = |i: usize, j: usize| if i == j { diagonal[i] } else { p[i * N + j] };
            let rows = std::array::from_fn(|i| std::array::from_fn(|j| entry(i, j)));
            let shift = std::array::from_fn(|i| shift[i]);
            CoordinateChange::new(Matrix::new(rows), Vector::new(shift)).ok()
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn every_change_is_read_back_from_its_text(
        one in any_change::<1>(),
        two in any_change::<2>(),
        three in any_change::<3>(),
        small in change(),
    ) {
        prop_assert_eq!(one.to_string().parse(), Ok(one));
        prop_assert_eq!(two.to_string().parse(), Ok(two));
        prop_assert_eq!(three.to_string().parse(), Ok(three));
        prop_assert_eq!(small.to_string().parse(), Ok(small));
        // In parentheses and with spaces after the commas, as print writes it.
        let printed = format!("({})", small.to_string().replace(',', ", ").replace(';', "; "));
        prop_assert_eq!(printed.parse(), Ok(small));
    }
}

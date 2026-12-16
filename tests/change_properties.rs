//! Changes of coordinates (P, p) form a group: composition is associative, the identity is
//! neutral, and a change followed by its inverse, or the inverse followed by the change, is the
//! identity. Read from floating point, a change carries points, directions, planes and the metric
//! as the textbook computation in plain floating point does, and its inverse carries them back.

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

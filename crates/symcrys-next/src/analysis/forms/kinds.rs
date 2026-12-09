//! The kind of a crystal form from its faces: their number and their eigensymmetry, the
//! orthogonal maps that permute them, found exactly in a metric of the crystal family without
//! special lengths or angles (ITA 2016 § 3.2.1.2.4, p. 723); where those leave two kinds, the
//! geometry their names state ([`Kind`]).

use std::convert::Infallible;

use super::{FormFamily, Kind};
use crate::analysis::classification::order_of_angle;
use crate::analysis::wyckoff::subspaces::{SMALL, key};
use crate::catalogue::PointGroupKey;
use crate::group::action;
use crate::lattice::indices::reduce_indices;
use crate::math::normal_form::nullspace;
use crate::math::{Matrix, Rational, Vector};
use crate::op::PointOp;

/// A face reduced to its primitive indices.
pub(super) fn primitive<const N: usize>(v: [i64; N]) -> [i64; N] {
    reduce_indices(v).expect("a face of a point group is small and not zero")
}

fn rational<const N: usize>(v: [i64; N]) -> Vector<Rational, N> {
    Vector::new(v.map(|x| Rational::integer(x).expect(SMALL)))
}

fn rational_matrix<const N: usize>(m: &Matrix<i64, N>) -> Matrix<Rational, N> {
    Matrix::new(
        m.rows()
            .map(|row| row.map(|x| Rational::integer(x).expect(SMALL))),
    )
}

/// h·T for a face h.
fn image<const N: usize>(t: &Matrix<Rational, N>, h: &Vector<Rational, N>) -> Vector<Rational, N> {
    t.transpose().checked_apply(h).expect(SMALL)
}

fn trace<const N: usize>(m: &Matrix<Rational, N>) -> Rational {
    (0..N)
        .try_fold(Rational::ZERO, |s, i| s.checked_add(m.rows()[i][i]))
        .expect(SMALL)
}

/// The kind of an operation of a point group: whether it is proper, and the n of n or n̄, from its
/// determinant and trace. The rotation part ±W of an operation of odd dimension turns by θ with
/// ±tr W = (N − 2) + 2 cos θ ([`order_of_angle`]); an improper operation of even dimension is a
/// reflection.
fn kind_of<const N: usize>(t: &Matrix<Rational, N>) -> (bool, u8) {
    let trace = trace(t);
    assert!(trace.is_integer(), "an eigensymmetry is crystallographic");
    let proper = t.det().expect(SMALL).signum() > 0;
    let dimension = i64::try_from(N).expect("a small dimension");
    if !proper && N.is_multiple_of(2) {
        // det W = −1 with eigenvalues ±1 and tr W = N − 2 only for one −1: a reflection.
        assert!(
            trace.numer() == dimension - 2,
            "an eigensymmetry of a form is crystallographic"
        );
        return (false, 2);
    }
    let rotation_trace = if proper {
        trace.numer()
    } else {
        -trace.numer()
    };
    let order = order_of_angle(i128::from(rotation_trace) - i128::from(dimension - 2))
        .expect("an eigensymmetry of a form is crystallographic");
    (proper, order)
}

/// The kinds of the operations of a group, sorted: equal for two groups of one type.
fn signature<const N: usize>(group: &[Matrix<Rational, N>]) -> Vec<(bool, u8)> {
    let mut kinds: Vec<(bool, u8)> = group.iter().map(kind_of).collect();
    kinds.sort_unstable();
    kinds
}

/// The signature of a point group of the catalogue, by the same count.
fn signature_of_group<K: PointGroupKey<Operation = PointOp<N>>, const N: usize>(
    key: K,
) -> Vec<(bool, u8)> {
    let group: Vec<Matrix<Rational, N>> = K::settings_of(key)[0]
        .operations()
        .iter()
        .map(|op| rational_matrix(op.linear_part()))
        .collect();
    signature(&group)
}

/// The eigensymmetry of a form: every linear map T, orthogonal in the metric `metric` of the
/// faces, that permutes its faces (h ↦ h·T); `None` where the faces span fewer than N − 1
/// dimensions, so that every rotation about their span keeps them (a Curie group: the pedion and
/// the pinacoid of three dimensions). For faces that span N − 1 dimensions the map keeps the
/// normal of their span up to its sign. T maps rational faces onto rational faces, so it is
/// rational; the faces of an orbit of a point group have equal length in a metric its holohedry
/// keeps, so that matching their mutual products makes T orthogonal.
pub(super) fn eigensymmetry<const N: usize>(
    faces: &[[i64; N]],
    metric: &Matrix<i64, N>,
) -> Option<Vec<Matrix<Rational, N>>> {
    let dot = |a: &[i64; N], b: &[i64; N]| -> i64 {
        Vector::new(*a)
            .dot(&metric.checked_apply(&Vector::new(*b)).expect(SMALL))
            .expect(SMALL)
    };
    // A basis of the span, of faces, and the images each vector of the basis may have.
    let mut basis: Vec<[i64; N]> = Vec::new();
    for h in faces {
        let mut with = basis.clone();
        with.push(*h);
        if key(&with).len() > basis.len() {
            basis = with;
        }
    }
    let spanned = basis.len();
    if N > spanned + 1 {
        return None;
    }
    let mut images: Vec<Vec<[i64; N]>> = vec![faces.to_vec(); spanned];
    if spanned < N {
        // The normal z of the span: z·G*·h = 0 for every face h.
        let rows: Vec<[i64; N]> = basis
            .iter()
            .map(|b| {
                *metric
                    .checked_apply(&Vector::new(*b))
                    .expect(SMALL)
                    .components()
            })
            .collect();
        let z = primitive(nullspace(&rows)[0]);
        basis.push(z);
        images.push(vec![z, z.map(|x| -x)]);
    }
    let inverse = Matrix::new(std::array::from_fn(|i| basis[i]))
        .inverse()
        .expect("a basis of faces is not singular");
    let set: Vec<Vector<Rational, N>> = faces.iter().map(|&h| rational(h)).collect();
    let mut out: Vec<Matrix<Rational, N>> = Vec::new();
    let mut chosen: Vec<[i64; N]> = Vec::new();
    extend(
        &basis,
        &images,
        &dot,
        &mut chosen,
        &mut |images: &[[i64; N]]| {
            // b·T = p for each vector b of the basis and its image p.
            let p = Matrix::new(std::array::from_fn(|i| *rational(images[i]).components()));
            let t = inverse.checked_mul(&p).expect(SMALL);
            if set.iter().all(|h| set.contains(&image(&t, h))) && !out.contains(&t) {
                out.push(t);
            }
        },
    );
    Some(out)
}

/// Every choice of images of the vectors of a basis with their mutual products: the first
/// `chosen.len()` are chosen, the next is tried among its candidates.
fn extend<const N: usize>(
    basis: &[[i64; N]],
    images: &[Vec<[i64; N]>],
    dot: &dyn Fn(&[i64; N], &[i64; N]) -> i64,
    chosen: &mut Vec<[i64; N]>,
    found: &mut dyn FnMut(&[[i64; N]]),
) {
    let i = chosen.len();
    if i == basis.len() {
        found(chosen);
        return;
    }
    for p in &images[i] {
        if (0..i).all(|j| dot(p, &chosen[j]) == dot(&basis[i], &basis[j]))
            && dot(p, p) == dot(&basis[i], &basis[i])
        {
            chosen.push(*p);
            extend(basis, images, dot, chosen, found);
            chosen.pop();
        }
    }
}

/// The highest order of the rotations of an eigensymmetry about the normal of a mirror that fixes
/// the face `f`; 0 where no mirror does.
fn mirror_axis<const N: usize>(group: &[Matrix<Rational, N>], f: [i64; N]) -> u8 {
    let reflection =
        Rational::integer(i64::try_from(N).expect("a small dimension") - 2).expect(SMALL);
    let f = rational(f);
    let mut axis = 0;
    for m in group {
        if m.det().expect(SMALL).signum() > 0 || trace(m) != reflection || image(m, &f) != f {
            continue;
        }
        // The normal: a row of I − M that is not zero; M reverses it.
        let v = (0..N)
            .map(|i| {
                Vector::new(std::array::from_fn(|j| {
                    let identity = Rational::integer(i64::from(i == j)).expect(SMALL);
                    identity.checked_sub(m.rows()[i][j]).expect(SMALL)
                }))
            })
            .find(|v: &Vector<Rational, N>| v.components().iter().any(|x| !x.is_zero()))
            .expect("a reflection is not the identity");
        let Ok(rotations) = action::stabiliser(group, |r| {
            Ok::<_, Infallible>(r.det().expect(SMALL).signum() > 0 && image(r, &v) == v)
        });
        let order = rotations.len();
        axis = axis.max(u8::try_from(order).expect("a rotation has order at most 6"));
    }
    axis
}

/// The kind of the form with these faces: of the kinds of the family with their number and
/// eigensymmetry, the one whose geometry they have.
///
/// # Panics
///
/// Where faces, eigensymmetry and geometry leave no kind or more than one, a fault of the crate's
/// data.
pub(super) fn form_type<K: FormFamily<N>, const N: usize>(
    faces: &[[i64; N]],
    metric: &Matrix<i64, N>,
) -> K::Kind {
    let group = eigensymmetry(faces, metric);
    let observed = group.as_deref().map(signature);
    let candidates: Vec<K::Kind> = <K::Kind as Kind<N>>::ALL
        .iter()
        .copied()
        .filter(|t| {
            t.faces() == faces.len() && t.eigensymmetry_group().map(signature_of_group) == observed
        })
        .collect();
    if let [t] = candidates[..] {
        return t;
    }
    let group = group.expect("the kinds of a Curie eigensymmetry differ in their number of faces");
    let axis = mirror_axis(&group, faces[0]);
    let by_axis: Vec<K::Kind> = candidates
        .into_iter()
        .filter(|t| t.mirror_axis().is_none_or(|n| n == axis))
        .collect();
    if let [t] = by_axis[..] {
        return t;
    }
    let condition = K::condition_of(faces[0]);
    let by_condition: Vec<K::Kind> = by_axis
        .into_iter()
        .filter(|t| t.hhl_condition() == condition)
        .collect();
    match by_condition[..] {
        [t] => t,
        _ => panic!("faces, eigensymmetry and geometry decide the kind of a form"),
    }
}

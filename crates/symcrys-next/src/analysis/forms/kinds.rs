//! The kind of a crystal form from its faces: their number and their eigensymmetry, the
//! orthogonal maps that permute them, found exactly in a metric of the crystal family without
//! special lengths or angles (ITA 2016 § 3.2.1.2.4, p. 723); where those leave two kinds, the
//! geometry their names state ([`Kind`]).

use std::convert::Infallible;

use super::{FormFamily, Kind};
use crate::analysis::wyckoff::subspaces::{SMALL, key};
use crate::catalogue::PointGroupKey;
use crate::catalogue::point_group::{signature_of_kinds, with_signature};
use crate::group::action;
use crate::lattice::indices::reduce_indices;
use crate::math::integer::lcm_i64;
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

/// h·T for a face h.
fn image<const N: usize>(t: &Matrix<Rational, N>, h: &Vector<Rational, N>) -> Vector<Rational, N> {
    t.transpose().checked_apply(h).expect(SMALL)
}

fn trace<const N: usize>(m: &Matrix<Rational, N>) -> Rational {
    (0..N)
        .try_fold(Rational::ZERO, |s, i| s.checked_add(m.rows()[i][i]))
        .expect(SMALL)
}

/// The point group of the family whose type the eigensymmetry `group` is, named by the
/// [`signature`](crate::catalogue::point_group::signature) of its operations
/// (`docs/conventions.md`, "Groups of a list of operations").
///
/// # Panics
///
/// Where the eigensymmetry is no point group of the family, a fault of the crate.
fn group_of<G, const N: usize>(group: &[Matrix<Rational, N>]) -> G
where
    G: PointGroupKey<Operation = PointOp<N>>,
{
    let kind = |t: &Matrix<Rational, N>| {
        let det = t.det().expect(SMALL);
        let trace = trace(t);
        assert!(
            det.is_integer() && trace.is_integer(),
            "an eigensymmetry of a form is crystallographic"
        );
        (det.numer(), trace.numer(), false)
    };
    with_signature(&signature_of_kinds(group.iter().map(kind)))
        .expect("an eigensymmetry of a form is a point group of its family")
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
    // A vector with its image under the metric, whose dot product with a vector is their product
    // in the metric.
    let with_metric = |h: [i64; N]| -> Candidate<N> {
        (
            Vector::new(h),
            metric.checked_apply(&Vector::new(h)).expect(SMALL),
        )
    };
    // A basis of the span, of faces, and the images each vector of the basis may have.
    let mut basis: Vec<[i64; N]> = Vec::new();
    for h in faces {
        if basis.len() == N {
            break;
        }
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
    let mut images: Vec<Vec<Candidate<N>>> =
        vec![faces.iter().map(|&h| with_metric(h)).collect(); spanned];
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
        images.push(vec![with_metric(z), with_metric(z.map(|x| -x))]);
    }
    let gram: Vec<Vec<i64>> = basis
        .iter()
        .map(|&a| {
            let a = with_metric(a).1;
            basis
                .iter()
                .map(|&b| Vector::new(b).dot(&a).expect(SMALL))
                .collect()
        })
        .collect();
    let inverse = Matrix::new(std::array::from_fn(|i| basis[i]))
        .inverse()
        .expect("a basis of faces is not singular");
    // B⁻¹ = A/L with an integer matrix A: h·T = h·A·P/L is a face h′ exactly where
    // h·A·P = L·h′, which is decided in integers.
    let l = inverse
        .rows()
        .iter()
        .flatten()
        .try_fold(1, |l, x| lcm_i64(l, x.denom()))
        .expect(SMALL);
    let a: Matrix<i64, N> = Matrix::new(
        inverse
            .rows()
            .map(|row| row.map(|x| x.numer().checked_mul(l / x.denom()).expect(SMALL))),
    );
    let through_a: Vec<Vector<i64, N>> = faces
        .iter()
        .map(|&h| a.transpose().checked_apply(&Vector::new(h)).expect(SMALL))
        .collect();
    let scaled: std::collections::HashSet<[i64; N]> = faces
        .iter()
        .map(|h| h.map(|x| x.checked_mul(l).expect(SMALL)))
        .collect();
    let mut out: Vec<Matrix<Rational, N>> = Vec::new();
    let mut chosen: Vec<&Candidate<N>> = Vec::new();
    extend(
        &gram,
        &images,
        &mut chosen,
        &mut |images: &[&Candidate<N>]| {
            // b·T = p for each vector b of the basis and its image p.
            let p = Matrix::new(std::array::from_fn(|i| *images[i].0.components()));
            let permutes = through_a.iter().all(|ha| {
                scaled.contains(p.transpose().checked_apply(ha).expect(SMALL).components())
            });
            if permutes {
                let ap = a.checked_mul(&p).expect(SMALL);
                let t = Matrix::new(
                    ap.rows()
                        .map(|row| row.map(|x| Rational::new(x, l).expect(SMALL))),
                );
                if !out.contains(&t) {
                    out.push(t);
                }
            }
        },
    );
    Some(out)
}

/// A candidate image of a vector of a basis, with its image under the metric.
type Candidate<const N: usize> = (Vector<i64, N>, Vector<i64, N>);

/// Every choice of images of the vectors of a basis with their mutual products `gram` in the
/// metric: the first `chosen.len()` are chosen, the next is tried among its candidates.
fn extend<'a, const N: usize>(
    gram: &[Vec<i64>],
    images: &'a [Vec<Candidate<N>>],
    chosen: &mut Vec<&'a Candidate<N>>,
    found: &mut dyn FnMut(&[&Candidate<N>]),
) {
    let i = chosen.len();
    if i == gram.len() {
        found(chosen);
        return;
    }
    let dot = |a: &Candidate<N>, b: &Candidate<N>| a.0.dot(&b.1).expect(SMALL);
    for p in &images[i] {
        if dot(p, p) == gram[i][i] && (0..i).all(|j| dot(p, chosen[j]) == gram[i][j]) {
            chosen.push(p);
            extend(gram, images, chosen, found);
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
    let observed = group.as_deref().map(group_of);
    let candidates: Vec<K::Kind> = <K::Kind as Kind<N>>::ALL
        .iter()
        .copied()
        .filter(|t| t.faces() == faces.len() && t.eigensymmetry_group() == observed)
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
        .filter(|t| t.condition() == condition)
        .collect();
    match by_condition[..] {
        [t] => t,
        _ => panic!("faces, eigensymmetry and geometry decide the kind of a form"),
    }
}

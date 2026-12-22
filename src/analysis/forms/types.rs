//! The type of a crystal form from its faces: their number and their eigensymmetry, the
//! orthogonal maps that permute them, found exactly in a metric of the crystal family without
//! special lengths or angles (ITA 2016 § 3.2.1.2.4, p. 723); where those leave two types, the
//! geometry their names state ([`FormTypeData`]).

use std::convert::Infallible;

use super::{FormFamily, FormTypeData};
use crate::analysis::wyckoff::subspaces::{SMALL, key};
use crate::basis::indices::reduce_indices;
use crate::catalogue::PointGroupKey;
use crate::catalogue::point_group::{signature_of_kinds, with_signature};
use crate::group::action;
use crate::math::integer::lcm_i64;
use crate::math::normal_form::nullspace;
use crate::math::{Matrix, Rational, Vector};
use crate::op::PointOp;

/// A face reduced to its primitive indices.
pub(super) fn primitive<const N: usize>(v: [i64; N]) -> [i64; N] {
    reduce_indices(v).expect("a face of a point group is small and not zero")
}

/// The rows times the least common multiple L > 0 of the denominators of all their entries, and L.
pub(super) fn over_common_denominator<const N: usize, const M: usize>(
    rows: [[Rational; N]; M],
) -> ([[i64; N]; M], i64) {
    let l = rows
        .iter()
        .flatten()
        .try_fold(1, |l, x| lcm_i64(l, x.denom()))
        .expect(SMALL);
    let scaled = |x: Rational| x.numer().checked_mul(l / x.denom()).expect(SMALL);
    (rows.map(|row| row.map(scaled)), l)
}

/// The elements T of an eigensymmetry, each as the integer matrix L·T with the denominator L > 0
/// of all of them.
pub(super) struct ScaledEigensymmetry<const N: usize> {
    pub(super) elements: Vec<Matrix<i64, N>>,
    pub(super) denominator: i64,
}

impl<const N: usize> ScaledEigensymmetry<N> {
    /// det T, of L·T.
    fn det(&self, m: &Matrix<i64, N>) -> Rational {
        let power = (0..N).try_fold(1_i64, |p, _| p.checked_mul(self.denominator));
        Rational::new(m.det().expect(SMALL), power.expect(SMALL)).expect(SMALL)
    }

    /// tr T, of L·T.
    fn trace(&self, m: &Matrix<i64, N>) -> Rational {
        let sum = (0..N).try_fold(0_i64, |s, i| s.checked_add(m.rows()[i][i]));
        Rational::new(sum.expect(SMALL), self.denominator).expect(SMALL)
    }

    /// Whether h·T = h, of L·T.
    fn keeps(&self, m: &Matrix<i64, N>, h: [i64; N]) -> bool {
        let image = m.transpose().checked_apply(&Vector::new(h)).expect(SMALL);
        let scaled = h.map(|x| x.checked_mul(self.denominator).expect(SMALL));
        *image.components() == scaled
    }
}

/// The point group of the family whose type the eigensymmetry `group` is, named by the
/// [`signature`](crate::catalogue::point_group::signature) of its operations
/// (`docs/conventions.md`, "Groups of a list of operations").
///
/// # Panics
///
/// Where the eigensymmetry is no point group of the family, a fault of the crate.
fn group_of<G, const N: usize>(group: &ScaledEigensymmetry<N>) -> G
where
    G: PointGroupKey<Operation = PointOp<N>>,
{
    let kind = |t: &Matrix<i64, N>| {
        let det = group.det(t);
        let trace = group.trace(t);
        assert!(
            det.is_integer() && trace.is_integer(),
            "an eigensymmetry of a form is crystallographic"
        );
        (det.numer(), trace.numer(), false)
    };
    with_signature(&signature_of_kinds(group.elements.iter().map(kind)))
        .expect("an eigensymmetry of a form is a point group of its family")
}

/// The eigensymmetry of a form: every linear map T, orthogonal in the metric `metric` of the
/// faces, that permutes its faces (h ↦ h·T); `None` where the faces span fewer than N − 1
/// dimensions, so that every rotation about their span keeps them (a Curie group: the pedion and
/// the pinacoid of three dimensions). For faces that span N − 1 dimensions the map keeps the
/// normal of their span up to its sign. T maps rational faces onto rational faces, so it is
/// rational; the faces of an orbit of a point group have equal length in a metric its holohedry
/// keeps, so that matching their mutual products makes T orthogonal.
///
/// The faces are the orbit of their first face f under the `operations` W (h ↦ h·W), which keep
/// the metric, so that they are elements of the eigensymmetry. An element T maps f onto a face f·W,
/// and T·W⁻¹ keeps f: the eigensymmetry is the set of the products S·W of the elements S that keep
/// f with the operations W, and only those S are searched.
pub(super) fn eigensymmetry<const N: usize>(
    faces: &[[i64; N]],
    metric: &Matrix<i64, N>,
    operations: &[[[i64; N]; N]],
) -> Option<ScaledEigensymmetry<N>> {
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
    // The candidate images: the faces, and the normal of their span with its opposite; the images
    // each vector of the basis may have, as indices into them: the first face, the first vector
    // of the basis, onto itself.
    let mut candidates: Vec<Candidate<N>> = faces.iter().map(|&h| with_metric(h)).collect();
    let mut images: Vec<Vec<usize>> = vec![(0..faces.len()).collect(); spanned];
    images[0] = vec![0];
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
        images.push(vec![candidates.len(), candidates.len() + 1]);
        candidates.push(with_metric(z));
        candidates.push(with_metric(z.map(|x| -x)));
    }
    // The products bᵢ·G*·bⱼ of the vectors of the basis.
    let gram: Vec<Vec<i64>> = basis
        .iter()
        .map(|&a| {
            basis
                .iter()
                .map(|&b| Vector::new(a).dot(&with_metric(b).1).expect(SMALL))
                .collect()
        })
        .collect();
    // B⁻¹ = A/L with an integer matrix A: h·T = h·A·P/L is a face h′ exactly where
    // h·A·P = L·h′, which is decided in integers.
    let inverse = Matrix::<i64, N>::new(std::array::from_fn(|i| basis[i]))
        .inverse()
        .expect("the vectors of a basis are independent");
    let (a, l) = over_common_denominator(*inverse.rows());
    let a = Matrix::new(a);
    let through_a: Vec<Vector<i64, N>> = faces
        .iter()
        .map(|&h| a.transpose().checked_apply(&Vector::new(h)).expect(SMALL))
        .collect();
    let scaled: std::collections::HashSet<[i64; N]> = faces
        .iter()
        .map(|h| h.map(|x| x.checked_mul(l).expect(SMALL)))
        .collect();
    // The elements that keep the first face, each as A·P = L·S.
    let mut keeping: Vec<Matrix<i64, N>> = Vec::new();
    let mut chosen: Vec<usize> = Vec::new();
    extend(
        &gram,
        &images,
        &candidates,
        &mut chosen,
        &mut |images: &[usize]| {
            // b·T = p for each vector b of the basis and its image p.
            let p = Matrix::new(std::array::from_fn(|i| {
                *candidates[images[i]].0.components()
            }));
            let permutes = through_a.iter().all(|ha| {
                scaled.contains(p.transpose().checked_apply(ha).expect(SMALL).components())
            });
            if permutes {
                keeping.push(a.checked_mul(&p).expect(SMALL));
            }
        },
    );
    // The products S·W, each once, as L·S·W.
    let mut seen: std::collections::HashSet<[[i64; N]; N]> = std::collections::HashSet::new();
    let mut elements: Vec<Matrix<i64, N>> = Vec::new();
    for s in &keeping {
        for w in operations {
            let sw = s.checked_mul(&Matrix::new(*w)).expect(SMALL);
            if seen.insert(*sw.rows()) {
                elements.push(sw);
            }
        }
    }
    Some(ScaledEigensymmetry {
        elements,
        denominator: l,
    })
}

/// A candidate image of a vector of a basis, with its image under the metric.
type Candidate<const N: usize> = (Vector<i64, N>, Vector<i64, N>);

/// Every choice of images of the vectors of a basis with their mutual products `gram` in the
/// metric, of the candidates: the first `chosen.len()` are chosen, the next is tried among its
/// candidates.
fn extend<const N: usize>(
    gram: &[Vec<i64>],
    images: &[Vec<usize>],
    candidates: &[Candidate<N>],
    chosen: &mut Vec<usize>,
    found: &mut dyn FnMut(&[usize]),
) {
    let i = chosen.len();
    if i == gram.len() {
        found(chosen);
        return;
    }
    let dot = |a: usize, b: usize| candidates[a].0.dot(&candidates[b].1).expect(SMALL);
    for &p in &images[i] {
        if dot(p, p) == gram[i][i] && (0..i).all(|j| dot(p, chosen[j]) == gram[i][j]) {
            chosen.push(p);
            extend(gram, images, candidates, chosen, found);
            chosen.pop();
        }
    }
}

/// The highest order of the rotations of an eigensymmetry about the normal of a mirror that fixes
/// the face `f`; 0 where no mirror does.
fn mirror_axis<const N: usize>(group: &ScaledEigensymmetry<N>, f: [i64; N]) -> u8 {
    let reflection =
        Rational::try_from(i64::try_from(N).expect("a small dimension") - 2).expect(SMALL);
    let l = group.denominator;
    let mut axis = 0;
    for m in &group.elements {
        if m.det().expect(SMALL).signum() > 0 || group.trace(m) != reflection || !group.keeps(m, f)
        {
            continue;
        }
        // The normal: a row of L·I − L·M that is not zero; M reverses it.
        let v = (0..N)
            .map(|i| -> [i64; N] {
                std::array::from_fn(|j| {
                    let identity = if i == j { l } else { 0 };
                    identity.checked_sub(m.rows()[i][j]).expect(SMALL)
                })
            })
            .find(|v| v.iter().any(|&x| x != 0))
            .expect("a reflection is not the identity");
        let Ok(rotations) = action::stabiliser(&group.elements, |r| {
            Ok::<_, Infallible>(r.det().expect(SMALL).signum() > 0 && group.keeps(r, v))
        });
        let order = rotations.len();
        axis = axis.max(u8::try_from(order).expect("a rotation has order at most 6"));
    }
    axis
}

/// The type of the form with these faces: of the types of the family with their number and
/// eigensymmetry, the one whose geometry they have. The faces are the orbit of the first under
/// the `operations`, which keep the metric ([`eigensymmetry`]).
///
/// # Panics
///
/// Where faces, eigensymmetry and geometry leave no type or more than one, a fault of the crate's
/// data.
pub(super) fn form_type<K: FormFamily<N>, const N: usize>(
    faces: &[[i64; N]],
    metric: &Matrix<i64, N>,
    operations: &[[[i64; N]; N]],
) -> K::FormType {
    let group = eigensymmetry(faces, metric, operations);
    let observed = group.as_ref().map(group_of);
    let candidates: Vec<K::FormType> = <K::FormType as FormTypeData<N>>::ALL
        .iter()
        .copied()
        .filter(|t| t.faces() == faces.len() && t.eigensymmetry_group() == observed)
        .collect();
    if let [t] = candidates[..] {
        return t;
    }
    let group = group.expect("the types of a Curie eigensymmetry differ in their number of faces");
    let axis = mirror_axis(&group, faces[0]);
    let by_axis: Vec<K::FormType> = candidates
        .into_iter()
        .filter(|t| t.mirror_axis().is_none_or(|n| n == axis))
        .collect();
    if let [t] = by_axis[..] {
        return t;
    }
    let condition = K::condition_of(faces[0]);
    let by_condition: Vec<K::FormType> = by_axis
        .into_iter()
        .filter(|t| t.condition() == condition)
        .collect();
    match by_condition[..] {
        [t] => t,
        _ => panic!("faces, eigensymmetry and geometry decide the type of a form"),
    }
}

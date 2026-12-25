//! The components of a form in classes: those that are proportional in every allowed tensor, and
//! the sums that determine a class from others.

use super::form::Span;

/// The components of a tensor form that are the same up to a factor in every allowed tensor.
///
/// Under a setting the components of a class are equal, or equal and opposite, the factor being 1 or
/// −1; only a totally symmetric tensor of rank 4 has the factor 1/3 as well, xxyy = xxxx/3. A class
/// is independent, or a sum of independent classes determines it, as xyxy = (xxxx − xxyy)/2 of the
/// elastic constants of a hexagonal crystal. Given by
/// [`TensorForm::component_classes`](super::TensorForm::component_classes).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct ComponentClass {
    components: Box<[Box<[u8]>]>,
    factors: Box<[f64]>,
    terms: Box<[(usize, f64)]>,
}

impl ComponentClass {
    /// The components of the class, in their order, each by its indices, 0, 1, 2 for x, y, z:
    /// `[0, 1, 1]` is xyy.
    #[must_use]
    pub fn components(&self) -> &[Box<[u8]>] {
        &self.components
    }

    /// The factor of each component: its value over that of the first component, so that the first
    /// factor is 1.
    ///
    /// Under a setting a factor is 1 or −1, for a totally symmetric tensor of rank 4 also 1/3; under
    /// a caller's group it carries the rounding of the matrices.
    #[must_use]
    pub fn factors(&self) -> &[f64] {
        &self.factors
    }

    /// Whether the class is independent: its first component is one of the
    /// [`parameters`](super::TensorForm::parameters).
    #[must_use]
    pub fn is_independent(&self) -> bool {
        self.terms.is_empty()
    }

    /// The sum that determines the class: the independent classes in it, by their indices in the
    /// list, each with the coefficient of its first component. Empty for an independent class.
    ///
    /// The first component of the class is the sum of the first components of these classes, each
    /// times its coefficient. There are two of them or more, since a class with one would be a part
    /// of that one.
    #[must_use]
    pub fn terms(&self) -> &[(usize, f64)] {
        &self.terms
    }
}

/// The components of a form that do not vanish, in classes, in the order of their first
/// components: `basis` its rows, one per pivot, `pivots` their flat indices and `indices` the
/// indices of each flat index.
///
/// The value of a component c in the allowed tensors is the vector `u_c` = `Qᵀ·e_c`, Q an orthonormal
/// basis of the allowed tensors, with |`Qᵀ·x`| = |P·x| for the projection P onto them. A relation x
/// that every tensor allowed by an exact group keeps has P·x = 0 there, so that under a group whose
/// projection differs from it by an error E it has |`Qᵀ·x`| ≤ |E|·|x|. `threshold` bounds |E|
/// ([`form_pivot_threshold`](crate::tolerances::form_pivot_threshold)), as it does where the pivots
/// are chosen. By it
///
/// - a component vanishes where |`u_c`| ≤ θ, for the relation `e_c`;
/// - it is in the class of r where |`u_c` − f·`u_r`| ≤ θ·√(1 + f²), f fitted by least squares, for the
///   relation `e_c` − f·`e_r`, of several classes in that with the least remainder over the length of
///   the relation;
/// - a term of a sum is left out where it and those left out before it, smaller ones, add up to at
///   most θ.
///
/// A pivot begins a class of its own: it is independent of the pivots before it by more than θ.
/// A sum has two terms or more: with one term, or none, left the component would be in the class of
/// the term, or vanish.
pub(super) fn component_classes(
    basis: &[Vec<f64>],
    pivots: &[usize],
    indices: &[Box<[u8]>],
    threshold: f64,
) -> Box<[ComponentClass]> {
    let orthonormal = Span::of(basis);
    let value = |c: usize| -> Vec<f64> { orthonormal.rows().iter().map(|q| q[c]).collect() };
    let mut classes: Vec<Class> = Vec::new();
    for c in 0..indices.len() {
        let u = value(c);
        let pivot = pivots.iter().position(|&p| p == c);
        if pivot.is_none() {
            if length(&u) <= threshold {
                continue;
            }
            let nearest = classes
                .iter_mut()
                .map(|class| (remainder(&u, &class.value), class))
                .min_by(|(a, _), (b, _)| a.total_cmp(b));
            if let Some((_, class)) = nearest.filter(|(r, _)| *r <= threshold) {
                class.components.push((c, ratio(basis, c, class.first())));
                continue;
            }
        }
        classes.push(Class {
            components: vec![(c, 1.0)],
            value: u,
            pivot,
        });
    }
    // The class of each pivot, by its place in the list.
    let of_pivot: Vec<usize> = (0..pivots.len())
        .map(|k| {
            let is_its = |class: &Class| class.pivot == Some(k);
            classes
                .iter()
                .position(is_its)
                .expect("a pivot has a class")
        })
        .collect();
    let terms: Vec<Box<[(usize, f64)]>> = classes
        .iter()
        .map(|class| {
            if class.pivot.is_some() {
                return Box::default();
            }
            let mut terms: Vec<(usize, f64, f64)> = basis
                .iter()
                .zip(&of_pivot)
                .map(|(row, &of)| {
                    let coefficient = row[class.first()];
                    (
                        of,
                        coefficient,
                        coefficient.abs() * length(&classes[of].value),
                    )
                })
                .collect();
            terms.sort_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
            let mut left_out = 0.0;
            terms.retain(|&(_, _, size)| {
                left_out += size;
                left_out > threshold
            });
            terms.sort_by_key(|&(of, _, _)| of);
            terms.into_iter().map(|(of, x, _)| (of, x)).collect()
        })
        .collect();
    classes
        .into_iter()
        .zip(terms)
        .map(|(class, terms)| ComponentClass {
            components: class
                .components
                .iter()
                .map(|&(c, _)| indices[c].clone())
                .collect(),
            factors: class.components.iter().map(|&(_, f)| f).collect(),
            terms,
        })
        .collect()
}

/// A class as it is found: its components with their factors, the value of the first one in the
/// allowed tensors, and the pivot it begins with, by its place among the pivots.
struct Class {
    components: Vec<(usize, f64)>,
    value: Vec<f64>,
    pivot: Option<usize>,
}

impl Class {
    fn first(&self) -> usize {
        self.components[0].0
    }
}

fn length(u: &[f64]) -> f64 {
    u.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// |u − f·v|/√(1 + f²) with f = u·v/v·v, the factor of the least-squares fit; v is not zero.
fn remainder(u: &[f64], v: &[f64]) -> f64 {
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let f = dot(u, v) / dot(v, v);
    let outside: Vec<f64> = u.iter().zip(v).map(|(x, y)| x - f * y).collect();
    length(&outside) / (1.0 + f * f).sqrt()
}

/// The factor of component c against component r of its class: the quotient of their entries in the
/// row where that of r is largest, exact where the entries are.
fn ratio(basis: &[Vec<f64>], c: usize, r: usize) -> f64 {
    let row = basis
        .iter()
        .max_by(|a, b| a[r].abs().total_cmp(&b[r].abs()))
        .expect("a component that does not vanish has a row");
    row[c] / row[r]
}

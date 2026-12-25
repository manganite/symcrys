//! The components of a form in classes: those that are proportional in every allowed tensor, and
//! the sums that determine a class from others.

use super::orbits::PlaceOrbits;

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
    /// The components of the class, each by its indices, 0, 1, 2 for x, y, z: `[0, 1, 1]` is xyy.
    ///
    /// An independent class begins with its independent component, one of the
    /// [`parameters`](super::TensorForm::parameters); the others follow in their order. Under a
    /// setting all are in their order.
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
    /// times its coefficient. There are two of them or more: with one, the class would be a part of
    /// that one.
    #[must_use]
    pub fn terms(&self) -> &[(usize, f64)] {
        &self.terms
    }
}

/// What a form is computed from, as far as its classes need it: the rows of its basis, one per
/// pivot; the pivots, by their flat indices; the column `P·e_c` of the projection P onto the allowed
/// tensors for each seed c; the orbits of the components under the intrinsic symmetry; and the
/// threshold θ by which the pivots are chosen.
pub(super) struct Resolved<'a> {
    pub(super) basis: &'a [Vec<f64>],
    pub(super) pivots: &'a [usize],
    pub(super) columns: &'a [(usize, Vec<f64>)],
    pub(super) orbits: &'a PlaceOrbits,
    pub(super) threshold: f64,
}

/// The components of a form that do not vanish, in classes, in the order of their first
/// components: `indices` the indices of each flat index, `value` the number a fitted factor is set
/// to, as the entries of the basis are.
///
/// The components of one orbit under the intrinsic symmetry are equal or opposite exactly: the
/// lowest one, the seed, stands for them. Each pivot begins a class. Another seed c with |`P·e_c`|
/// ≤ θ vanishes, θ being the threshold. Every other seed is, by the basis, a sum of the pivots p,
/// `t_c` = Σ b·`t_p`, in which a term changes the component by at most |b|·|`P·e_p`| in a tensor of
/// length 1. The terms that add up to at most θ, the smallest first, are left out: θ bounds the
/// error of P ([`form_pivot_threshold`](crate::tolerances::form_pivot_threshold)), within which the
/// pivots are chosen too. What is left decides:
///
/// - no term: the component vanishes too;
/// - one term: it is in the class of that pivot, with the coefficient as its factor;
/// - more: it is in the class nearest to it where |`P·e_c` − f·`P·e_r`| ≤ θ for the first component r
///   of the class, f fitted by least squares, and else begins a class, which the terms determine.
///
/// So each relation that the classes state holds within about θ in a tensor of length 1, as the
/// basis gives it, and a sum has two terms or more.
pub(super) fn component_classes(
    form: &Resolved<'_>,
    indices: &[Box<[u8]>],
    value: impl Fn(f64) -> f64,
) -> Box<[ComponentClass]> {
    let is_pivot = |seed: usize| form.pivots.contains(&seed);
    // The class of the k-th pivot is the k-th of these: the seeds and the pivots are ascending.
    let mut classes: Vec<Class> = form
        .columns
        .iter()
        .filter(|&&(seed, _)| is_pivot(seed))
        .map(|(seed, column)| Class::of(*seed, column, Vec::new()))
        .collect();
    let lengths: Vec<f64> = classes.iter().map(|class| length(class.column)).collect();
    let others = form.columns.iter().filter(|&&(seed, _)| !is_pivot(seed));
    for (c, column) in others.filter(|(_, column)| length(column) > form.threshold) {
        let terms = terms_of(*c, form, &lengths);
        match terms[..] {
            [] => {}
            [(k, factor)] => classes[k].seeds.push((*c, factor)),
            _ => {
                let nearest = classes
                    .iter_mut()
                    .map(|class| (fitted(column, class.column), class))
                    .min_by(|((a, _), _), ((b, _), _)| a.total_cmp(b));
                match nearest {
                    Some(((distance, factor), class)) if distance <= form.threshold => {
                        class.seeds.push((*c, value(factor)));
                    }
                    _ => classes.push(Class::of(*c, column, terms)),
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..classes.len()).collect();
    order.sort_by_key(|&k| classes[k].seeds[0].0);
    let place = |k: usize| {
        order
            .iter()
            .position(|&of| of == k)
            .expect("a class is listed")
    };
    order
        .iter()
        .map(|&k| {
            let components = classes[k].components(form.orbits);
            // The classes of the pivots are in the order of the pivots, and so are the terms.
            let terms = classes[k].terms.iter().map(|&(of, x)| (place(of), x));
            ComponentClass {
                components: components
                    .iter()
                    .map(|&(c, _)| indices[c].clone())
                    .collect(),
                factors: components.iter().map(|&(_, factor)| factor).collect(),
                terms: terms.collect(),
            }
        })
        .collect()
}

/// The pivots, by their places, whose sum gives a seed, each with its coefficient, ascending,
/// without the smallest terms that add up to at most the threshold; `lengths` those of the columns
/// of the pivots.
fn terms_of(seed: usize, form: &Resolved<'_>, lengths: &[f64]) -> Vec<(usize, f64)> {
    let mut terms: Vec<(usize, f64, f64)> = form
        .basis
        .iter()
        .zip(lengths)
        .enumerate()
        .filter(|(_, (row, _))| row[seed] != 0.0)
        .map(|(k, (row, length))| (k, row[seed], row[seed].abs() * length))
        .collect();
    terms.sort_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
    let mut left_out = 0.0;
    terms.retain(|&(_, _, size)| {
        left_out += size;
        left_out > form.threshold
    });
    terms.sort_by_key(|&(k, _, _)| k);
    terms.into_iter().map(|(k, x, _)| (k, x)).collect()
}

/// A class as it is found: its seeds with their factors against the first one, the column of the
/// first one, and the terms of the sum that determines it.
struct Class<'a> {
    seeds: Vec<(usize, f64)>,
    column: &'a [f64],
    terms: Vec<(usize, f64)>,
}

impl<'a> Class<'a> {
    /// The class that begins with a seed.
    fn of(seed: usize, column: &'a [f64], terms: Vec<(usize, f64)>) -> Self {
        Self {
            seeds: vec![(seed, 1.0)],
            column,
            terms,
        }
    }

    /// Every component of the class with its factor: the first seed, then the others ascending.
    fn components(&self, orbits: &PlaceOrbits) -> Vec<(usize, f64)> {
        let mut components: Vec<(usize, f64)> = self
            .seeds
            .iter()
            .flat_map(|&(seed, factor)| {
                let members = orbits.orbit(seed).members().iter();
                members.map(move |&(c, sign)| (c, factor * sign))
            })
            .collect();
        let first = self.seeds[0].0;
        components.sort_unstable_by_key(|&(c, _)| (c != first, c));
        components
    }
}

fn length(u: &[f64]) -> f64 {
    u.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// |u − f·v| with the factor f = u·v/v·v of the least-squares fit, and f; v is not zero.
fn fitted(u: &[f64], v: &[f64]) -> (f64, f64) {
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let f = dot(u, v) / dot(v, v);
    let outside: Vec<f64> = u.iter().zip(v).map(|(x, y)| x - f * y).collect();
    (length(&outside), f)
}

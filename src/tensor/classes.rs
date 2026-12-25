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

    /// Whether the class is independent: it holds one of the
    /// [`parameters`](super::TensorForm::parameters), under a setting as its first component.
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
/// components: `indices` the indices of each flat index, `value` the number a factor is set to, as
/// the entries of the basis are.
///
/// A relation x that every tensor allowed by an exact group keeps has P·x = 0, so that under a group
/// whose projection differs from it by an error E it has |P·x| ≤ |E|·|x|. The threshold θ bounds |E|
/// ([`form_pivot_threshold`](crate::tolerances::form_pivot_threshold)), as it does where the pivots
/// are chosen. By it
///
/// - a component c vanishes where |`P·e_c`| ≤ θ, for the relation `e_c`;
/// - it is in the class of r where |`P·e_c` − f·`P·e_r`| ≤ θ·√(1 + f²), f fitted by least squares, for the
///   relation `e_c` − f·`e_r`, of several classes in that with the least remainder over the length of
///   the relation;
/// - a term of a sum is left out where it and those left out before it, smaller ones, add up to at
///   most θ.
///
/// Each pivot has a class of its own, since it is independent of the pivots before it by more than
/// θ; the other components are held against all of these, then against the classes found besides. So
/// a sum has two terms or more: with one term, or none, left the component would be in the class of
/// the term, or vanish. A component that depends on the pivots before it can be proportional to a
/// later one within θ, near a frame in which they are independent by about θ; then the pivot is not
/// the first component of its class.
///
/// The components of one orbit under the intrinsic symmetry are equal or opposite exactly: the
/// lowest one, the seed, stands for them.
pub(super) fn component_classes(
    form: &Resolved<'_>,
    indices: &[Box<[u8]>],
    value: impl Fn(f64) -> f64,
) -> Box<[ComponentClass]> {
    let is_dependent = |seed: usize| !form.pivots.contains(&seed);
    // The class of the k-th pivot is the k-th of these: the seeds and the pivots are ascending.
    let mut classes: Vec<Class> = form
        .columns
        .iter()
        .filter(|&&(seed, _)| !is_dependent(seed))
        .map(|(seed, column)| Class::of(*seed, column))
        .collect();
    for (c, column) in form.columns.iter().filter(|&&(seed, _)| is_dependent(seed)) {
        if length(column) <= form.threshold {
            continue;
        }
        let nearest = classes
            .iter_mut()
            .map(|class| (fitted(column, class.column), class))
            .min_by(|((a, _), _), ((b, _), _)| a.total_cmp(b));
        match nearest {
            Some(((remainder, factor), class)) if remainder <= form.threshold => {
                class.seeds.push((*c, factor));
            }
            _ => classes.push(Class::of(*c, column)),
        }
    }
    // The components of each class with their factors against the seed it was found by, its own
    // factor against the first component, and the place of the class in the list.
    let components: Vec<Vec<(usize, f64)>> = classes
        .iter()
        .map(|class| class.components(form.orbits))
        .collect();
    let mut order: Vec<usize> = (0..classes.len()).collect();
    order.sort_by_key(|&k| components[k][0].0);
    let place = |k: usize| {
        order
            .iter()
            .position(|&of| of == k)
            .expect("a class is listed")
    };
    order
        .iter()
        .map(|&k| {
            let (class, components) = (&classes[k], &components[k]);
            let first = components[0].1;
            // t_first = first·t_seed, and t_pivot is its class's first component over its factor.
            let terms = if k < form.pivots.len() {
                Vec::new()
            } else {
                let mut terms = class.terms(form, &classes);
                for (of, coefficient) in &mut terms {
                    *coefficient *= first / components_first(&classes[*of], form.orbits);
                    *of = place(*of);
                }
                terms.sort_by_key(|&(of, _)| of);
                terms
            };
            ComponentClass {
                components: components
                    .iter()
                    .map(|&(c, _)| indices[c].clone())
                    .collect(),
                factors: components.iter().map(|&(_, f)| value(f / first)).collect(),
                terms: terms.into(),
            }
        })
        .collect()
}

/// The factor of the first component of a class against the seed it was found by.
fn components_first(class: &Class<'_>, orbits: &PlaceOrbits) -> f64 {
    class.components(orbits)[0].1
}

/// A class as it is found: its seeds with their factors against the first one found, a pivot where
/// the class has one, and the column of that one.
struct Class<'a> {
    seeds: Vec<(usize, f64)>,
    column: &'a [f64],
}

impl<'a> Class<'a> {
    /// The class that begins with a seed.
    fn of(seed: usize, column: &'a [f64]) -> Self {
        Self {
            seeds: vec![(seed, 1.0)],
            column,
        }
    }

    /// Every component of the class, ascending, with its factor against the seed it was found by.
    fn components(&self, orbits: &PlaceOrbits) -> Vec<(usize, f64)> {
        let mut components: Vec<(usize, f64)> = self
            .seeds
            .iter()
            .flat_map(|&(seed, factor)| {
                let members = orbits.orbit(seed).members().iter();
                members.map(move |&(c, sign)| (c, factor * sign))
            })
            .collect();
        components.sort_unstable_by_key(|&(c, _)| c);
        components
    }

    /// The sum of the pivots that gives the seed the class was found by, each by its place among
    /// the pivots with its coefficient, without the terms that add up to at most the threshold.
    fn terms(&self, form: &Resolved<'_>, classes: &[Self]) -> Vec<(usize, f64)> {
        let seed = self.seeds[0].0;
        let mut terms: Vec<(usize, f64, f64)> = form
            .basis
            .iter()
            .enumerate()
            .map(|(k, row)| (k, row[seed], row[seed].abs() * length(classes[k].column)))
            .collect();
        terms.sort_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
        let mut left_out = 0.0;
        terms.retain(|&(_, _, size)| {
            left_out += size;
            left_out > form.threshold
        });
        terms.into_iter().map(|(k, x, _)| (k, x)).collect()
    }
}

fn length(u: &[f64]) -> f64 {
    u.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// |u − f·v|/√(1 + f²) with the factor f = u·v/v·v of the least-squares fit, and f; v is not zero.
fn fitted(u: &[f64], v: &[f64]) -> (f64, f64) {
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let f = dot(u, v) / dot(v, v);
    let outside: Vec<f64> = u.iter().zip(v).map(|(x, y)| x - f * y).collect();
    (length(&outside) / (1.0 + f * f).sqrt(), f)
}

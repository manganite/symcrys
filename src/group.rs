//! Finite groups and groups modulo a lattice of translations: closure from generators, validation
//! of complete lists, product tables, inverses, cosets and subgroups.
//!
//! A group is a list of elements with the law that multiplies them (`Law`): point operations as
//! they are, affine operations with the translation reduced modulo a lattice of translations, so
//! that a plane group is a finite group modulo ℤ² and a frieze group modulo ℤ×{0}. Elements are
//! referred to by their index in the list, a `u16`.
//!
//! The group type itself is internal; a caller's exact operations of a group with a lattice of
//! translations are an [`AffineGroup`], and the point group of a group with translations, with the
//! map of its operations onto it, a [`PointGroupMap`].

pub(crate) mod action;
mod caller;
pub(crate) mod magnetic;
mod point_group_map;
pub(crate) mod translations;

pub use caller::AffineGroup;
pub use point_group_map::PointGroupMap;

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::OnceLock;

use crate::error::{Error, GroupDefect, Result};
use crate::math::exact::{self, BigFraction, exactly};
use crate::op::{AffineOp, PointOp, SymOp, TimeReversal, time_reversal_product};
use translations::TranslationLattice;

/// The operation of an error of a group, which the public method that builds it names after
/// itself.
const OPERATION: &str = "group of operations";

/// The law of a group: its identity, the canonical form of an element (the representative that
/// stands for it in the group) and the product of two canonical elements.
pub(crate) trait Law {
    /// The elements, compared exactly.
    type Element: Clone + Eq + Hash + Debug;

    /// The identity, canonical.
    fn identity(&self) -> Self::Element;

    /// Whether the law multiplies `e` as a group element: for affine operations modulo a
    /// lattice, whether its linear part maps the lattice onto itself, without which the product of
    /// canonical forms depends on the representatives.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where it does not; [`Error::Overflow`] where the inverse of the
    /// element or the image of a basis vector does not fit.
    fn admit(&self, e: &Self::Element) -> Result<()>;

    /// The canonical form of an element.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    fn canonical(&self, e: &Self::Element) -> Result<Self::Element>;

    /// The canonical product `a · b`, b applied first.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry does not fit; every value on the way is exact.
    fn product(&self, a: &Self::Element, b: &Self::Element) -> Result<Self::Element>;

    /// The canonical inverse.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry does not fit; every value on the way is exact.
    fn inverse(&self, e: &Self::Element) -> Result<Self::Element>;
}

/// Point operations, multiplied as they are.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PointLaw<const N: usize, T>(PhantomData<T>);

impl<const N: usize, T> Default for PointLaw<N, T> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<const N: usize, T: TimeReversal> Law for PointLaw<N, T> {
    type Element = PointOp<N, T>;

    fn identity(&self) -> Self::Element {
        SymOp::identity()
    }

    fn admit(&self, _: &Self::Element) -> Result<()> {
        Ok(())
    }

    fn canonical(&self, e: &Self::Element) -> Result<Self::Element> {
        Ok(*e)
    }

    fn product(&self, a: &Self::Element, b: &Self::Element) -> Result<Self::Element> {
        a.compose(b)
    }

    fn inverse(&self, e: &Self::Element) -> Result<Self::Element> {
        e.inverse()
    }
}

/// Affine operations modulo a lattice of translations: the canonical form has the translation
/// reduced modulo the lattice.
#[derive(Debug, Clone)]
pub(crate) struct AffineLaw<const N: usize, T> {
    lattice: TranslationLattice<N>,
    reversal: PhantomData<T>,
}

impl<const N: usize, T> AffineLaw<N, T> {
    /// The law of affine operations modulo `lattice`.
    pub(crate) fn new(lattice: TranslationLattice<N>) -> Self {
        Self {
            lattice,
            reversal: PhantomData,
        }
    }

    /// The lattice modulo which the operations are taken.
    pub(crate) fn lattice(&self) -> &TranslationLattice<N> {
        &self.lattice
    }
}

impl<const N: usize, T: TimeReversal> Law for AffineLaw<N, T> {
    type Element = AffineOp<N, T>;

    fn identity(&self) -> Self::Element {
        SymOp::identity()
    }

    fn admit(&self, e: &Self::Element) -> Result<()> {
        // W maps L onto itself where W and W⁻¹ map each basis vector into L.
        let inverse = e.linear_part().unimodular_inverse()?;
        for w in [e.linear_part(), &inverse] {
            for b in self.lattice.basis() {
                if !self.lattice.contains(&w.checked_apply(b)?.to_rational()?)? {
                    return Err(Error::InvalidInput {
                        operation: OPERATION,
                        reason: "the linear part of an operation does not map the lattice of \
                                 translations onto itself: pass operations whose linear parts \
                                 keep that lattice",
                    });
                }
            }
        }
        Ok(())
    }

    fn canonical(&self, e: &Self::Element) -> Result<Self::Element> {
        SymOp::new(
            *e.linear_part(),
            self.lattice.reduce(e.translation_part())?,
            e.time_reversal(),
        )
    }

    /// The translation W₁w₂ + w₁ is reduced modulo the lattice in exact fractions where it does
    /// not fit before the reduction, so that an overflow means only that the reduced one does not.
    fn product(&self, a: &Self::Element, b: &Self::Element) -> Result<Self::Element> {
        exactly(
            || self.canonical(&a.compose(b)?),
            || {
                let linear = a.linear_part().checked_mul(b.linear_part())?;
                let w = exact::rows(&a.linear_part().to_rational()?.rows().clone());
                let image = exact::image(&w, &exact::components(b.translation_part().components()));
                let t: [BigFraction; N] = std::array::from_fn(|i| {
                    image[i].add(&BigFraction::of(a.translation_part()[i]))
                });
                SymOp::new(
                    linear,
                    self.lattice.reduce_fractions(t)?,
                    time_reversal_product(a.time_reversal(), b.time_reversal()),
                )
            },
        )
    }

    /// The translation −W⁻¹w is reduced as in [`product`](Self::product).
    fn inverse(&self, e: &Self::Element) -> Result<Self::Element> {
        exactly(
            || self.canonical(&e.inverse()?),
            || {
                let linear = e.linear_part().unimodular_inverse()?;
                let w = exact::rows(&linear.to_rational()?.rows().clone());
                let image = exact::image(&w, &exact::components(e.translation_part().components()));
                let zero = BigFraction::of(crate::math::Rational::ZERO);
                let t: [BigFraction; N] = std::array::from_fn(|i| zero.sub(&image[i]));
                SymOp::new(linear, self.lattice.reduce_fractions(t)?, e.time_reversal())
            },
        )
    }
}

/// A finite group: its elements under a [`Law`], canonical and distinct, with their inverses and,
/// computed on first use, the product table.
#[derive(Debug, Clone)]
pub(crate) struct Group<L: Law> {
    law: L,
    elements: Vec<L::Element>,
    index: HashMap<L::Element, u16>,
    identity: u16,
    inverses: Vec<u16>,
    // Not used outside the tests yet: read by `Group::generators` alone.
    #[cfg_attr(not(test), allow(dead_code))]
    generators: Vec<u16>,
    products: OnceLock<std::result::Result<Box<[u16]>, Error>>,
}

/// Indices are `u16`: a bound of order of this or more is a fault of the crate.
pub(crate) const INDEX_LIMIT: usize = u16::MAX as usize + 1;

impl<L: Law> Group<L> {
    /// The group the `generators` generate, its elements listed coset by coset: the identity,
    /// then for each generator g not yet in the list, with H the group of the generators before
    /// it, the cosets gH, g²H, … and further cosets rH for products r of the generators until the
    /// list is closed. Where each generator normalises the group of those before it, the list is
    /// H, gH, g²H, …: ITA's order of the general position for the point groups and the primitive
    /// plane groups from their selected generators. For a centred group the centring translation,
    /// a selected generator, interleaves its coset with those of the generators after it, where
    /// ITA prints the set (0,0)+ before the centred one.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where the law does not admit a generator ([`Law::admit`]);
    /// [`Error::OrderExceeded`] where the group has more than `bound` elements;
    /// [`Error::Overflow`] where an entry of a product does not fit; every value on the way is exact.
    ///
    /// # Panics
    ///
    /// Where `bound` is 2¹⁶ or more, a fault of the caller in the crate.
    pub(crate) fn from_generators(law: L, generators: &[L::Element], bound: usize) -> Result<Self> {
        assert!(bound < INDEX_LIMIT, "group indices are u16");
        if bound == 0 {
            return Err(Error::OrderExceeded {
                operation: OPERATION,
                bound,
            });
        }
        let generators = generators
            .iter()
            .map(|g| {
                law.admit(g)?;
                law.canonical(g)
            })
            .collect::<Result<Vec<_>>>()?;
        let mut elements = vec![law.identity()];
        let mut index = HashMap::from([(law.identity(), 0_u16)]);
        let mut used: Vec<&L::Element> = Vec::new();
        for g in &generators {
            if index.contains_key(g) {
                continue;
            }
            used.push(g);
            let subgroup = elements.clone();
            // Representatives to try, g·r first so that the powers of g come first.
            let mut queue = std::collections::VecDeque::from([g.clone()]);
            while let Some(r) = queue.pop_front() {
                if index.contains_key(&r) {
                    continue;
                }
                if elements.len() + subgroup.len() > bound {
                    return Err(Error::OrderExceeded {
                        operation: OPERATION,
                        bound,
                    });
                }
                // r·H is disjoint from the list, which is a union of left cosets of H.
                for h in &subgroup {
                    let e = law.product(&r, h)?;
                    let i = u16::try_from(elements.len()).expect("the bound is below 2¹⁶");
                    index.insert(e.clone(), i);
                    elements.push(e);
                }
                queue.push_back(law.product(g, &r)?);
                for s in used.iter().filter(|&&s| s != g) {
                    queue.push_back(law.product(s, &r)?);
                }
            }
        }
        let generators = generators.iter().map(|g| index[g]).collect();
        Self::with_elements(law, elements, index, 0, generators)
    }

    /// The group whose elements are `elements`, in that order, checked to be one: the identity
    /// is among them, no two are the same in canonical form, and every product of two is among
    /// them (which, for a finite list, makes it a group).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where the law does not admit an element ([`Law::admit`]);
    /// [`Error::NotGroup`] with the first defect found, in this order: the missing identity, the
    /// first duplicate, the first missing product (by left, then right index);
    /// [`Error::OrderExceeded`] where there are more than `bound` elements; [`Error::Overflow`]
    /// where an entry of a product does not fit; every value on the way is exact.
    ///
    /// # Panics
    ///
    /// Where `bound` is 2¹⁶ or more, a fault of the caller in the crate.
    pub(crate) fn from_elements(law: L, elements: &[L::Element], bound: usize) -> Result<Self> {
        assert!(bound < INDEX_LIMIT, "group indices are u16");
        if elements.len() > bound {
            return Err(Error::OrderExceeded {
                operation: OPERATION,
                bound,
            });
        }
        let elements = elements
            .iter()
            .map(|e| {
                law.admit(e)?;
                law.canonical(e)
            })
            .collect::<Result<Vec<_>>>()?;
        let identity = law.identity();
        let Some(identity) = elements.iter().position(|e| *e == identity) else {
            return Err(Error::NotGroup {
                operation: OPERATION,
                group_defect: GroupDefect::IdentityMissing,
            });
        };
        let mut index = HashMap::with_capacity(elements.len());
        for (i, e) in elements.iter().enumerate() {
            let i = u16::try_from(i).expect("the bound is below 2¹⁶");
            if let Some(&first) = index.get(e) {
                return Err(Error::NotGroup {
                    operation: OPERATION,
                    group_defect: GroupDefect::Duplicate {
                        first: usize::from(first),
                        second: usize::from(i),
                    },
                });
            }
            index.insert(e.clone(), i);
        }
        let mut table = Vec::with_capacity(elements.len() * elements.len());
        for (left, a) in elements.iter().enumerate() {
            for (right, b) in elements.iter().enumerate() {
                let Some(&p) = index.get(&law.product(a, b)?) else {
                    return Err(Error::NotGroup {
                        operation: OPERATION,
                        group_defect: GroupDefect::ProductMissing { left, right },
                    });
                };
                table.push(p);
            }
        }
        let identity = u16::try_from(identity).expect("the bound is below 2¹⁶");
        let group = Self::with_elements(law, elements, index, identity, Vec::new())?;
        group
            .products
            .set(Ok(table.into_boxed_slice()))
            .expect("the table is set once");
        Ok(group)
    }

    fn with_elements(
        law: L,
        elements: Vec<L::Element>,
        index: HashMap<L::Element, u16>,
        identity: u16,
        generators: Vec<u16>,
    ) -> Result<Self> {
        let inverses = elements
            .iter()
            .map(|e| {
                let inverse = law.inverse(e)?;
                Ok(*index
                    .get(&inverse)
                    .expect("a finite list closed under products holds the inverses"))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            law,
            elements,
            index,
            identity,
            inverses,
            generators,
            products: OnceLock::new(),
        })
    }

    /// The elements, canonical, in order.
    pub(crate) fn law(&self) -> &L {
        &self.law
    }

    /// The elements, in order.
    pub(crate) fn elements(&self) -> &[L::Element] {
        &self.elements
    }

    /// The number of elements.
    pub(crate) fn order(&self) -> usize {
        self.elements.len()
    }

    /// The index of the identity.
    pub(crate) fn identity(&self) -> u16 {
        self.identity
    }

    /// The indices of the generators the group was built from, in order; empty for a group given
    /// by its elements.
    // Not used outside the tests yet: for the space groups to come.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn generators(&self) -> &[u16] {
        &self.generators
    }

    /// The index of an element, `None` where it is not in the group.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where its canonical form does not fit.
    pub(crate) fn find(&self, e: &L::Element) -> Result<Option<u16>> {
        Ok(self.index.get(&self.law.canonical(e)?).copied())
    }

    /// The index of the inverse of element `i`.
    ///
    /// # Panics
    ///
    /// Where `i` is no index of the group, a fault of the caller in the crate.
    pub(crate) fn inverse(&self, i: u16) -> u16 {
        self.inverses[usize::from(i)]
    }

    /// The product table, row `a` and column `b` the index of `a · b`, computed on first use.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of a product does not fit; every value on the way is exact.
    pub(crate) fn table(&self) -> Result<&[u16]> {
        self.products
            .get_or_init(|| {
                let mut table = Vec::with_capacity(self.order() * self.order());
                for a in &self.elements {
                    for b in &self.elements {
                        let p = self.law.product(a, b)?;
                        table.push(
                            *self
                                .index
                                .get(&p)
                                .expect("the product of two elements of a group is in it"),
                        );
                    }
                }
                Ok(table.into_boxed_slice())
            })
            .as_deref()
            .map_err(Clone::clone)
    }

    /// The index of `a · b`.
    ///
    /// # Errors
    ///
    /// As [`table`](Self::table).
    ///
    /// # Panics
    ///
    /// Where an index is no index of the group, a fault of the caller in the crate.
    pub(crate) fn product(&self, a: u16, b: u16) -> Result<u16> {
        Ok(self.table()?[usize::from(a) * self.order() + usize::from(b)])
    }

    /// The subgroup the elements `generators` generate, its indices coset by coset as
    /// [`from_generators`](Self::from_generators) lists them.
    ///
    /// # Errors
    ///
    /// As [`table`](Self::table).
    ///
    /// # Panics
    ///
    /// Where an index is no index of the group, a fault of the caller in the crate.
    // Not used outside the tests yet: for the space groups to come.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn generated(&self, generators: &[u16]) -> Result<Vec<u16>> {
        let mut members = vec![self.identity];
        let mut seen = vec![false; self.order()];
        seen[usize::from(self.identity)] = true;
        let mut used = Vec::new();
        for &g in generators {
            if seen[usize::from(g)] {
                continue;
            }
            used.push(g);
            let subgroup = members.clone();
            let mut queue = std::collections::VecDeque::from([g]);
            while let Some(r) = queue.pop_front() {
                if seen[usize::from(r)] {
                    continue;
                }
                for &h in &subgroup {
                    let e = self.product(r, h)?;
                    seen[usize::from(e)] = true;
                    members.push(e);
                }
                queue.push_back(self.product(g, r)?);
                for &s in used.iter().filter(|&&s| s != g) {
                    queue.push_back(self.product(s, r)?);
                }
            }
        }
        Ok(members)
    }

    /// Whether the indices `set` are a subgroup: the identity among them, and every product of two
    /// among them.
    ///
    /// # Errors
    ///
    /// As [`table`](Self::table).
    ///
    /// # Panics
    ///
    /// Where an index is no index of the group, a fault of the caller in the crate.
    // Not used outside the tests yet: for the space groups to come.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn is_subgroup(&self, set: &[u16]) -> Result<bool> {
        let mut member = vec![false; self.order()];
        for &i in set {
            member[usize::from(i)] = true;
        }
        if !member[usize::from(self.identity)] {
            return Ok(false);
        }
        for &a in set {
            for &b in set {
                if !member[usize::from(self.product(a, b)?)] {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// The representatives of the left cosets gH of the subgroup H with indices `subgroup`: for
    /// each element in order, the first one of its coset.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where `subgroup` is no subgroup; otherwise as
    /// [`table`](Self::table).
    ///
    /// # Panics
    ///
    /// Where an index is no index of the group, a fault of the caller in the crate.
    // Not used outside the tests yet: for the space groups to come.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn left_coset_representatives(&self, subgroup: &[u16]) -> Result<Vec<u16>> {
        if !self.is_subgroup(subgroup)? {
            return Err(Error::InvalidInput {
                operation: OPERATION,
                reason: "the elements given form no subgroup",
            });
        }
        let index = |i: usize| u16::try_from(i).expect("indices are u16");
        let subgroup: Vec<usize> = subgroup.iter().map(|&h| usize::from(h)).collect();
        let cosets = action::cosets(self.order(), &subgroup, |a, b| {
            self.product(index(a), index(b)).map(usize::from)
        })?;
        Ok(cosets.into_iter().map(|(g, _)| index(g)).collect())
    }

    /// The indices of the elements that map `x` onto itself under `act`, in order: the stabiliser
    /// of x ([`action::stabiliser`]).
    ///
    /// # Errors
    ///
    /// The first error of `act`.
    // Not used outside the tests yet: the analyses call `action::stabiliser` on a list.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn stabiliser<X: PartialEq>(
        &self,
        x: &X,
        act: impl Fn(&L::Element, &X) -> Result<X>,
    ) -> Result<Vec<u16>> {
        Ok(
            action::stabiliser(&self.elements, |e| Ok(act(e, x)? == *x))?
                .into_iter()
                .map(|i| u16::try_from(i).expect("indices are u16"))
                .collect(),
        )
    }
}

/// The products of a group by the indices of its elements, whatever its law: what the orbits of
/// points ask of a point group and of a group with translations alike.
pub(crate) trait Products: Sync {
    /// The number of elements.
    fn order(&self) -> usize;

    /// The index of `a · b`.
    ///
    /// # Errors
    ///
    /// As [`Group::table`].
    fn product(&self, a: u16, b: u16) -> Result<u16>;
}

impl<L: Law + Sync> Products for Group<L>
where
    L::Element: Sync + Send,
{
    fn order(&self) -> usize {
        Group::order(self)
    }

    fn product(&self, a: u16, b: u16) -> Result<u16> {
        Group::product(self, a, b)
    }
}

#[cfg(test)]
mod tests;

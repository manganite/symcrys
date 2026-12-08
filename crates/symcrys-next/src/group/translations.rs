//! Lattices of translations of rank 0 to N in the conventional cell: an integer basis in Hermite
//! normal form, and translations reduced modulo it.
//!
//! A group of operations with translations is taken modulo such a lattice: the point groups modulo
//! {0}, the line groups modulo ℤ, the frieze groups modulo ℤ×{0}, the plane groups modulo ℤ²,
//! later layer and rod groups modulo lattices of rank 2 and 1 in three dimensions and space groups
//! modulo ℤ³. A centring translation such as (1/2, 1/2) is no vector of the lattice but an element
//! of the group modulo it.

use crate::error::{Error, Result};
use crate::math::exact::{self, BigFraction, exactly};
use crate::math::integer::gcd_u128;
use crate::math::matrix::assert_small;
use crate::math::normal_form::hermite;
use crate::math::{Rational, Vector};

const OPERATION: &str = "lattice of translations";

/// A lattice of translations: the integer combinations of its basis vectors, which are the rows of
/// a Hermite normal form (each with a positive pivot right of the pivot of the vector before, the
/// entries above a pivot in [0, pivot)), so that equal lattices have equal bases.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TranslationLattice<const N: usize> {
    basis: Vec<Vector<i64, N>>,
    pivots: Vec<usize>,
}

// Partly used by the catalogues; the rest is not used outside the tests yet.
#[cfg_attr(not(test), allow(dead_code))]
impl<const N: usize> TranslationLattice<N> {
    /// The lattice the integer vectors `generators` span.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of the Hermite normal form does not fit in an `i64`.
    pub(crate) fn new(generators: &[Vector<i64, N>]) -> Result<Self> {
        assert_small::<N>();
        let rows: Vec<Vec<i64>> = generators.iter().map(|g| g.components().to_vec()).collect();
        let h = hermite(&rows, N)?;
        let basis = h
            .basis
            .iter()
            .map(|row| Vector::new(std::array::from_fn(|j| row[j])))
            .collect();
        Ok(Self {
            basis,
            pivots: h.pivots,
        })
    }

    /// The lattice {0} of rank 0, of the point groups.
    pub(crate) fn zero() -> Self {
        assert_small::<N>();
        Self {
            basis: Vec::new(),
            pivots: Vec::new(),
        }
    }

    /// The lattice ℤᴺ of the unit cell.
    pub(crate) fn full() -> Self {
        assert_small::<N>();
        Self {
            basis: (0..N)
                .map(|i| Vector::new(std::array::from_fn(|j| i64::from(i == j))))
                .collect(),
            pivots: (0..N).collect(),
        }
    }

    /// The rank, the number of basis vectors.
    pub(crate) fn rank(&self) -> usize {
        self.basis.len()
    }

    /// The basis in Hermite normal form.
    pub(crate) fn basis(&self) -> &[Vector<i64, N>] {
        &self.basis
    }

    /// The representative of t modulo the lattice: t minus the lattice vector that brings its
    /// component at the pivot of each basis vector, in order, into [0, pivot). Two translations
    /// differ by a lattice vector exactly when their representatives are equal.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit; every value on the way is exact.
    pub(crate) fn reduce(&self, t: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        exactly(
            || self.reduce_rational(t),
            || {
                let r = self.reduce_exact(exact::components(t.components()));
                exact::to_rationals(&r, OPERATION).map(Vector::new)
            },
        )
    }

    /// The representative of a translation given in exact fractions, as
    /// [`reduce`](Self::reduce) gives it.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component of the representative does not fit.
    pub(crate) fn reduce_fractions(&self, t: [BigFraction; N]) -> Result<Vector<Rational, N>> {
        exact::to_rationals(&self.reduce_exact(t), OPERATION).map(Vector::new)
    }

    /// [`reduce`](Self::reduce) in exact fractions.
    pub(crate) fn reduce_exact(&self, mut t: [BigFraction; N]) -> [BigFraction; N] {
        for (b, &p) in self.basis.iter().zip(&self.pivots) {
            let q = t[p].floor_quotient(b[p]);
            if q.is_zero() {
                continue;
            }
            for (x, &bj) in t.iter_mut().zip(b.components()) {
                *x = x.minus_multiple(&q, bj);
            }
        }
        t
    }

    /// [`reduce`](Self::reduce) in rationals, checked on the way.
    fn reduce_rational(&self, t: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        let mut t = *t;
        for (b, &p) in self.basis.iter().zip(&self.pivots) {
            // ⌊n / (m·d)⌋ for t_p = n/m and the pivot d, exact in i128.
            let (n, m) = (i128::from(t[p].numer()), i128::from(t[p].denom()));
            let q = n.div_euclid(m * i128::from(b[p]));
            if q == 0 {
                continue;
            }
            let q = i64::try_from(q)
                .ok()
                .map(Rational::integer)
                .ok_or(Error::Overflow {
                    operation: OPERATION,
                })??;
            for (j, &bj) in b.components().iter().enumerate() {
                t[j] = t[j].checked_sub(q.checked_mul(Rational::integer(bj)?)?)?;
            }
        }
        Ok(t)
    }

    /// Whether t is a vector of the lattice, decided exactly, also where its representative does
    /// not fit (−1/2 modulo (2⁶³ − 1)ℤ).
    ///
    /// # Errors
    ///
    /// None in fact; the `Result` is that of the checked arithmetic of its fast path.
    pub(crate) fn contains(&self, t: &Vector<Rational, N>) -> Result<bool> {
        exactly(
            || Ok(self.reduce_rational(t)? == Vector::zero()),
            || {
                let r = self.reduce_exact(exact::components(t.components()));
                Ok(r.iter().all(BigFraction::is_zero))
            },
        )
    }

    /// Whether s and t differ by a vector of the lattice, decided exactly as
    /// [`contains`](Self::contains) for s − t.
    ///
    /// # Errors
    ///
    /// As [`contains`](Self::contains).
    pub(crate) fn equivalent(
        &self,
        s: &Vector<Rational, N>,
        t: &Vector<Rational, N>,
    ) -> Result<bool> {
        exactly(
            || Ok(self.reduce_rational(s)? == self.reduce_rational(t)?),
            || {
                let d = exact::difference(
                    &exact::components(s.components()),
                    &exact::components(t.components()),
                );
                Ok(self.reduce_exact(d).iter().all(BigFraction::is_zero))
            },
        )
    }

    /// Whether the basis vector eᵢ of the coordinate system is a vector of the lattice: whether
    /// the coordinate i is taken modulo 1 (in ℤᴺ every one, in ℤa the first). Per coordinate this
    /// describes the lattice only where it is spanned by basis vectors eᵢ, as the lattices of the
    /// catalogue are ([`is_spanned_by_unit_vectors`](Self::is_spanned_by_unit_vectors)); the
    /// analyses of the plane that compute per coordinate rely on that.
    pub(crate) fn periodic(&self, i: usize) -> bool {
        let unit = Vector::new(std::array::from_fn(|j| {
            if i == j {
                Rational::ONE
            } else {
                Rational::ZERO
            }
        }));
        self.contains(&unit)
            .expect("a unit vector is decided in the narrow path")
    }

    /// The step of the values n·s over the lattice vectors s for a row of integers n: their
    /// greatest common divisor, of which every n·s is a multiple and which some n·s is; 0 where n
    /// is normal to the lattice. In ℤᴺ it is the greatest common divisor of n, in ℤa |n₀|.
    ///
    /// # Panics
    ///
    /// Where a value n·b does not fit in an `i128`, which a normal below 2⁶⁴ in magnitude and a
    /// lattice spanned by basis vectors eᵢ exclude.
    pub(crate) fn step(&self, normal: [i128; N]) -> i128 {
        self.basis.iter().fold(0_i128, |g, b| {
            let value = (0..N)
                .try_fold(0_i128, |s, j| {
                    s.checked_add(normal[j].checked_mul(i128::from(b[j]))?)
                })
                .expect("a normal below 2⁶⁴ and a lattice of unit vectors");
            i128::try_from(gcd_u128(g.unsigned_abs(), value.unsigned_abs()))
                .expect("a step of a lattice of unit vectors fits in i128")
        })
    }

    /// Whether the lattice is spanned by basis vectors eᵢ of the coordinate system, so that it is
    /// a product of ℤ in the periodic coordinates and {0} in the others.
    pub(crate) fn is_spanned_by_unit_vectors(&self) -> bool {
        self.basis.iter().all(|b| {
            b.components().iter().filter(|&&x| x != 0).count() == 1
                && b.components().iter().all(|&x| x == 0 || x == 1)
        })
    }

    /// Whether the lattice holds every vector of `other`.
    ///
    /// # Errors
    ///
    /// As [`contains`](Self::contains).
    pub(crate) fn includes(&self, other: &Self) -> Result<bool> {
        for b in &other.basis {
            if !self.contains(&b.to_rational()?)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl<const N: usize> Default for TranslationLattice<N> {
    fn default() -> Self {
        Self::zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    fn v2(a: Rational, b: Rational) -> Vector<Rational, 2> {
        Vector::new([a, b])
    }

    #[test]
    fn the_frieze_lattice_reduces_the_first_component_only() {
        let frieze = TranslationLattice::<2>::new(&[Vector::new([1, 0])]).unwrap();
        assert_eq!(frieze.rank(), 1);
        assert_eq!(
            frieze.reduce(&v2(r(3, 2), r(4, 3))),
            Ok(v2(r(1, 2), r(4, 3)))
        );
        assert_eq!(
            frieze.reduce(&v2(r(-1, 2), r(-1, 3))),
            Ok(v2(r(1, 2), r(-1, 3)))
        );
        assert_eq!(frieze.contains(&v2(r(5, 1), Rational::ZERO)), Ok(true));
        assert_eq!(
            frieze.contains(&v2(Rational::ZERO, Rational::ONE)),
            Ok(false)
        );
        // Redundant generators span the same lattice, with the same basis.
        let again =
            TranslationLattice::<2>::new(&[Vector::new([2, 0]), Vector::new([-3, 0])]).unwrap();
        assert_eq!(again, frieze);
    }

    #[test]
    fn the_unit_cell_lattice_reduces_into_the_cell() {
        let full = TranslationLattice::<3>::full();
        assert_eq!(full.rank(), 3);
        let t = Vector::new([r(7, 4), r(-1, 3), Rational::ONE]);
        assert_eq!(
            full.reduce(&t),
            Ok(Vector::new([r(3, 4), r(2, 3), Rational::ZERO]))
        );
        assert_eq!(
            TranslationLattice::<3>::new(&[
                Vector::new([0, 0, 1]),
                Vector::new([0, 1, 0]),
                Vector::new([1, 0, 0]),
            ]),
            Ok(full.clone())
        );
        // The zero lattice keeps every translation.
        let zero = TranslationLattice::<3>::zero();
        assert_eq!(zero.rank(), 0);
        assert_eq!(zero.reduce(&t), Ok(t));
        assert_eq!(zero.contains(&Vector::zero()), Ok(true));
        assert_eq!(TranslationLattice::<3>::new(&[]), Ok(zero.clone()));
        assert_eq!(full.includes(&zero), Ok(true));
        assert_eq!(zero.includes(&full), Ok(false));
    }

    #[test]
    fn a_sublattice_reduces_by_its_hermite_basis() {
        // (2, 0) and (1, 1) span the lattice with basis (1, 1), (0, 2): the points with x + y even.
        let l = TranslationLattice::<2>::new(&[Vector::new([2, 0]), Vector::new([1, 1])]).unwrap();
        assert_eq!(l.basis(), &[Vector::new([1, 1]), Vector::new([0, 2])]);
        let one = Rational::ONE;
        let z = Rational::ZERO;
        assert_eq!(l.reduce(&v2(one, z)), Ok(v2(z, one)));
        assert_eq!(l.equivalent(&v2(one, z), &v2(z, one)), Ok(true));
        assert_eq!(l.contains(&v2(one, one)), Ok(true));
        assert_eq!(l.contains(&v2(one, z)), Ok(false));
        assert_eq!(TranslationLattice::<2>::full().includes(&l), Ok(true));
        assert_eq!(l.includes(&TranslationLattice::full()), Ok(false));
        // Four generators of ℤ³ with entries near 10³.
        let four = [
            [-248, 971, 903],
            [-527, -17, -801],
            [565, 502, -146],
            [-105, -250, -605],
        ]
        .map(Vector::new);
        assert_eq!(
            TranslationLattice::new(&four),
            Ok(TranslationLattice::full())
        );
        // A layer lattice in three dimensions: z is not reduced.
        let layer = TranslationLattice::<3>::new(&[Vector::new([1, 0, 0]), Vector::new([0, 1, 0])])
            .unwrap();
        let t = Vector::new([r(3, 2), r(-1, 4), r(5, 2)]);
        assert_eq!(
            layer.reduce(&t),
            Ok(Vector::new([r(1, 2), r(3, 4), r(5, 2)]))
        );
    }

    #[test]
    fn representatives_that_do_not_fit_are_overflow() {
        // −1/2 modulo (2⁶³ − 1)ℤ is 2⁶³ − 3/2, whose numerator does not fit.
        let wide = TranslationLattice::<1>::new(&[Vector::new([i64::MAX])]).unwrap();
        assert!(matches!(
            wide.reduce(&Vector::new([r(-1, 2)])),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(
            wide.reduce(&Vector::new([r(1, 2)])),
            Ok(Vector::new([r(1, 2)]))
        );
        // The pivot 2⁶³ of (−2⁶³) does not fit.
        assert!(matches!(
            TranslationLattice::<1>::new(&[Vector::new([i64::MIN])]),
            Err(Error::Overflow { .. })
        ));
    }

    #[test]
    fn membership_is_decided_also_where_the_representative_does_not_fit() {
        // −1/2 modulo (2⁶³ − 1)ℤ is 2⁶³ − 3/2, which does not fit: no vector of the lattice,
        // equivalent to itself, not to −3/2 nor to 1/2.
        let wide = TranslationLattice::<1>::new(&[Vector::new([i64::MAX])]).unwrap();
        let half = Vector::new([r(-1, 2)]);
        assert!(wide.reduce(&half).is_err());
        assert_eq!(wide.contains(&half), Ok(false));
        assert_eq!(wide.contains(&Vector::new([r(-i64::MAX, 1)])), Ok(true));
        assert_eq!(wide.equivalent(&half, &half), Ok(true));
        assert_eq!(wide.equivalent(&half, &Vector::new([r(-3, 2)])), Ok(false));
        assert_eq!(wide.equivalent(&half, &Vector::new([r(1, 2)])), Ok(false));
    }

    #[test]
    fn values_on_the_way_beyond_i64_are_exact() {
        // The lattice of (1, 2⁶²): (5/2, 2⁶³ − 1) − 2·(1, 2⁶²) = (1/2, −1), though 2·2⁶² does
        // not fit; (2, 2⁶³ − 1) is no vector of it.
        let l = TranslationLattice::<2>::new(&[Vector::new([1, 1 << 62])]).unwrap();
        let t = v2(r(5, 2), r(i64::MAX, 1));
        assert_eq!(l.reduce(&t), Ok(v2(r(1, 2), r(-1, 1))));
        assert_eq!(l.contains(&v2(r(2, 1), r(i64::MAX, 1))), Ok(false));
        assert_eq!(l.equivalent(&t, &v2(r(1, 2), r(-1, 1))), Ok(true));
    }

    fn rational() -> impl Strategy<Value = Rational> {
        (-20_i64..=20, prop::sample::select(vec![1_i64, 2, 3, 4, 6]))
            .prop_map(|(n, d)| Rational::new(n, d).unwrap())
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(500))]

        #[test]
        fn representatives_do_not_change_by_a_lattice_vector(
            generators in prop::collection::vec(prop::array::uniform3(-4_i64..=4), 0..4),
            t in prop::array::uniform3(rational()),
            k in prop::collection::vec(-3_i64..=3, 4),
        ) {
            let generators: Vec<Vector<i64, 3>> = generators.into_iter().map(Vector::new).collect();
            let l = TranslationLattice::new(&generators).unwrap();
            let t = Vector::new(t);
            let reduced = l.reduce(&t).unwrap();
            // t plus an integer combination of the generators has the same representative.
            let mut shifted = t;
            for (g, &k) in generators.iter().zip(&k) {
                for j in 0..3 {
                    shifted[j] = shifted[j]
                        .checked_add(Rational::integer(k * g[j]).unwrap())
                        .unwrap();
                }
            }
            prop_assert_eq!(l.reduce(&shifted), Ok(reduced));
            prop_assert_eq!(l.reduce(&reduced), Ok(reduced));
            // The representative differs from t by an integer combination of the generators: the
            // difference lies in the lattice the generators span, decided by the normal form of
            // the generators with the difference added.
            let difference = t.checked_sub(&reduced).unwrap();
            prop_assert!(difference.components().iter().all(|x| x.is_integer()));
            let d = Vector::new(difference.components().map(Rational::numer));
            let mut with = generators.clone();
            with.push(d);
            prop_assert_eq!(TranslationLattice::new(&with), Ok(l.clone()));
            // Each pivot component of the representative lies in [0, pivot).
            for (b, &p) in l.basis.iter().zip(&l.pivots) {
                prop_assert!(reduced[p] >= Rational::ZERO && reduced[p] < Rational::integer(b[p]).unwrap());
            }
        }
    }

    #[test]
    fn the_periodic_coordinates_and_the_step_of_lattices_of_every_rank() {
        let line = TranslationLattice::<1>::full();
        assert!(line.periodic(0));
        assert_eq!(line.step([3]), 3);
        let za = TranslationLattice::new(&[Vector::new([1, 0])]).unwrap();
        assert_eq!((za.periodic(0), za.periodic(1)), (true, false));
        assert_eq!((za.step([2, 5]), za.step([0, 1])), (2, 0));
        let plane = TranslationLattice::<2>::full();
        assert_eq!(plane.step([2, 4]), 2);
        // A layer lattice ℤa + ℤb of three dimensions, and the lattice of rank 0.
        let layer =
            TranslationLattice::new(&[Vector::new([1, 0, 0]), Vector::new([0, 1, 0])]).unwrap();
        assert_eq!([0, 1, 2].map(|i| layer.periodic(i)), [true, true, false]);
        assert_eq!(layer.step([0, 0, 1]), 0);
        assert_eq!(layer.step([4, 6, 1]), 2);
        assert!(!TranslationLattice::<3>::zero().periodic(0));
        assert_eq!(TranslationLattice::<3>::zero().step([1, 1, 1]), 0);
    }
}

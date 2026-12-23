//! Voigt's two-index notation of tensors with symmetric index pairs (ITC Vol. D § 1.1.4.10,
//! pp. 24–27): an index pair ij becomes one index α = 1…6 for 11, 22, 33, 23, 31, 12
//! (eq. (1.1.4.6)), and a component with α = 4, 5, 6 carries the factor of its pair.

use super::form::{component_count, index_digits};
use super::spec::{IntrinsicSymmetry, TensorRank, TensorSpec};
use super::value::{Tensor, check_intrinsic_symmetry};
use crate::error::{Error, Result};
use crate::tolerances::{Components, Tolerance};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "Voigt's notation";

/// The factor between a component in Voigt's notation and the component of the tensor, for the
/// indices 4, 5 and 6 of a pair: one or two.
///
/// It depends on the quantity. It is two where the component stands for the sum of the two equal
/// ones, as for the strain, `S₄ = 2S₂₃`, the piezoelectric d and the elastic compliances s, one
/// where it is the component itself, as for the stress, `T₄ = T₂₃`, the piezoelectric e, the
/// elastic stiffnesses c and the susceptibility of second-harmonic generation. The caller gives one
/// per pair of indices, two at rank 4.
///
/// # Printed source
///
/// ITC Vol. D, 2nd ed. (2013), § 1.1.4.10 (pp. 24–27); for the susceptibility § 1.7.2.2.1.3
/// (p. 185).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum VoigtFactor {
    /// 1: the component itself.
    One,
    /// 2: the sum of the two components that the symmetry makes equal, such as `S₂₃ + S₃₂`.
    Two,
}

impl VoigtFactor {
    /// The two factors, 1 and 2.
    ///
    /// ```
    /// use symcrys::VoigtFactor;
    ///
    /// assert_eq!(VoigtFactor::ALL.len(), 2);
    /// assert_eq!(VoigtFactor::ALL[0], VoigtFactor::One);
    /// ```
    pub const ALL: [Self; 2] = [Self::One, Self::Two];

    /// The factor as a number, 1 or 2.
    #[must_use]
    pub const fn factor(self) -> f64 {
        match self {
            Self::One => 1.0,
            Self::Two => 2.0,
        }
    }
}

/// A tensor in Voigt's notation, an array whose shape follows from its specification.
///
/// An index of the array that stands for a pair runs from 0 to 5, for 11, 22, 33, 23, 31, 12 in
/// this order: it is Voigt's index, 1 to 6, less 1.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum Voigt {
    /// A symmetric tensor of rank 2, such as the strain: `v[α]`.
    Vector([f64; 6]),
    /// A tensor of rank 3 symmetric in its last pair, such as the piezoelectric `d_iα`, or totally:
    /// `v[i][α]`.
    ThreeBySix([[f64; 6]; 3]),
    /// A tensor of rank 3 symmetric in its first pair alone, such as the piezoelectric `e_αk`:
    /// `v[α][k]`.
    SixByThree([[f64; 3]; 6]),
    /// A tensor of rank 4 symmetric in both pairs, such as the elastic stiffnesses `c_αβ`:
    /// `v[α][β]`.
    SixBySix([[f64; 6]; 6]),
}

/// The Voigt index (0-based) of an index pair, eq. (1.1.4.6).
const ALPHA: [[usize; 3]; 3] = [[0, 5, 4], [5, 1, 3], [4, 3, 2]];

/// The index pair of a Voigt index, in the order ITC names it: 11, 22, 33, 23, 31, 12.
const PAIR: [[usize; 2]; 6] = [[0, 0], [1, 1], [2, 2], [1, 2], [2, 0], [0, 1]];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Vector,
    ThreeBySix,
    SixByThree,
    SixBySix,
}

/// The first index of each contracted pair, and the shape.
fn layout(spec: TensorSpec) -> Result<(&'static [usize], Shape)> {
    use IntrinsicSymmetry as I;
    match (spec.rank(), spec.intrinsic_symmetry()) {
        (TensorRank::Two, I::SymmetricFirstPair | I::SymmetricLastPair | I::TotallySymmetric) => {
            Ok((&[0], Shape::Vector))
        }
        (TensorRank::Three, I::SymmetricLastPair | I::TotallySymmetric) => {
            Ok((&[1], Shape::ThreeBySix))
        }
        (TensorRank::Three, I::SymmetricFirstPair) => Ok((&[0], Shape::SixByThree)),
        (
            TensorRank::Four,
            I::SymmetricPairs | I::SymmetricPairsExchangeable | I::TotallySymmetric,
        ) => Ok((&[0, 2], Shape::SixBySix)),
        _ => Err(Error::InvalidInput {
            operation: "Voigt's notation",
            reason: "Voigt's notation does not contract the specification: it applies at rank 2 \
                     symmetric, rank 3 symmetric in one pair or totally, rank 4 symmetric in both \
                     pairs or totally; pass such a specification",
        }),
    }
}

fn check_factors(pairs: &[usize], factors: &[VoigtFactor]) -> Result<()> {
    if factors.len() == pairs.len() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            operation: "Voigt's notation",
            reason: "the number of factors is not the number of pairs of indices that Voigt's \
                     notation contracts, one at rank 2 and 3 and two at rank 4: pass one factor \
                     for rank 2 and 3, two for rank 4",
        })
    }
}

/// The two Voigt indices (0-based; one of them unused for rank 2) of a flat tensor index, the
/// product of the factors of its pairs, and whether each pair is in the order of [`PAIR`].
fn voigt_index(
    flat: usize,
    rank: usize,
    pairs: &[usize],
    factors: &[VoigtFactor],
) -> ([usize; 2], f64, bool) {
    let d = index_digits::<3>(flat, rank);
    let mut index = [0; 2];
    let mut n = 0;
    let mut factor = 1.0;
    let mut canonical = true;
    let mut k = 0;
    for (p, &first) in pairs.iter().enumerate() {
        while k < first {
            index[n] = d[k];
            n += 1;
            k += 1;
        }
        let alpha = ALPHA[d[first]][d[first + 1]];
        index[n] = alpha;
        n += 1;
        if alpha >= 3 {
            factor *= factors[p].factor();
        }
        canonical &= PAIR[alpha] == [d[first], d[first + 1]];
        k = first + 2;
    }
    while k < rank {
        index[n] = d[k];
        n += 1;
        k += 1;
    }
    (index, factor, canonical)
}

impl Tensor<3> {
    /// The tensor in Voigt's notation, which writes a symmetric pair of indices as one index: 11 as
    /// 1, 22 as 2, 33 as 3, 23 as 4, 31 as 5, 12 as 6.
    ///
    /// It writes a symmetric tensor of rank 2, one of rank 3 symmetric in its first or last pair
    /// and one of rank 4 symmetric in both pairs, a totally symmetric one at each of these ranks.
    /// Where a pair is 4, 5 or 6, the component is multiplied by the factor of the pair in
    /// `factors` ([`VoigtFactor`]), one factor at rank 2 and 3, two at rank 4. Of two components
    /// that differ within the tolerance of the tensor, the one with the pair as written here is
    /// taken: 23, 31, 12.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for any other specification, such as one of rank 4 symmetric in one
    /// pair only, or another number of factors; [`Error::OutOfRange`] for a component that its
    /// factors take beyond `f64::MAX`.
    // ITC Vol. D § 1.1.4.10, pp. 24–27; the pairs of indices, eq. (1.1.4.6), p. 24. Each entry is
    // exact: the factors of a component, 1, 2 or 4, are powers of 2.
    pub fn to_voigt(&self, factors: &[VoigtFactor]) -> Result<Voigt> {
        crate::error::named("Tensor::to_voigt", || {
            let spec = self.spec();
            let (pairs, shape) = layout(spec)?;
            check_factors(pairs, factors)?;
            let rank = spec.rank().number();
            let mut matrix = [[0.0; 6]; 6];
            for (flat, &x) in self.components().iter().enumerate() {
                let (index, factor, canonical) = voigt_index(flat, rank, pairs, factors);
                if !canonical {
                    continue;
                }
                let value = factor * x + 0.0;
                if !value.is_finite() {
                    return Err(Error::OutOfRange {
                        operation: OPERATION,
                    });
                }
                match shape {
                    Shape::Vector => matrix[0][index[0]] = value,
                    _ => matrix[index[0]][index[1]] = value,
                }
            }
            Ok(match shape {
                Shape::Vector => Voigt::Vector(matrix[0]),
                Shape::ThreeBySix => Voigt::ThreeBySix([matrix[0], matrix[1], matrix[2]]),
                Shape::SixByThree => Voigt::SixByThree(std::array::from_fn(|a| {
                    [matrix[a][0], matrix[a][1], matrix[a][2]]
                })),
                Shape::SixBySix => Voigt::SixBySix(matrix),
            })
        })
    }

    /// The tensor of space that an array in Voigt's notation stands for, checked within 10⁻⁵
    /// ([`EPSILON`](crate::EPSILON)): the reverse of [`to_voigt`](Self::to_voigt).
    ///
    /// # Errors
    ///
    /// Those of [`read_voigt_with`](Self::read_voigt_with).
    pub fn read_voigt(spec: TensorSpec, voigt: &Voigt, factors: &[VoigtFactor]) -> Result<Self> {
        crate::error::named("Tensor::read_voigt", || {
            Self::read_voigt_with(spec, voigt, factors, Tolerance::default())
        })
    }

    /// The tensor of space that an array in Voigt's notation stands for, checked within a
    /// tolerance: the reverse of [`to_voigt`](Self::to_voigt).
    ///
    /// A component whose pair is 4, 5 or 6 is divided by the factor of the pair in `factors`
    /// ([`VoigtFactor`]), one factor at rank 2 and 3, two at rank 4. The components must have the
    /// intrinsic symmetry of the specification within the tolerance, as for
    /// [`new_with`](Self::new_with): a matrix of elastic stiffnesses must be symmetric.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a specification that Voigt's notation does not write, another
    /// number of factors, or an array of another shape than the specification gives;
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] for a component
    /// that is not zero and is rounded to zero; [`Error::NotIntrinsicallySymmetric`] for an array
    /// that lacks the intrinsic symmetry.
    pub fn read_voigt_with(
        spec: TensorSpec,
        voigt: &Voigt,
        factors: &[VoigtFactor],
        tolerance: Tolerance<Components>,
    ) -> Result<Self> {
        crate::error::named("Tensor::read_voigt_with", || {
            let operation = OPERATION;
            let (pairs, shape) = layout(spec)?;
            check_factors(pairs, factors)?;
            let entry: Box<dyn Fn([usize; 2]) -> f64> = match (shape, voigt) {
                (Shape::Vector, Voigt::Vector(v)) => Box::new(move |i| v[i[0]]),
                (Shape::ThreeBySix, Voigt::ThreeBySix(v)) => Box::new(move |i| v[i[0]][i[1]]),
                (Shape::SixByThree, Voigt::SixByThree(v)) => Box::new(move |i| v[i[0]][i[1]]),
                (Shape::SixBySix, Voigt::SixBySix(v)) => Box::new(move |i| v[i[0]][i[1]]),
                _ => {
                    return Err(Error::InvalidInput {
                        operation,
                        reason: "the shape of the Voigt array is not that of the specification: \
                                 pass 6 entries for rank 2, 3 × 6 or 6 × 3 for rank 3 (symmetric \
                                 in the last or the first pair), 6 × 6 for rank 4",
                    });
                }
            };
            let rank = spec.rank().number();
            let dim = component_count::<3>(rank);
            let mut components = Vec::with_capacity(dim);
            for flat in 0..dim {
                let (index, factor, _) = voigt_index(flat, rank, pairs, factors);
                let v = entry(index);
                if !v.is_finite() {
                    return Err(Error::NotFinite { operation });
                }
                let x = v / factor + 0.0;
                if v != 0.0 && x == 0.0 {
                    return Err(Error::OutOfRange { operation });
                }
                components.push(x);
            }
            check_intrinsic_symmetry::<3>(spec, &components, tolerance)?;
            Ok(Self::unchecked(spec, components.into_boxed_slice()))
        })
    }
}

#[cfg(test)]
mod tests;

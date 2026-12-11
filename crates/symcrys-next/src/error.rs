//! The error of every fallible operation of the crate: one variant per kind of failure, with the
//! data that describe it.

use std::borrow::Cow;
use std::fmt;

use crate::math::Rational;

/// The result of a fallible operation of the crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Why an operation was refused.
///
/// Each variant names what went wrong and carries the data a caller needs to react to it; the
/// [`Display`](fmt::Display) form is a sentence for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An exact result, or a value on the way to it, does not fit the integers of the crate
    /// (magnitude below 2⁶³).
    Overflow {
        /// The operation whose result does not fit.
        operation: &'static str,
    },
    /// A matrix without inverse where one is needed: its determinant is zero, or, for an integral
    /// inverse, not `1` or `-1`; a degenerate basis, whose ratio of the determinant to the product
    /// of the edge lengths is at most
    /// [`FLAT_CELL_RATIO`](crate::tolerances::FLAT_CELL_RATIO).
    Singular {
        /// The operation that needs the inverse.
        operation: &'static str,
    },
    /// A number that is not finite (`inf` or `NaN`) where a finite one is needed.
    NotFinite {
        /// The operation that reads the number.
        operation: &'static str,
    },
    /// A floating-point result beyond the range of `f64`: above `f64::MAX` in magnitude, or a
    /// non-zero value that would underflow to zero.
    OutOfRange {
        /// The operation whose result is out of range.
        operation: &'static str,
    },
    /// The zero vector where a direction is needed.
    ZeroVector {
        /// The operation that needs a direction.
        operation: &'static str,
    },
    /// Input outside the domain of an operation, for the reason given.
    InvalidInput {
        /// The operation that refuses the input.
        operation: &'static str,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// A linear part of an operation in the lattice basis whose determinant is not `1` or `-1`, so
    /// that the operation maps no lattice onto itself.
    NotUnimodular {
        /// The determinant, exactly, in decimal digits (`"0"`, `"-9223372036854775808"`): the
        /// determinant of a matrix of 64-bit entries can exceed every integer type of the crate.
        determinant: String,
    },
    /// An entry of a change of basis P (and only of P) that is no fraction with a denominator of
    /// at most `largest_denominator` within the tolerance: P is a change between lattice bases,
    /// whose entries are fractions such as 1/2 and 1/3.
    NotRational {
        /// The entry as given.
        entry: f64,
        /// The tolerance of the call.
        tolerance: f64,
        /// The largest denominator the tolerance admits.
        largest_denominator: i64,
    },
    /// An entry of a rational matrix that is not an integer where an integer matrix is asked for.
    NotInteger {
        /// The row of the entry, from 0.
        row: usize,
        /// The column of the entry, from 0.
        column: usize,
        /// The entry.
        entry: Rational,
    },
    /// A change of coordinates with a shift of origin applied to a point operation, which acts
    /// about the origin and is changed by a change of basis only.
    NotChangeOfBasis,
    /// A component of the origin shift of a change of coordinates given in floating point that is
    /// no fraction written to rounding: a change is exact, and a shift computed from a structure
    /// is subtracted from the points by the caller.
    NotWrittenFraction {
        /// The index of the component, from 0.
        component: usize,
        /// The component as given.
        value: f64,
    },
    /// A tolerance that is not finite, not above 0 or not below the bound of its kind.
    InvalidTolerance {
        /// The tolerance as given.
        value: f64,
        /// The kind of compared object.
        kind: &'static str,
        /// The bound of the kind.
        bound: f64,
    },
    /// A division by zero.
    DivisionByZero {
        /// The operation that divides.
        operation: &'static str,
    },
    /// Text that does not have the expected form.
    Parse {
        /// The text as given.
        input: String,
        /// What the text should have been.
        expected: Cow<'static, str>,
    },
    /// A list of operations that is not a group, for the reason given.
    NotAGroup(GroupDefect),
    /// A group with more elements than the bound of its kind.
    OrderExceeded {
        /// The largest order allowed.
        bound: usize,
    },
    /// A basis whose metric an operation of a group does not keep within the tolerance: it
    /// contradicts the restrictions on the cell of the group.
    MetricNotKept {
        /// The 0-based index of the first such operation of the group.
        index: usize,
        /// The largest entry of `|RᵀR − 1|` for it, `R = B·W·B⁻¹`.
        deviation: f64,
    },
    /// A box that meets more symmetry elements than the bound.
    ElementsExceeded {
        /// The number of symmetry elements the box meets; `u128::MAX` where it is that many or
        /// more.
        count: u128,
        /// The largest number allowed.
        bound: usize,
    },
    /// A symbol that names more than one group or setting, where one is needed.
    Ambiguous {
        /// The symbol as given.
        input: String,
        /// What it names: the keys of the groups, or the settings of one group.
        candidates: Vec<String>,
    },
    /// A setting index that the group does not have.
    UnknownSetting {
        /// The 1-based index as given.
        index: usize,
        /// The number of settings of the group, numbered from 1.
        count: usize,
    },
    /// A Cartesian matrix that is not orthogonal within the tolerance.
    NotOrthogonal {
        /// The 0-based position of the operation in the list; 0 for a single matrix.
        index: usize,
        /// The largest entry of `|MᵀM − 1|`.
        deviation: f64,
    },
    /// A Cartesian matrix that is no crystallographic point operation within N times the
    /// tolerance in N dimensions: no rotation by 360°/n, n = 1, 2, 3, 4, 6, nor its product with
    /// the inversion.
    NotCrystallographic {
        /// The 0-based position of the operation in the list.
        index: usize,
        /// How far the trace lies from an integer, or the largest entry by which the matrix
        /// differs from the operation it reads as.
        deviation: f64,
    },
    /// Cartesian operations that do not settle into a group within the tolerance, for the reason
    /// given.
    NoGroupWithin(ToleranceDefect),
    /// A tolerance for directions below the deviation of the caller's operations from the group
    /// made exact: below it the matrices cannot tell whether a direction lies on an element.
    ToleranceBelowDeviation {
        /// The tolerance passed.
        tolerance: f64,
        /// The largest operator distance ‖A − E‖₂ of an operation from its exact counterpart, how
        /// far it moves a unit vector from where the exact one moves it.
        deviation: f64,
    },
    /// Operations of a group modulo ℤᴺ in a basis of their lattice that the changes of basis tried
    /// ([`AffineGroup::space_group`](crate::AffineGroup::space_group)) do not reach from a
    /// conventional cell, so that no group of the catalogue is found.
    NotConventional(ConventionalDefect),
    /// The operations of a list kept within a tolerance are not closed under products: the
    /// product of two kept ones stands in the list and is dropped. The tolerance lies between two
    /// distortions of the cell; a smaller one keeps fewer operations, a larger one more. Indices
    /// are 0-based positions in the list.
    NotClosed {
        /// The kept operation applied second.
        left: usize,
        /// The kept operation applied first.
        right: usize,
        /// Their product, dropped.
        product: usize,
    },
    /// A tensor form whose components above the threshold of their remainders are not as many as
    /// the invariant tensors have dimensions: fewer where a component is independent of those
    /// before it by no more than the deviation of a caller's operations from the group made exact
    /// allows, more where the operations are too far from a group for the threshold.
    FormUnresolved {
        /// The dimension of the invariant tensors, the trace of the group average.
        dimension: usize,
        /// The components whose remainder lies above the threshold.
        pivots: usize,
    },
    /// A tensor that lacks the index symmetry of its specification: two components that the
    /// symmetry relates differ by the tolerance or more, relative to the largest component.
    /// Components are numbered by their flat 0-based index, the first tensor index the slowest.
    NotIndexSymmetric {
        /// A component.
        component: usize,
        /// The component it should equal, up to the sign of the symmetry.
        partner: usize,
        /// Their difference relative to the largest component.
        deviation: f64,
    },
}

/// Why Cartesian operations do not settle into a group within a tolerance: matrices whose errors
/// are too large for it, or a tolerance too large for the distances of the operations. Indices
/// are 0-based: of the elements for elements (the caller's list where it is the whole group, else
/// the closure), of the caller's list for an operation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ToleranceDefect {
    /// Two elements of the closure are one operation with different rounding errors, or settle
    /// onto one operation when the group is made exact.
    NearCopies {
        /// The first element.
        first: usize,
        /// The second element.
        second: usize,
    },
    /// The averaging that makes the group exact does not settle, or a product lies near no
    /// element.
    Unsettled,
    /// The group made exact is orthogonal and closed under products only to these, not to
    /// [`IDEAL_RESIDUAL`](crate::tolerances::IDEAL_RESIDUAL).
    Residual {
        /// The largest entry of `|MᵀM − 1|`.
        orthogonality: f64,
        /// The largest entry by which a product differs from its element.
        closure: f64,
    },
    /// An operation of the caller lies this far from the nearest element of the group made exact.
    FarFrom {
        /// The operation of the caller.
        index: usize,
        /// The largest difference of an entry from the nearest element.
        deviation: f64,
    },
}

impl fmt::Display for ToleranceDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let larger = "matrices with errors too large for the tolerance: pass a larger one (about \
                      ten times their rounding), or more accurate matrices";
        let smaller = "pass a smaller tolerance, or more accurate matrices";
        match self {
            Self::NearCopies { first, second } => write!(
                f,
                "elements {first} and {second} are one operation: with rounding errors above the \
                 tolerance pass a larger one (about ten times their rounding); where it merges \
                 distinct operations, a smaller one"
            ),
            Self::Unsettled => write!(f, "the averaging does not settle into a group; {larger}"),
            Self::Residual {
                orthogonality,
                closure,
            } => write!(
                f,
                "the group made exact is orthogonal to {orthogonality:.2e} and closed under \
                 products to {closure:.2e}, not to {}; {smaller}",
                crate::tolerances::IDEAL_RESIDUAL
            ),
            Self::FarFrom { index, deviation } => write!(
                f,
                "operation {index} lies {deviation:.2e} from the nearest element of the group \
                 made exact; {larger}"
            ),
        }
    }
}

/// Why operations are in no basis of their lattice that the changes of basis tried reach from a
/// conventional cell (ITA 2016 Table 2.1.1.1, p. 143). Indices are 0-based positions in the
/// elements of the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConventionalDefect {
    /// A translation besides those of ℤᴺ that the changes carrying the linear parts carry onto no
    /// centring translation of a group of the point group: the element (I, t) of this index. Each
    /// such change misses a first translation, in the order of the elements; the one given is the
    /// latest of these.
    Translation {
        /// The element.
        index: usize,
    },
    /// Linear parts that no change of basis tried carries from those of a group of the point
    /// group: in the plane a mirror along a diagonal of the cell.
    LinearParts,
}

impl fmt::Display for ConventionalDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Translation { index } => write!(
                f,
                "element {index} is a translation besides those of the lattice that the \
                 changes of basis tried carry onto no centring translation of a conventional cell"
            ),
            Self::LinearParts => write!(
                f,
                "the changes of basis tried carry the linear parts of no conventional cell onto \
                 them (a mirror along a diagonal of the cell)"
            ),
        }
    }
}

/// Why a list of operations is not a group; indices are 0-based positions in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GroupDefect {
    /// The identity is not in the list.
    MissingIdentity,
    /// Two entries are the same operation (modulo the lattice of translations of the group).
    Duplicate {
        /// The first of the two.
        first: usize,
        /// The second of the two.
        second: usize,
    },
    /// The product `left · right` of two entries is not in the list.
    ProductMissing {
        /// The entry applied second.
        left: usize,
        /// The entry applied first.
        right: usize,
    },
}

impl fmt::Display for Error {
    // One sentence per variant: the match grows with the variants.
    #[allow(clippy::too_many_lines)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow { operation } => write!(
                f,
                "{operation}: the exact result does not fit in a 64-bit integer"
            ),
            Self::Singular { operation } => {
                write!(f, "{operation}: the matrix has no such inverse")
            }
            Self::NotFinite { operation } => {
                write!(f, "{operation}: a number is not finite")
            }
            Self::OutOfRange { operation } => write!(
                f,
                "{operation}: the result is beyond the range of a double-precision number"
            ),
            Self::ZeroVector { operation } => {
                write!(f, "{operation}: the zero vector has no direction")
            }
            Self::InvalidInput { operation, reason } => write!(f, "{operation}: {reason}"),
            Self::NotUnimodular { determinant } => write!(
                f,
                "the linear part of an operation in the lattice basis has the determinant \
                 {determinant}, not 1 or -1: it maps no lattice onto itself"
            ),
            Self::NotRational {
                entry,
                tolerance,
                largest_denominator,
            } => write!(
                f,
                "change of coordinates: the entry {entry:?} of P is no fraction with a \
                 denominator of at most {largest_denominator} within the tolerance {tolerance:?}: \
                 P is a change between lattice bases (entries such as 1, 1/2, 1/3)"
            ),
            Self::NotInteger { row, column, entry } => write!(
                f,
                "the entry {entry} in row {row} and column {column} (counted from 0) is not an \
                 integer: only a matrix of integers converts to one"
            ),
            Self::NotChangeOfBasis => f.write_str(
                "a point operation acts about the origin and is changed by a change of basis \
                 only: this change of coordinates has a shift of origin, which would give the \
                 operation a translation part, of a group with translations",
            ),
            Self::NotWrittenFraction { component, value } => write!(
                f,
                "change of coordinates: component {component} ({value:?}) of the origin shift is no \
                 fraction written to rounding (such as 0.25 or 0.3333333333): a change of \
                 coordinates is exact; subtract a shift computed from a structure from the points"
            ),
            Self::InvalidTolerance { value, kind, bound } => write!(
                f,
                "the tolerance for {kind} must be a finite number above 0 and below {bound}, not {value}"
            ),
            Self::DivisionByZero { operation } => write!(f, "{operation}: division by zero"),
            Self::Parse { input, expected } => write!(f, "{input:?} is not {expected}"),
            Self::Ambiguous { input, candidates } => write!(
                f,
                "{input:?} names more than one: {}; give one of them",
                candidates.join(", ")
            ),
            Self::NotAGroup(defect) => write!(f, "the operations are not a group: {defect}"),
            Self::OrderExceeded { bound } => write!(
                f,
                "the operations generate more than {bound} elements, the bound of a group of \
                 this kind: for matrices with rounding errors pass a larger tolerance (about ten \
                 times their rounding), or the operations generate an infinite group (a rotation \
                 by an angle that is not 360°/n, a shear) or, modulo the lattice, more \
                 translations than the bound allows"
            ),
            Self::MetricNotKept { index, deviation } => write!(
                f,
                "the basis contradicts the restrictions on the cell of the group: operation \
                 {index} does not keep its metric within the tolerance (it deviates by \
                 {deviation:.2e}); pass a basis of the conventional cell"
            ),
            Self::ElementsExceeded { count, bound } => {
                let at_least = if *count == u128::MAX { "at least " } else { "" };
                write!(
                    f,
                    "the box meets {at_least}{count} symmetry elements, more than the bound \
                     {bound}: pass a smaller box"
                )
            }
            Self::UnknownSetting { index, count } => write!(
                f,
                "the group has no setting {index}: its settings are numbered 1 to {count}"
            ),
            Self::NotOrthogonal { index, deviation } => write!(
                f,
                "matrix {index} is not orthogonal within the tolerance: the largest entry of \
                 |MᵀM − 1| is {deviation:.2e}; for matrices with rounding errors pass a larger \
                 tolerance (about ten times their rounding)"
            ),
            Self::NotCrystallographic { index, deviation } => write!(
                f,
                "operation {index} is not a crystallographic point operation within the \
                 tolerance times the dimension: it differs by {deviation:.2e}"
            ),
            Self::ToleranceBelowDeviation {
                tolerance,
                deviation,
            } => write!(
                f,
                "the tolerance {tolerance} for directions is below the deviation {deviation:.2e} \
                 of the operations from the group made exact (the largest distance by which one \
                 moves a unit vector from where the exact operation moves it): pass a tolerance \
                 of at least the deviation, or more accurate operations"
            ),
            Self::NotConventional(defect) => write!(
                f,
                "the operations are in no basis of their lattice that the changes of basis \
                 tried reach from a conventional cell: {defect}; give them in a conventional cell"
            ),
            Self::NoGroupWithin(defect) => write!(
                f,
                "the operations do not settle into a group within the tolerance: {defect}"
            ),
            Self::FormUnresolved { dimension, pivots } => write!(
                f,
                "the tensor form is not resolved: the invariant tensors have {dimension} \
                 dimensions, but {pivots} components are independent beyond the deviation of the \
                 operations; pass more accurate operations"
            ),
            Self::NotIndexSymmetric {
                component,
                partner,
                deviation,
            } => write!(
                f,
                "the tensor lacks the index symmetry of its specification: components \
                 {component} and {partner} differ by {deviation:.2e} of the largest component"
            ),
            Self::NotClosed {
                left,
                right,
                product,
            } => write!(
                f,
                "the kept operations are not closed under products: operations {left} and \
                 {right} are kept within the tolerance, their product, operation {product}, is \
                 not; the tolerance lies between two distortions of the cell: pass a smaller one \
                 to keep fewer operations or a larger one to keep more"
            ),
        }
    }
}

impl fmt::Display for GroupDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingIdentity => write!(f, "the identity is missing"),
            Self::Duplicate { first, second } => {
                write!(f, "operations {first} and {second} are the same")
            }
            Self::ProductMissing { left, right } => write!(
                f,
                "the product of operations {left} and {right} is not among them"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variant_says_what_went_wrong() {
        assert_eq!(
            Error::Overflow {
                operation: "rational addition"
            }
            .to_string(),
            "rational addition: the exact result does not fit in a 64-bit integer"
        );
        assert_eq!(
            Error::DivisionByZero {
                operation: "rational division"
            }
            .to_string(),
            "rational division: division by zero"
        );
        assert_eq!(
            Error::Parse {
                input: "1/x".into(),
                expected: "a fraction n/d of integers".into()
            }
            .to_string(),
            "\"1/x\" is not a fraction n/d of integers"
        );
        assert_eq!(
            Error::NotAGroup(GroupDefect::MissingIdentity).to_string(),
            "the operations are not a group: the identity is missing"
        );
        assert_eq!(
            Error::NotAGroup(GroupDefect::ProductMissing { left: 2, right: 5 }).to_string(),
            "the operations are not a group: the product of operations 2 and 5 is not among them"
        );
        assert_eq!(
            Error::OrderExceeded { bound: 240 }.to_string(),
            "the operations generate more than 240 elements, the bound of a group of this kind: for \
             matrices with rounding errors pass a larger tolerance (about ten times their \
             rounding), or the operations generate an infinite group (a rotation by an angle \
             that is not 360°/n, a shear) or, modulo the lattice, more translations than the \
             bound allows"
        );
        assert_eq!(
            Error::Ambiguous {
                input: "2".into(),
                candidates: vec!["2 setting 1 (1 2 1)".into(), "2 setting 2 (1 1 2)".into()]
            }
            .to_string(),
            "\"2\" names more than one: 2 setting 1 (1 2 1), 2 setting 2 (1 1 2); give one of them"
        );
        assert_eq!(
            Error::ElementsExceeded {
                count: 4_000_004,
                bound: 1_000_000
            }
            .to_string(),
            "the box meets 4000004 symmetry elements, more than the bound 1000000: pass a smaller \
             box"
        );
        assert!(
            Error::ElementsExceeded {
                count: u128::MAX,
                bound: 1_000_000
            }
            .to_string()
            .starts_with("the box meets at least 340282366920938463463374607431768211455 ")
        );
        assert_eq!(
            Error::UnknownSetting { index: 4, count: 3 }.to_string(),
            "the group has no setting 4: its settings are numbered 1 to 3"
        );
        assert_eq!(
            Error::FormUnresolved {
                dimension: 2,
                pivots: 3
            }
            .to_string(),
            "the tensor form is not resolved: the invariant tensors have 2 dimensions, but 3 \
             components are independent beyond the deviation of the operations; pass more \
             accurate operations"
        );
        assert_eq!(
            Error::NotIndexSymmetric {
                component: 5,
                partner: 7,
                deviation: 0.25
            }
            .to_string(),
            "the tensor lacks the index symmetry of its specification: components 5 and 7 differ \
             by 2.50e-1 of the largest component"
        );
    }

    #[test]
    fn each_defect_of_a_conventional_cell_says_what_went_wrong() {
        assert_eq!(
            Error::NotConventional(ConventionalDefect::Translation { index: 2 }).to_string(),
            "the operations are in no basis of their lattice that the changes of basis tried \
             reach from a conventional cell: element 2 is a translation besides those of the \
             lattice that the changes of basis tried carry onto no centring translation of a \
             conventional cell; give them in a conventional cell"
        );
        assert_eq!(
            Error::NotConventional(ConventionalDefect::LinearParts).to_string(),
            "the operations are in no basis of their lattice that the changes of basis tried \
             reach from a conventional cell: the changes of basis tried carry the linear parts \
             of no conventional cell onto them (a mirror along a diagonal of the cell); give \
             them in a conventional cell"
        );
    }
}

//! The error of every fallible operation of the crate: one variant per kind of failure, with the
//! data that describe it.

use std::borrow::Cow;
use std::fmt;

use crate::math::Rational;
use crate::math::fraction::{WrittenFraction, written_fraction};
use crate::tolerances::kinds::ToleranceKind as _;
use crate::tolerances::{
    EXACT_GROUP_MATCH, EXACT_GROUP_PASSES, EXACT_GROUP_RESIDUAL, FLAT_CELL_RATIO,
    HALF_LEAST_DISTANCE, MetricTensors, NEAR_COPIES_FACTOR, WRITTEN_FRACTION_DENOMINATOR,
    WRITTEN_FRACTION_EPSILON, WRITTEN_TRANSLATION_DENOMINATOR, WRITTEN_TRANSLATION_PLACES,
};

/// The result of a function that can fail: a value, or an [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Why a value was refused, one variant per kind of failure, with the data that describe it.
///
/// A program reacts to the variant and reads its fields; the text ([`Display`](fmt::Display)) is a
/// sentence for people, which says what to pass instead. It begins with the method that was called,
/// which every variant holds in `operation` ([`operation`](Self::operation)). A method of
/// [`SymOp`](crate::SymOp) that every operation has is named `SymOp::…` also where it is called
/// through [`PointOp`](crate::PointOp) or [`AffineOp`](crate::AffineOp). Variants can be added, so
/// that a `match` needs an arm for others.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An exact result, or a value on the way to it, does not fit: an integer, or the numerator or
    /// denominator of a fraction, of 2⁶³ or more in magnitude.
    Overflow {
        /// The method the caller called, as its path (`Matrix::checked_mul`).
        operation: &'static str,
    },
    /// A matrix has no inverse where one is needed: its determinant is zero, or, for an inverse of
    /// integers, not 1 or −1. Or the basis of a cell is degenerate: its edge vectors lie on one
    /// line or in one plane, or so nearly that V/(abc) is at most 10⁻⁶ ([`FLAT_CELL_RATIO`]).
    Singular {
        /// The method the caller called, as its path (`Matrix::inverse`).
        operation: &'static str,
    },
    /// A number of the input is not finite, `inf` or `NaN`.
    NotFinite {
        /// The method the caller called, as its path (`LatticeBasis::new`).
        operation: &'static str,
    },
    /// A result in floating point lies beyond the range of `f64`: above `f64::MAX` in magnitude, or
    /// not zero but so small that it is rounded to zero.
    OutOfRange {
        /// The method the caller called, as its path (`LatticeBasis::metric`).
        operation: &'static str,
    },
    /// The zero vector is given where a direction is needed.
    ZeroVector {
        /// The method the caller called, as its path (`Hkl::zone_axis`).
        operation: &'static str,
    },
    /// The input lies outside what the method takes, for the reason given.
    InvalidInput {
        /// The method the caller called, as its path (`Hkil::new`).
        operation: &'static str,
        /// What is wrong with the input, and how to pass it.
        reason: &'static str,
    },
    /// The matrix of an operation in the basis of a lattice has a determinant other than 1 and −1,
    /// so that the operation does not map the lattice onto itself.
    NotUnimodular {
        /// The method the caller called, as its path (`SymOp::new`).
        operation: &'static str,
        /// The determinant in decimal digits (`"0"`, `"-9223372036854775808"`), exact also where it
        /// does not fit in an `i64`.
        determinant: String,
    },
    /// An entry of the matrix P of a change of coordinates, given in floating point, cannot be read
    /// as a fraction: none with a denominator of at most `largest_denominator` lies within the
    /// tolerance. Or it is a third or a sixth rounded to two or three decimals (0.333), which may
    /// be that fraction or the decimal, and lies farther from the fraction than the tolerance.
    NotRational {
        /// The method the caller called, as its path (`CoordinateChange::read`).
        operation: &'static str,
        /// The entry as given.
        entry: f64,
        /// The tolerance.
        tolerance: f64,
        /// The largest denominator that is read within this tolerance.
        largest_denominator: i64,
    },
    /// An entry of a matrix of fractions is not an integer, where a matrix of integers is asked
    /// for.
    NotInteger {
        /// The method the caller called, as its path (`Matrix::to_integer`).
        operation: &'static str,
        /// The row of the entry, from 0.
        row: usize,
        /// The column of the entry, from 0.
        column: usize,
        /// The entry.
        entry: Rational,
    },
    /// A point operation is transformed by a change of coordinates that moves the origin. A point
    /// operation acts about the origin, so that only a change of basis applies to it.
    NotChangeOfBasis {
        /// The method the caller called, as its path (`PointOp::transformed`).
        operation: &'static str,
    },
    /// A component of the origin shift of a change of coordinates, given in floating point, cannot
    /// be read as a fraction: it is not within 10⁻⁹ of one with a denominator of at most 1000. Or
    /// it is a third or a sixth rounded to two or three decimals (0.333), which may be that
    /// fraction or the decimal.
    ///
    /// A shift that is no fraction, such as one computed from a structure, is subtracted from the
    /// points instead.
    NotWrittenFraction {
        /// The method the caller called, as its path (`CoordinateChange::read`).
        operation: &'static str,
        /// The index of the component, from 0.
        component: usize,
        /// The component as given.
        value: f64,
    },
    /// A component of the translation part of an operation, given in floating point, is no multiple
    /// of 1/24, neither exactly nor rounded to three decimals or more (0.333 for 1/3). Any other
    /// translation is given as a fraction.
    NotWrittenTranslation {
        /// The method the caller called, as its path (`AffineOp::read`).
        operation: &'static str,
        /// The index of the component, from 0.
        component: usize,
        /// The component as given.
        value: f64,
    },
    /// A tolerance is not finite, not above 0 or not below the bound of its kind.
    InvalidTolerance {
        /// The method the caller called, as its path (`Tolerance::new`).
        operation: &'static str,
        /// The tolerance as given.
        value: f64,
        /// What the tolerance compares: `operations`, `directions`, `points`, `metric tensors` or
        /// `components of tensors`.
        kind: &'static str,
        /// The bound of the kind, which a tolerance must lie below.
        bound: f64,
    },
    /// A division by zero, or a fraction with the denominator 0, also in a text (`x+1/0,y`).
    DivisionByZero {
        /// The method the caller called, as its path (`Rational::checked_div`).
        operation: &'static str,
    },
    /// A text does not have the expected form.
    Parse {
        /// The method the caller called, as its path (`CrystalClass::from_str`).
        operation: &'static str,
        /// The text as given.
        input: String,
        /// What the text should have been.
        expected: Cow<'static, str>,
    },
    /// A list of operations is not a group, for the reason given.
    NotGroup {
        /// The method the caller called, as its path (`SiteSymmetry::point_group`).
        operation: &'static str,
        /// Why the list is no group.
        group_defect: GroupDefect,
    },
    /// A group has more elements than are accepted, such as the infinite one that a shear
    /// generates, or one whose operations count several times because their errors are larger than
    /// the tolerance.
    OrderExceeded {
        /// The method the caller called, as its path (`AffineGroup::new`).
        operation: &'static str,
        /// The largest order accepted, 240 for a group given by its operations.
        bound: usize,
    },
    /// A cell does not fit the group it is given with: an operation of the group changes its
    /// lengths or angles by more than the tolerance.
    ///
    /// A measured cell meets the restrictions of the group within its errors only and needs a
    /// larger tolerance
    /// ([`LatticeBasis::operations_in_bravais_group_with`](crate::lattices::LatticeBasis::operations_in_bravais_group_with)).
    MetricNotKept {
        /// The method the caller called, as its path (`Setting::wyckoff_distances_with`).
        operation: &'static str,
        /// The first such operation of the group, counted from 0.
        index: usize,
        /// How much it changes the cell: the largest entry of `|RᵀR − 1|` for the operation R in
        /// Cartesian coordinates.
        deviation: f64,
    },
    /// A box meets more symmetry elements than one call lists, one million; ask for a smaller box.
    SymmetryElementsExceeded {
        /// The method the caller called, as its path (`Setting::symmetry_elements_in`).
        operation: &'static str,
        /// The number of symmetry elements that the box meets, or 2⁵³ − 1
        /// ([`LARGEST_EXACT_COUNT`](crate::tolerances::LARGEST_EXACT_COUNT)) where there are that
        /// many or more.
        count: u64,
        /// The largest number that one call lists.
        bound: usize,
    },
    /// A symbol names more than one group or setting, where one is needed.
    ///
    /// No symbol of the catalogue does: each names one group of its family, and one that several
    /// settings share is read as the standard setting.
    Ambiguous {
        /// The method the caller called, as its path (`CrystalClass::setting_with`).
        operation: &'static str,
        /// The symbol as given.
        input: String,
        /// What it names, the groups or the settings; pass one of these.
        candidates: Vec<String>,
    },
    /// The group has no setting of the number given.
    UnknownSetting {
        /// The method the caller called, as its path (`CrystalClass::setting`).
        operation: &'static str,
        /// The number as given.
        number: usize,
        /// The number of settings of the group, numbered from 1.
        count: usize,
    },
    /// A Cartesian matrix is not orthogonal within the tolerance.
    NotOrthogonal {
        /// The method the caller called, as its path (`CartesianGroup::new`).
        operation: &'static str,
        /// The position of the operation in the list, counted from 0; 0 for a single matrix.
        index: usize,
        /// The largest entry of `|MᵀM − 1|` for the matrix M.
        deviation: f64,
    },
    /// A Cartesian matrix is no crystallographic point operation within three times the tolerance
    /// in space and twice in the plane: no rotation by 360°/n with n = 1, 2, 3, 4 or 6, nor such a
    /// rotation combined with an inversion or a reflection.
    ///
    /// An operation of a [`CartesianGroup`](crate::CartesianGroup) is examined in the exact group,
    /// so that a fivefold rotation is refused at every tolerance.
    // Within N times the tolerance in N dimensions, and the counterpart in the group made exact of
    // an operation of a group within N times `EXACT_GROUP_MATCH`.
    NotCrystallographic {
        /// The method the caller called, as its path (`CartesianGroup::describe_operations`).
        operation: &'static str,
        /// The position of the operation in the list, counted from 0; 0 for a single matrix.
        index: usize,
        /// How far the matrix lies from such an operation: its trace from an integer, or the
        /// largest difference of an entry.
        deviation: f64,
    },
    /// A Cartesian operation, or one that the operations generate, is a rotation of an order other
    /// than 1 to 6, alone or combined with an inversion. A group of Cartesian operations is a
    /// crystallographic point group, or a group with fivefold axes whose operations all have a
    /// rotation part of order 1 to 6: C5 and the icosahedral groups are such groups, C5h and D5h
    /// are not.
    // `docs/process/conventions.md`, "Tolerances".
    NotCrystallographicOrder {
        /// The method the caller called, as its path (`CartesianGroup::new`).
        operation: &'static str,
        /// The position of the operation in the list, counted from 0; `None` for one that the
        /// operations generate.
        index: Option<usize>,
        /// How far the trace of the rotation lies from that of the nearest rotation of an order
        /// from 1 to 6.
        deviation: f64,
    },
    /// Cartesian operations form no group within the tolerance, for the reason given.
    NoGroupWithin {
        /// The method the caller called, as its path (`CartesianGroup::new`).
        operation: &'static str,
        /// Why they form no group.
        tolerance_defect: ToleranceDefect,
    },
    /// A tolerance for a direction is smaller than the errors of the matrices of the group: these
    /// do not decide whether the direction lies on a symmetry element. Pass a tolerance of
    /// `operator_deviation` or more, or the matrices to more digits.
    ToleranceBelowDeviation {
        /// The method the caller called, as its path (`CartesianGroup::site_symmetry`).
        operation: &'static str,
        /// The tolerance passed, or the default.
        tolerance: f64,
        /// The largest distance by which a matrix as given moves a unit vector from where the exact
        /// operation moves it.
        // The largest operator distance ‖A − E‖₂.
        operator_deviation: f64,
    },
    /// The operations of a group are given in a basis that no change of basis tried connects with a
    /// conventional cell, so that the group is not identified
    /// ([`AffineGroup::space_group`](crate::AffineGroup::space_group)). Give them in the basis of a
    /// conventional cell.
    NotConventional {
        /// The method the caller called, as its path (`AffineGroup::space_group`).
        operation: &'static str,
        /// What fits no conventional cell.
        conventional_defect: ConventionalDefect,
    },
    /// Two operations of a list are symmetries of a lattice within the tolerance, but their
    /// product, also in the list, is not: with this tolerance the answer is no group. Indices are
    /// positions in the list, counted from 0.
    ///
    /// A tolerance above `deviation` keeps the product as well, and any that gives a group with the
    /// two operations lies above it. In a list that is itself a group another product can then be the
    /// one that is missing: repeated each time with a tolerance just above the deviation given, the
    /// call ends with the least tolerance above the first for which the operations kept form a group.
    /// A tolerance is below 1: at a deviation of 1 or more, in a cell far from the symmetry, none
    /// keeps the product, and one that gives a group does not keep both operations.
    NotClosed {
        /// The method the caller called, as its path
        /// (`LatticeBasis::operations_in_bravais_group_with`).
        operation: &'static str,
        /// The operation applied second.
        left: usize,
        /// The operation applied first.
        right: usize,
        /// Their product.
        product: usize,
        /// How much the product distorts the cell: the largest entry of `|RᵀR − 1|` for the
        /// operation R in Cartesian coordinates, at or above the tolerance.
        deviation: f64,
    },
    /// The errors of the matrices of a group leave open which components of a tensor are
    /// independent. Give the matrices to more digits.
    ///
    /// Matrices exact to rounding can be refused as well, at some small tilts against a setting:
    /// which ones depends on the class, the tensor and the axis of the tilt, from about 10⁻⁸ rad to
    /// some degrees. Take the form of the setting there and turn its tensors
    /// ([`Tensor::rotated`](crate::Tensor::rotated)).
    FormUnresolved {
        /// The method the caller called, as its path (`CartesianGroup::tensor_form`).
        operation: &'static str,
        /// The number of independent components that the group allows.
        dimension: usize,
        /// The number found with the errors of the matrices, which differs from it.
        // `dimension` is the trace of the group average, rounded; `pivots` those above the
        // threshold.
        pivots: usize,
    },
    /// The components of a tensor lack the intrinsic symmetry of its specification: two that it
    /// makes equal, up to the sign, differ by the tolerance or more, or one that it forbids is half
    /// the tolerance or more. A component is numbered by its place in the list of components,
    /// counted from 0.
    NotIntrinsicallySymmetric {
        /// The method the caller called, as its path (`Tensor::new`).
        operation: &'static str,
        /// A component.
        component: usize,
        /// The component that it should equal, up to the sign; for a component that the symmetry
        /// forbids, the component itself.
        partner: usize,
        /// Their difference, relative to the largest component; twice the value of a component that
        /// the symmetry forbids.
        deviation: f64,
    },
}

/// Why Cartesian operations form no group within a tolerance: the errors of the matrices are too
/// large for it, or the tolerance is so large that distinct operations count as one.
///
/// An element is numbered from 0, in the list given where this is the whole group, otherwise in the
/// group that the operations generate.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ToleranceDefect {
    /// Two elements lie so near each other that they are taken for one operation with two errors.
    NearCopies {
        /// The first element.
        first: usize,
        /// The second element.
        second: usize,
    },
    /// No exact group is found near the operations: the averaging that leads to it does not settle,
    /// or a product of two operations lies near none of them.
    Unsettled,
    /// The group found near the operations is not exact: its matrices are not orthogonal, or not
    /// closed under products, to 10⁻⁹ per entry ([`EXACT_GROUP_RESIDUAL`]).
    Residual {
        /// The largest entry of `|MᵀM − 1|` for a matrix M.
        orthogonality: f64,
        /// The largest difference of an entry of a product from that of its element.
        closure: f64,
    },
    /// An operation given lies the tolerance or farther from every element of the exact group.
    FarFrom {
        /// The position of the operation in the list, counted from 0.
        index: usize,
        /// The largest difference of an entry from the nearest element.
        deviation: f64,
    },
}

impl fmt::Display for ToleranceDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let errors_above = "the errors of the matrices exceed the tolerance: pass a tolerance \
                            above them, or give the matrices to more digits";
        match self {
            Self::NearCopies { first, second } => write!(
                f,
                "elements {first} and {second} (counted from 0) are one operation with two \
                 errors: in the closure they lie within {NEAR_COPIES_FACTOR} times the tolerance \
                 of each other (products of operations within the tolerance stay within a few \
                 times it), at most {HALF_LEAST_DISTANCE:.3} per entry (half of √2/3, which \
                 bounds from below the distance per entry of two orthogonal matrices of one time \
                 reversal in the group), or, made exact, within the tolerance; pass a tolerance \
                 above the errors of the matrices, or, where the two are distinct operations, a \
                 smaller one"
            ),
            Self::Unsettled => write!(
                f,
                "the averaging that makes the group exact does not settle within \
                 {EXACT_GROUP_PASSES} passes (the groups of the catalogue settle in a quarter of \
                 them), or a product lies near no element; {errors_above}"
            ),
            Self::Residual {
                orthogonality,
                closure,
            } => write!(
                f,
                "the group made exact misses orthogonality by {orthogonality:.2e} and closure \
                 under products by {closure:.2e} per entry, where both must lie below \
                 {EXACT_GROUP_RESIDUAL:.0e} (which every group of the catalogue made exact meets \
                 by three orders of magnitude): the matrices lie too far from one group, or the \
                 tolerance takes distinct operations for one; give the matrices to more digits, \
                 or a tolerance under which distinct operations stay apart"
            ),
            Self::FarFrom { index, deviation } => write!(
                f,
                "operation {index} (counted from 0) is {deviation:.2e} per entry away from the \
                 nearest element of its time reversal in the group made exact, the tolerance or \
                 more; {errors_above}"
            ),
        }
    }
}

/// Why the operations of a group do not fit a conventional cell of its lattice.
// The conventional cells: ITA 2016 Table 2.1.1.1, p. 143.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConventionalDefect {
    /// A translation besides the integer ones that is no centring translation of a group with this
    /// point group.
    // The element (I, t) that the changes carrying the linear parts carry onto no centring
    // translation. Each such change misses a first translation, in the order of the elements; the
    // one given is the latest of these.
    Translation {
        /// Its place among the elements of the group modulo the integer translations
        /// ([`AffineGroup::reduced_operations`](crate::AffineGroup::reduced_operations)), counted
        /// from 0.
        index: usize,
    },
    /// The matrices of the operations: they are those of no conventional setting, as a reflection
    /// of the plane that exchanges a and b.
    LinearParts,
}

impl fmt::Display for ConventionalDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Translation { index } => write!(
                f,
                "each change of basis tried that carries the linear parts misses a translation \
                 beyond the lattice, one that it carries onto no centring translation of a group \
                 of the point group; the latest of these first misses is that of element {index} \
                 (counted from 0)"
            ),
            Self::LinearParts => f.write_str(
                "no change of basis tried carries the linear parts of a group of the point group \
                 onto them (as in the plane a reflection that interchanges the two basis vectors)",
            ),
        }
    }
}

/// Why a list of operations is not a group. An index is a position in the list, counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GroupDefect {
    /// The identity is not in the list.
    IdentityMissing,
    /// Two entries are the same operation, for a group with translations up to a translation of its
    /// lattice.
    Duplicate {
        /// The first of the two.
        first: usize,
        /// The second of the two.
        second: usize,
    },
    /// The product of two entries is not in the list.
    ProductMissing {
        /// The entry applied second.
        left: usize,
        /// The entry applied first.
        right: usize,
    },
}

/// The operation of an error, a place of `&'static str` borrowed as `error` is: the match names
/// every variant, so that a variant cannot be added without its operation.
macro_rules! operation_of {
    ($error:expr) => {
        match $error {
            Error::Overflow { operation }
            | Error::Singular { operation }
            | Error::NotFinite { operation }
            | Error::OutOfRange { operation }
            | Error::ZeroVector { operation }
            | Error::InvalidInput { operation, .. }
            | Error::NotUnimodular { operation, .. }
            | Error::NotRational { operation, .. }
            | Error::NotInteger { operation, .. }
            | Error::NotChangeOfBasis { operation }
            | Error::NotWrittenFraction { operation, .. }
            | Error::NotWrittenTranslation { operation, .. }
            | Error::InvalidTolerance { operation, .. }
            | Error::DivisionByZero { operation }
            | Error::Parse { operation, .. }
            | Error::NotGroup { operation, .. }
            | Error::OrderExceeded { operation, .. }
            | Error::MetricNotKept { operation, .. }
            | Error::SymmetryElementsExceeded { operation, .. }
            | Error::Ambiguous { operation, .. }
            | Error::UnknownSetting { operation, .. }
            | Error::NotOrthogonal { operation, .. }
            | Error::NotCrystallographic { operation, .. }
            | Error::NotCrystallographicOrder { operation, .. }
            | Error::NoGroupWithin { operation, .. }
            | Error::ToleranceBelowDeviation { operation, .. }
            | Error::NotConventional { operation, .. }
            | Error::NotClosed { operation, .. }
            | Error::FormUnresolved { operation, .. }
            | Error::NotIntrinsicallySymmetric { operation, .. } => operation,
        }
    };
}

impl Error {
    /// The method that was called and refused the value, as its path, with which the text begins.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    ///
    /// let error = "4/mmmm".parse::<CrystalClass>().unwrap_err();
    /// assert_eq!(error.operation(), "CrystalClass::from_str");
    /// assert!(error.to_string().starts_with("CrystalClass::from_str: "));
    /// ```
    #[must_use]
    pub fn operation(&self) -> &'static str {
        operation_of!(self)
    }

    /// The same error with another name of the operation, also at the beginning of its text: for a
    /// function of yours that gives the error on as its own.
    ///
    /// ```
    /// use symcrys::Rational;
    ///
    /// let error = "1/0".parse::<Rational>().unwrap_err().with_operation("read_fraction");
    /// assert_eq!(error.operation(), "read_fraction");
    /// assert_eq!(
    ///     error.to_string(),
    ///     "read_fraction: a divisor or a denominator is zero: pass one that is not zero"
    /// );
    /// ```
    #[must_use]
    pub fn with_operation(mut self, operation: &'static str) -> Self {
        *operation_of!(&mut self) = operation;
        self
    }
}

/// `what` followed by the names it may be, each written by its `Display`: `a unique axis: a, b
/// or c`; `what` alone where there are none.
pub(crate) fn one_of<T: fmt::Display>(what: &str, names: impl IntoIterator<Item = T>) -> String {
    let names: Vec<String> = names.into_iter().map(|name| name.to_string()).collect();
    match &names[..] {
        [] => what.to_string(),
        [one] => format!("{what}: {one}"),
        [rest @ .., last] => format!("{what}: {} or {last}", rest.join(", ")),
    }
}

/// The result of `body`, run by the public method `operation`: an error that leaves it names
/// that method, whatever it calls inside, so that a caller reads the method it called.
pub(crate) fn named<T>(operation: &'static str, body: impl FnOnce() -> Result<T>) -> Result<T> {
    body().map_err(|e| e.with_operation(operation))
}

/// Why a number is no fraction written to rounding, after the number.
pub(crate) fn not_written_fraction_reason() -> String {
    format!(
        "is no fraction written to rounding, within {WRITTEN_FRACTION_EPSILON:.0e} of a fraction \
         with a denominator of at most {WRITTEN_FRACTION_DENOMINATOR} (1/4 written as 0.25, 1/3 \
         to ten digits as 0.3333333333)"
    )
}

/// Why a third or a sixth rounded to two or three places, or `decimal` itself, is not read, after
/// the number.
pub(crate) fn rounded_sixth_reason(sixth: Rational, decimal: Rational) -> String {
    format!("may be {sixth}, rounded, or {decimal}")
}

/// Why a number is no component of the translation part of an operation, after the number.
pub(crate) fn not_written_translation_reason() -> String {
    format!(
        "is no multiple of 1/{WRITTEN_TRANSLATION_DENOMINATOR}, neither exactly (0.5, 0.125) nor \
         rounded to {WRITTEN_TRANSLATION_PLACES} decimals or more (0.333 for 1/3)"
    )
}

/// The text a caller gave, in double quotes. Escaped is what `Debug` escapes (a quote, a backslash,
/// a control character, a character without width), but for `'` and a mark of U+0300 to U+036F
/// after another character (the overline of `6̅`), which stay as given. The escapes are those of
/// Python and JavaScript, `\n`, `\x1b`, `\u200b`; beyond U+FFFF, where the two differ, that of
/// JavaScript.
fn quoted(input: &str) -> String {
    let mut text = String::from('"');
    for c in input.chars() {
        let is_mark = ('\u{300}'..='\u{36f}').contains(&c) && text.len() > 1;
        let escaped = c.escape_debug();
        if is_mark || c == '\'' || escaped.len() == 1 {
            text.push(c);
        } else if escaped.len() == 2 && c != '\0' {
            text.extend(escaped);
        } else {
            let code = u32::from(c);
            let (prefix, digits, suffix) = match code {
                0..=0xff => ("\\x", 2, ""),
                0x100..=0xffff => ("\\u", 4, ""),
                _ => ("\\u{", 1, "}"),
            };
            text.extend([prefix, &format!("{code:0digits$x}"), suffix]);
        }
    }
    text.push('"');
    text
}

impl fmt::Display for Error {
    // One sentence per variant: the match grows with the variants.
    #[allow(clippy::too_many_lines)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.operation())?;
        match self {
            Self::Overflow { .. } => f.write_str(
                "an exact value, the result or one on the way to it, has an integer, \
                 numerator or denominator of magnitude 2⁶³ or more, beyond the numbers that \
                 symcrys holds: pass input whose exact result fits",
            ),
            Self::Singular { .. } => write!(
                f,
                "the matrix has no inverse of the kind needed: its determinant is 0, \
                 or, for an inverse of integers, not 1 or -1, or, for a basis, its volume (in the \
                 plane its area) is at most {FLAT_CELL_RATIO:.0e} of the product of its edge \
                 lengths, the volume of the rectangular cell with those edges, which no cell of a \
                 crystal comes near; pass a matrix with such an inverse"
            ),
            Self::NotFinite { .. } => f.write_str(
                "a number of the input is not finite (infinite or NaN): pass finite \
                 numbers",
            ),
            Self::OutOfRange { .. } => f.write_str(
                "the result lies beyond the range of binary64 floating-point \
                 numbers: its magnitude is above the largest finite one, about 1.8·10³⁰⁸, or it is \
                 not zero and rounds to zero; pass input whose result lies in that range",
            ),
            Self::ZeroVector { .. } => f.write_str(
                "the zero vector is given where a direction is needed: pass a vector \
                 that is not zero",
            ),
            Self::InvalidInput { reason, .. } => f.write_str(reason),
            Self::NotUnimodular { determinant, .. } => write!(
                f,
                "the linear part of an operation in a lattice basis is an integer matrix of \
                 determinant 1 or -1, which maps the lattice onto itself; this one has the \
                 determinant {determinant}: pass a matrix of determinant 1 or -1"
            ),
            Self::NotRational {
                entry,
                tolerance,
                largest_denominator,
                ..
            } => match written_fraction(*entry) {
                WrittenFraction::RoundedSixth { sixth, decimal } => write!(
                    f,
                    "the entry {entry:?} of P {}, and {sixth} does not lie within the tolerance \
                     {tolerance:?} of it: pass the one that is meant as a fraction, or {sixth} to \
                     nine decimals or more",
                    rounded_sixth_reason(sixth, decimal)
                ),
                WrittenFraction::Fraction(_) | WrittenFraction::Other => write!(
                    f,
                    "the entry {entry:?} of P lies within the tolerance \
                     {tolerance:?} of no fraction with a denominator of at most \
                     {largest_denominator}, the largest q with q³ · tolerance ≤ 1 (at most 2⁶²), \
                     beyond which a number that is no fraction would lie within the tolerance of \
                     one with a chance proportional to tolerance^(1/3): the matrix P of a change \
                     of coordinates has fractions as entries; pass them written to rounding or as \
                     fractions"
                ),
            },
            Self::NotInteger {
                row, column, entry, ..
            } => write!(
                f,
                "the entry {entry} in row {row} and column {column} (counted from 0) is not an \
                 integer: only a matrix of integers converts to one"
            ),
            Self::NotChangeOfBasis { .. } => f.write_str(
                "a point operation acts about the origin and is changed by a change of basis \
                 only: this change of coordinates has a shift of origin, which would give the \
                 operation a translation part, of a group with translations; pass the change of \
                 basis alone",
            ),
            Self::NotWrittenFraction {
                component, value, ..
            } => {
                write!(
                    f,
                    "component {component} (counted from 0, {value:?}) of the origin shift "
                )?;
                match written_fraction(*value) {
                    WrittenFraction::RoundedSixth { sixth, decimal } => write!(
                        f,
                        "{}: pass the one that is meant as a fraction, or {sixth} to nine \
                         decimals or more",
                        rounded_sixth_reason(sixth, decimal)
                    ),
                    WrittenFraction::Fraction(_) | WrittenFraction::Other => write!(
                        f,
                        "{}: a change of coordinates is exact; subtract a shift computed from a \
                         structure from the points",
                        not_written_fraction_reason()
                    ),
                }
            }
            Self::NotWrittenTranslation {
                component, value, ..
            } => write!(
                f,
                "component {component} (counted from 0, {value:?}) of the translation part of the \
                 operation {}: pass any other translation as a fraction, and one computed in single \
                 precision as a double rounded to six decimals",
                not_written_translation_reason()
            ),
            Self::InvalidTolerance {
                value, kind, bound, ..
            } => {
                write!(
                    f,
                    "the tolerance for {kind} must be a finite number above 0 and below {bound}"
                )?;
                if let Some(reason) = crate::tolerances::reason_of_bound(kind) {
                    write!(f, " ({reason})")?;
                }
                write!(f, ", not {value}")
            }
            Self::DivisionByZero { .. } => {
                f.write_str("a divisor or a denominator is zero: pass one that is not zero")
            }
            Self::Parse {
                input, expected, ..
            } => write!(f, "{} is not {expected}", quoted(input)),
            Self::Ambiguous {
                input, candidates, ..
            } => write!(
                f,
                "{} names more than one: {}; give one of them",
                quoted(input),
                candidates.join(", ")
            ),
            Self::NotGroup { group_defect, .. } => write!(
                f,
                "the list is no group: {group_defect}; complete it to the group its operations \
                 generate, with no element twice"
            ),
            Self::OrderExceeded { bound, .. } => write!(
                f,
                "the operations generate more than {bound} elements, the largest order of a \
                 group given by a caller (the icosahedral point groups with time reversal have \
                 240, a space group in its conventional cell at most 192 modulo the lattice): they \
                 generate an infinite group (a rotation of infinite order, a shear), or too many \
                 translations modulo the lattice (one with a large denominator, or, in the basis \
                 of a supercell, those of the smaller cell), or, in floating point, copies of one \
                 operation whose errors exceed the tolerance; pass the operations of a finite \
                 group, those of a space group in the basis of its conventional cell, and, in \
                 floating point, a tolerance above their errors"
            ),
            Self::MetricNotKept {
                index, deviation, ..
            } => write!(
                f,
                "the basis is no cell of the group: operation {index} (counted from 0) changes \
                 its metric by {deviation:.2e} in the largest entry of |RᵀR − 1|, not below the \
                 tolerance; give a basis that meets the restrictions the group puts on its cell \
                 (such as equal edges and angles of 90° or 120°), or, for a measured cell, a \
                 tolerance of six times, in the plane four times, its largest deviation from them \
                 (the relative difference of two edges, or the deviation of an angle in radians); \
                 rhombohedral axes and very oblique cells can need more"
            ),
            Self::SymmetryElementsExceeded { count, bound, .. } => {
                let at_least = if *count == crate::tolerances::LARGEST_EXACT_COUNT {
                    "at least "
                } else {
                    ""
                };
                write!(
                    f,
                    "the box meets {at_least}{count} symmetry elements, more than {bound}, the \
                     most one call lists, so that it takes bounded memory and time: pass a smaller \
                     box"
                )
            }
            Self::UnknownSetting {
                number, count: 1, ..
            } => write!(
                f,
                "setting {number} does not exist: the group has one setting, setting 1"
            ),
            Self::UnknownSetting { number, count, .. } => write!(
                f,
                "setting {number} does not exist: the group has {count} settings, numbered from 1"
            ),
            Self::NotOrthogonal {
                index, deviation, ..
            } => write!(
                f,
                "matrix {index} (counted from 0) is not orthogonal (no rotation, nor a rotation \
                 combined with a reflection): |MᵀM − 1| has an entry of {deviation:.2e}, not \
                 below the tolerance; give the matrix in a Cartesian frame, and a tolerance above \
                 its rounding"
            ),
            Self::NotCrystallographicOrder {
                index, deviation, ..
            } => {
                match index {
                    Some(index) => write!(f, "operation {index} (counted from 0)")?,
                    None => f.write_str("an element that the Cartesian operations generate")?,
                }
                write!(
                    f,
                    " has a rotation part of an order other than 1, 2, 3, 4, 5 and 6: its trace \
                     lies {deviation:.2e} from that of the nearest rotation of such an order, \
                     above the dimension times the tolerance (for an element of the group the \
                     dimension times the distance of near copies, and made exact the dimension \
                     times {EXACT_GROUP_MATCH:.2e}, the most by which two products that stand for \
                     one element of a group made exact differ per entry); a Cartesian group is a \
                     crystallographic point group, or a group with fivefold axes whose operations \
                     all have a rotation part of one of these orders (C5 and the icosahedral \
                     groups, but not C5h and D5h): give operations of such a group"
                )
            }
            Self::NotCrystallographic {
                index, deviation, ..
            } => write!(
                f,
                "operation {index} (counted from 0) is no crystallographic point operation (a \
                 rotation by 360°/n, n = 1, 2, 3, 4 or 6, or its product with a reflection): it \
                 lies {deviation:.2e} from one, in its trace from the nearest trace of one or in \
                 its entries from the one it reads as, not below the dimension times the \
                 tolerance (a trace sums one entry per dimension); for an operation of a group \
                 this is measured on its counterpart in the group made exact, against the \
                 dimension times {EXACT_GROUP_MATCH:.2e}, the most by which two products that \
                 stand for one element of a group made exact differ per entry; give operations of \
                 a crystallographic group, and for a single operation a tolerance above its \
                 rounding"
            ),
            Self::ToleranceBelowDeviation {
                tolerance,
                operator_deviation,
                ..
            } => write!(
                f,
                "the tolerance for directions, {tolerance:?}, is below {operator_deviation:?}: \
                 made exact, the operations move a unit vector by up to that much from where the \
                 operations given move it, so that within a smaller tolerance they do not decide \
                 whether a direction lies on a symmetry element; pass a tolerance of \
                 {operator_deviation:?} or more, or give the operations to more digits"
            ),
            Self::NotConventional {
                conventional_defect,
                ..
            } => write!(
                f,
                "the operations are in a basis of their lattice that no change of basis tried \
                 reaches from a conventional cell, so that no group of the catalogue is found: \
                 {conventional_defect}; pass them in the basis of a conventional cell"
            ),
            Self::NoGroupWithin {
                tolerance_defect, ..
            } => write!(
                f,
                "the Cartesian operations do not become an exact group within the tolerance: \
                 {tolerance_defect}"
            ),
            Self::FormUnresolved {
                dimension, pivots, ..
            } => write!(
                f,
                "the tensor form is not resolved: the invariant tensors have the dimension \
                 {dimension}, but the number of components independent beyond the deviation of \
                 the operations from the group made exact is {pivots}; give the operations to \
                 more digits, or, for a group tilted by a small angle against a setting, take \
                 the form in the frame of the setting and turn its tensors into the frame of the \
                 operations"
            ),
            Self::NotIntrinsicallySymmetric {
                component,
                partner,
                deviation,
                ..
            } => write!(
                f,
                "components {component} and {partner} of the tensor (flat indices counted from 0, \
                 the first tensor index the slowest), equal up to sign under the intrinsic symmetry \
                 of its specification, differ by {deviation:.2e} of its largest component, not \
                 below the tolerance: pass a tensor with that intrinsic symmetry, or a specification \
                 without it"
            ),
            Self::NotClosed {
                left,
                right,
                product,
                deviation,
                ..
            } => {
                write!(
                    f,
                    "the operations a tolerance keeps form no group: the product of operations \
                     {left} and {right} (counted from 0) is operation {product}, which distorts the \
                     cell by {deviation:.2e}, beyond the tolerance, while they do not; pass a \
                     tolerance below the distortion of operation {left} or {right}"
                )?;
                // Every tolerance of a metric is below its bound.
                if *deviation < MetricTensors::BOUND {
                    write!(f, ", or one above that of operation {product}")
                } else {
                    write!(
                        f,
                        "; no tolerance, being below 1, keeps operation {product}"
                    )
                }
            }
        }
    }
}

impl fmt::Display for GroupDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IdentityMissing => f.write_str("the identity is not in the list"),
            Self::Duplicate { first, second } => write!(
                f,
                "entries {first} and {second} (counted from 0) are one operation (modulo the \
                 translations of the lattice)"
            ),
            Self::ProductMissing { left, right } => write!(
                f,
                "the product of entries {left} and {right} (counted from 0), entry {right} \
                 applied first, is not in the list"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    mod items_of_rust;

    /// Each variant with its full text.
    // One entry per variant: the list grows with the variants.
    #[allow(clippy::too_many_lines)]
    fn texts() -> Vec<(Error, &'static str)> {
        vec![
            (
                Error::Overflow {
                    operation: "Rational::checked_add",
                },
                "Rational::checked_add: an exact value, the result or one on the way to it, has an \
                 integer, numerator or denominator of magnitude 2⁶³ or more, beyond the numbers that \
                 symcrys holds: pass input whose exact result fits",
            ),
            (
                Error::Singular {
                    operation: "Matrix::inverse",
                },
                "Matrix::inverse: the matrix has no inverse of the kind needed: its determinant is \
                 0, or, for an inverse of integers, not 1 or -1, or, for a basis, its volume (in \
                 the plane its area) is at most 1e-6 of the product of its edge lengths, the \
                 volume of the rectangular cell with those edges, which no cell of a crystal comes \
                 near; pass a matrix with such an inverse",
            ),
            (
                Error::NotFinite {
                    operation: "LatticeBasis::new",
                },
                "LatticeBasis::new: a number of the input is not finite (infinite or NaN): pass \
                 finite numbers",
            ),
            (
                Error::OutOfRange {
                    operation: "LatticeBasis::metric",
                },
                "LatticeBasis::metric: the result lies beyond the range of binary64 floating-point \
                 numbers: its magnitude is above the largest finite one, about 1.8·10³⁰⁸, or it is \
                 not zero and rounds to zero; pass input whose result lies in that range",
            ),
            (
                Error::ZeroVector {
                    operation: "Hkl::zone_axis",
                },
                "Hkl::zone_axis: the zero vector is given where a direction is needed: pass a \
                 vector that is not zero",
            ),
            (
                Error::InvalidInput {
                    operation: "CellChoice::try_from",
                    reason: "the number is no cell choice: pass 1, 2 or 3",
                },
                "CellChoice::try_from: the number is no cell choice: pass 1, 2 or 3",
            ),
            (
                Error::NotUnimodular {
                    operation: "SymOp::new",
                    determinant: "2".into(),
                },
                "SymOp::new: the linear part of an operation in a lattice basis is an integer \
                 matrix of determinant 1 or -1, which maps the lattice onto itself; this one has \
                 the determinant 2: pass a matrix of determinant 1 or -1",
            ),
            (
                Error::NotRational {
                    operation: "CoordinateChange::read",
                    entry: 0.7363,
                    tolerance: 1e-5,
                    largest_denominator: 46,
                },
                "CoordinateChange::read: the entry 0.7363 of P lies within the tolerance 1e-5 of \
                 no fraction with a denominator of at most 46, the largest q with q³ · tolerance ≤ \
                 1 (at most 2⁶²), beyond which a number that is no fraction would lie within the \
                 tolerance of one with a chance proportional to tolerance^(1/3): the matrix P of a \
                 change of coordinates has fractions as entries; pass them written to rounding or \
                 as fractions",
            ),
            (
                Error::NotInteger {
                    operation: "Matrix::to_integer",
                    row: 1,
                    column: 2,
                    entry: Rational::new(1, 2).unwrap(),
                },
                "Matrix::to_integer: the entry 1/2 in row 1 and column 2 (counted from 0) is not \
                 an integer: only a matrix of integers converts to one",
            ),
            (
                Error::NotChangeOfBasis {
                    operation: "PointOp::transformed",
                },
                "PointOp::transformed: a point operation acts about the origin and is changed by a \
                 change of basis only: this change of coordinates has a shift of origin, which \
                 would give the operation a translation part, of a group with translations; pass \
                 the change of basis alone",
            ),
            (
                Error::NotWrittenFraction {
                    operation: "CoordinateChange::read",
                    component: 1,
                    value: 0.414,
                },
                "CoordinateChange::read: component 1 (counted from 0, 0.414) of the origin shift \
                 is no fraction written to rounding, within 1e-9 of a fraction with a denominator \
                 of at most 1000 (1/4 written as 0.25, 1/3 to ten digits as 0.3333333333): a \
                 change of coordinates is exact; subtract a shift computed from a structure from \
                 the points",
            ),
            (
                Error::NotWrittenFraction {
                    operation: "CoordinateChange::read",
                    component: 0,
                    value: -0.667,
                },
                "CoordinateChange::read: component 0 (counted from 0, -0.667) of the origin shift \
                 may be -2/3, rounded, or -667/1000: pass the one that is meant as a fraction, or \
                 -2/3 to nine decimals or more",
            ),
            (
                Error::NotRational {
                    operation: "CoordinateChange::read",
                    entry: 0.17,
                    tolerance: 1e-5,
                    largest_denominator: 46,
                },
                "CoordinateChange::read: the entry 0.17 of P may be 1/6, rounded, or 17/100, and \
                 1/6 does not lie within the tolerance 1e-5 of it: pass the one that is meant as a \
                 fraction, or 1/6 to nine decimals or more",
            ),
            (
                Error::NotWrittenTranslation {
                    operation: "AffineOp::read",
                    component: 2,
                    value: 0.337,
                },
                "AffineOp::read: component 2 (counted from 0, 0.337) of the translation part of \
                 the operation is no multiple of 1/24, neither exactly (0.5, 0.125) nor rounded to \
                 3 decimals or more (0.333 for 1/3): pass any other translation as a fraction, and \
                 one computed in single precision as a double rounded to six decimals",
            ),
            (
                Error::InvalidTolerance {
                    operation: "Tolerance::new",
                    value: -1.0,
                    kind: "points",
                    bound: 0.5,
                },
                "Tolerance::new: the tolerance for points must be a finite number above 0 and \
                 below 0.5 (two points modulo the lattice are at most 1/2 apart per coordinate, \
                 the largest distance the metric measures), not -1",
            ),
            (
                Error::DivisionByZero {
                    operation: "Rational::checked_div",
                },
                "Rational::checked_div: a divisor or a denominator is zero: pass one that is not \
                 zero",
            ),
            (
                Error::Parse {
                    operation: "Rational::from_str",
                    input: "1/x".into(),
                    expected: "a fraction n/d of integers".into(),
                },
                "Rational::from_str: \"1/x\" is not a fraction n/d of integers",
            ),
            (
                Error::NotGroup {
                    operation: "SiteSymmetry::point_group",
                    group_defect: GroupDefect::IdentityMissing,
                },
                "SiteSymmetry::point_group: the list is no group: the identity is not in the list; \
                 complete it to the group its operations generate, with no element twice",
            ),
            (
                Error::NotGroup {
                    operation: "SiteSymmetry::point_group",
                    group_defect: GroupDefect::Duplicate {
                        first: 1,
                        second: 3,
                    },
                },
                "SiteSymmetry::point_group: the list is no group: entries 1 and 3 (counted from 0) \
                 are one operation (modulo the translations of the lattice); complete it to the \
                 group its operations generate, with no element twice",
            ),
            (
                Error::NotGroup {
                    operation: "SiteSymmetry::point_group",
                    group_defect: GroupDefect::ProductMissing { left: 2, right: 5 },
                },
                "SiteSymmetry::point_group: the list is no group: the product of entries 2 and 5 \
                 (counted from 0), entry 5 applied first, is not in the list; complete it to the \
                 group its operations generate, with no element twice",
            ),
            (
                Error::OrderExceeded {
                    operation: "AffineGroup::new",
                    bound: 240,
                },
                "AffineGroup::new: the operations generate more than 240 elements, the largest \
                 order of a group given by a caller (the icosahedral point groups with time \
                 reversal have 240, a space group in its conventional cell at most 192 modulo the \
                 lattice): they generate an infinite group (a rotation of infinite order, a \
                 shear), or too many translations modulo the lattice (one with a large \
                 denominator, or, in the basis of a supercell, those of the smaller cell), or, in \
                 floating point, copies of one operation whose errors exceed the tolerance; pass \
                 the operations of a finite group, those of a space group in the basis of its \
                 conventional cell, and, in floating point, a tolerance above their errors",
            ),
            (
                Error::MetricNotKept {
                    operation: "Setting::wyckoff_distances_with",
                    index: 3,
                    deviation: 0.02,
                },
                "Setting::wyckoff_distances_with: the basis is no cell of the group: operation 3 \
                 (counted from 0) changes its metric by 2.00e-2 in the largest entry of |RᵀR − 1|, \
                 not below the tolerance; give a basis that meets the restrictions the group puts \
                 on its cell (such as equal edges and angles of 90° or 120°), or, for a measured \
                 cell, a tolerance of six times, in the plane four times, its largest deviation \
                 from them (the relative difference of two edges, or the deviation of an angle in \
                 radians); rhombohedral axes and very oblique cells can need more",
            ),
            (
                Error::SymmetryElementsExceeded {
                    operation: "Setting::symmetry_elements_in",
                    count: 4_000_004,
                    bound: 1_000_000,
                },
                "Setting::symmetry_elements_in: the box meets 4000004 symmetry elements, more than \
                 1000000, the most one call lists, so that it takes bounded memory and time: pass \
                 a smaller box",
            ),
            (
                Error::Ambiguous {
                    operation: "CrystalClass::setting_with",
                    input: "2".into(),
                    candidates: vec!["2 setting 1 (1 2 1)".into(), "2 setting 2 (1 1 2)".into()],
                },
                "CrystalClass::setting_with: \"2\" names more than one: 2 setting 1 (1 2 1), 2 \
                 setting 2 (1 1 2); give one of them",
            ),
            (
                Error::UnknownSetting {
                    operation: "CrystalClass::setting",
                    number: 4,
                    count: 3,
                },
                "CrystalClass::setting: setting 4 does not exist: the group has 3 settings, \
                 numbered from 1",
            ),
            (
                Error::UnknownSetting {
                    operation: "CrystalClass::setting",
                    number: 2,
                    count: 1,
                },
                "CrystalClass::setting: setting 2 does not exist: the group has one setting, \
                 setting 1",
            ),
            (
                Error::NotOrthogonal {
                    operation: "CartesianGroup::new",
                    index: 0,
                    deviation: 0.5,
                },
                "CartesianGroup::new: matrix 0 (counted from 0) is not orthogonal (no rotation, \
                 nor a rotation combined with a reflection): |MᵀM − 1| has an entry of 5.00e-1, \
                 not below the tolerance; give the matrix in a Cartesian frame, and a tolerance \
                 above its rounding",
            ),
            (
                Error::NotCrystallographic {
                    operation: "CartesianGroup::describe_operations",
                    index: 2,
                    deviation: 0.125,
                },
                "CartesianGroup::describe_operations: operation 2 (counted from 0) is no \
                 crystallographic point operation (a rotation by 360°/n, n = 1, 2, 3, 4 or 6, or \
                 its product with a reflection): it lies 1.25e-1 from one, in its trace from the \
                 nearest trace of one or in its entries from the one it reads as, not below the \
                 dimension times the tolerance (a trace sums one entry per dimension); for an \
                 operation of a group this is measured on its counterpart in the group made exact, \
                 against the dimension times 1.44e-6, the most by which two products that stand \
                 for one element of a group made exact differ per entry; give operations of a \
                 crystallographic group, and for a single operation a tolerance above its rounding",
            ),
            (
                Error::NotCrystallographicOrder {
                    operation: "CartesianGroup::new",
                    index: Some(1),
                    deviation: 0.25,
                },
                "CartesianGroup::new: operation 1 (counted from 0) has a rotation part of an order \
                 other than 1, 2, 3, 4, 5 and 6: its trace lies 2.50e-1 from that of the nearest \
                 rotation of such an order, above the dimension times the tolerance (for an \
                 element of the group the dimension times the distance of near copies, and made \
                 exact the dimension times 1.44e-6, the most by which two products that stand for \
                 one element of a group made exact differ per entry); a Cartesian group is a \
                 crystallographic point group, or a group with fivefold axes whose operations all \
                 have a rotation part of one of these orders (C5 and the icosahedral groups, but \
                 not C5h and D5h): give operations of such a group",
            ),
            (
                Error::NotCrystallographicOrder {
                    operation: "CartesianGroup::new",
                    index: None,
                    deviation: 0.25,
                },
                "CartesianGroup::new: an element that the Cartesian operations generate has a \
                 rotation part of an order other than 1, 2, 3, 4, 5 and 6: its trace lies 2.50e-1 \
                 from that of the nearest rotation of such an order, above the dimension times the \
                 tolerance (for an element of the group the dimension times the distance of near \
                 copies, and made exact the dimension times 1.44e-6, the most by which two \
                 products that stand for one element of a group made exact differ per entry); a \
                 Cartesian group is a crystallographic point group, or a group with fivefold axes \
                 whose operations all have a rotation part of one of these orders (C5 and the \
                 icosahedral groups, but not C5h and D5h): give operations of such a group",
            ),
            (
                Error::NoGroupWithin {
                    operation: "CartesianGroup::new",
                    tolerance_defect: ToleranceDefect::NearCopies {
                        first: 4,
                        second: 9,
                    },
                },
                "CartesianGroup::new: the Cartesian operations do not become an exact group within \
                 the tolerance: elements 4 and 9 (counted from 0) are one operation with two \
                 errors: in the closure they lie within 10 times the tolerance of each other \
                 (products of operations within the tolerance stay within a few times it), at most \
                 0.236 per entry (half of √2/3, which bounds from below the distance per entry of \
                 two orthogonal matrices of one time reversal in the group), or, made exact, \
                 within the tolerance; pass a tolerance above the errors of the matrices, or, \
                 where the two are distinct operations, a smaller one",
            ),
            (
                Error::NoGroupWithin {
                    operation: "CartesianGroup::new",
                    tolerance_defect: ToleranceDefect::Unsettled,
                },
                "CartesianGroup::new: the Cartesian operations do not become an exact group within \
                 the tolerance: the averaging that makes the group exact does not settle within 50 \
                 passes (the groups of the catalogue settle in a quarter of them), or a product \
                 lies near no element; the errors of the matrices exceed the tolerance: pass a \
                 tolerance above them, or give the matrices to more digits",
            ),
            (
                Error::NoGroupWithin {
                    operation: "CartesianGroup::new",
                    tolerance_defect: ToleranceDefect::Residual {
                        orthogonality: 3e-8,
                        closure: 5e-9,
                    },
                },
                "CartesianGroup::new: the Cartesian operations do not become an exact group within \
                 the tolerance: the group made exact misses orthogonality by 3.00e-8 and closure \
                 under products by 5.00e-9 per entry, where both must lie below 1e-9 (which every \
                 group of the catalogue made exact meets by three orders of magnitude): the \
                 matrices lie too far from one group, or the tolerance takes distinct operations \
                 for one; give the matrices to more digits, or a tolerance under which distinct \
                 operations stay apart",
            ),
            (
                Error::NoGroupWithin {
                    operation: "CartesianGroup::new",
                    tolerance_defect: ToleranceDefect::FarFrom {
                        index: 1,
                        deviation: 0.001,
                    },
                },
                "CartesianGroup::new: the Cartesian operations do not become an exact group within \
                 the tolerance: operation 1 (counted from 0) is 1.00e-3 per entry away from the \
                 nearest element of its time reversal in the group made exact, the tolerance or \
                 more; the errors of the matrices exceed the tolerance: pass a tolerance above \
                 them, or give the matrices to more digits",
            ),
            (
                Error::ToleranceBelowDeviation {
                    operation: "CartesianGroup::site_symmetry",
                    tolerance: 1e-7,
                    operator_deviation: 2e-6,
                },
                "CartesianGroup::site_symmetry: the tolerance for directions, 1e-7, is below 2e-6: \
                 made exact, the operations move a unit vector by up to that much from where the \
                 operations given move it, so that within a smaller tolerance they do not decide \
                 whether a direction lies on a symmetry element; pass a tolerance of 2e-6 or more, \
                 or give the operations to more digits",
            ),
            (
                Error::NotConventional {
                    operation: "AffineGroup::space_group",
                    conventional_defect: ConventionalDefect::Translation { index: 2 },
                },
                "AffineGroup::space_group: the operations are in a basis of their lattice that no \
                 change of basis tried reaches from a conventional cell, so that no group of the \
                 catalogue is found: each change of basis tried that carries the linear parts \
                 misses a translation beyond the lattice, one that it carries onto no centring \
                 translation of a group of the point group; the latest of these first misses is \
                 that of element 2 (counted from 0); pass them in the basis of a conventional cell",
            ),
            (
                Error::NotConventional {
                    operation: "AffineGroup::space_group",
                    conventional_defect: ConventionalDefect::LinearParts,
                },
                "AffineGroup::space_group: the operations are in a basis of their lattice that no \
                 change of basis tried reaches from a conventional cell, so that no group of the \
                 catalogue is found: no change of basis tried carries the linear parts of a group \
                 of the point group onto them (as in the plane a reflection that interchanges the \
                 two basis vectors); pass them in the basis of a conventional cell",
            ),
            (
                Error::FormUnresolved {
                    operation: "CartesianGroup::tensor_form",
                    dimension: 2,
                    pivots: 3,
                },
                "CartesianGroup::tensor_form: the tensor form is not resolved: the invariant \
                 tensors have the dimension 2, but the number of components independent beyond the \
                 deviation of the operations from the group made exact is 3; give the operations \
                 to more digits, or, for a group tilted by a small angle against a setting, \
                 take the form in the frame of the setting and turn its tensors into the frame of \
                 the operations",
            ),
            (
                Error::NotIntrinsicallySymmetric {
                    operation: "Tensor::new",
                    component: 5,
                    partner: 7,
                    deviation: 0.25,
                },
                "Tensor::new: components 5 and 7 of the tensor (flat indices counted from 0, the \
                 first tensor index the slowest), equal up to sign under the intrinsic symmetry of \
                 its specification, differ by 2.50e-1 of its largest component, not below the \
                 tolerance: pass a tensor with that intrinsic symmetry, or a specification without \
                 it",
            ),
            (
                Error::NotClosed {
                    operation: "LatticeBasis::operations_in_bravais_group_with",
                    left: 1,
                    right: 2,
                    product: 6,
                    deviation: 1.2e-5,
                },
                "LatticeBasis::operations_in_bravais_group_with: the operations a tolerance keeps \
                 form no group: the product of operations 1 and 2 (counted from 0) is operation 6, \
                 which distorts the cell by 1.20e-5, beyond the tolerance, while they do not; pass \
                 a tolerance below the distortion of operation 1 or 2, or one above that of operation 6",
            ),
        ]
    }

    #[test]
    fn each_variant_says_what_is_wrong_and_how_to_pass_it() {
        for (error, text) in texts() {
            assert_eq!(error.to_string(), text, "{error:?}");
        }
    }

    /// The variant of an error, by an exhaustive match, so that a new variant cannot be added
    /// without a case of [`texts`].
    fn variant(error: &Error) -> &'static str {
        match error {
            Error::Overflow { .. } => "Overflow",
            Error::Singular { .. } => "Singular",
            Error::NotFinite { .. } => "NotFinite",
            Error::OutOfRange { .. } => "OutOfRange",
            Error::ZeroVector { .. } => "ZeroVector",
            Error::InvalidInput { .. } => "InvalidInput",
            Error::NotUnimodular { .. } => "NotUnimodular",
            Error::NotRational { .. } => "NotRational",
            Error::NotInteger { .. } => "NotInteger",
            Error::NotChangeOfBasis { .. } => "NotChangeOfBasis",
            Error::NotWrittenFraction { .. } => "NotWrittenFraction",
            Error::NotWrittenTranslation { .. } => "NotWrittenTranslation",
            Error::InvalidTolerance { .. } => "InvalidTolerance",
            Error::DivisionByZero { .. } => "DivisionByZero",
            Error::Parse { .. } => "Parse",
            Error::NotGroup {
                group_defect: GroupDefect::IdentityMissing,
                ..
            } => "IdentityMissing",
            Error::NotGroup {
                group_defect: GroupDefect::Duplicate { .. },
                ..
            } => "Duplicate",
            Error::NotGroup {
                group_defect: GroupDefect::ProductMissing { .. },
                ..
            } => "ProductMissing",
            Error::OrderExceeded { .. } => "OrderExceeded",
            Error::MetricNotKept { .. } => "MetricNotKept",
            Error::SymmetryElementsExceeded { .. } => "SymmetryElementsExceeded",
            Error::Ambiguous { .. } => "Ambiguous",
            Error::UnknownSetting { .. } => "UnknownSetting",
            Error::NotOrthogonal { .. } => "NotOrthogonal",
            Error::NotCrystallographic { .. } => "NotCrystallographic",
            Error::NotCrystallographicOrder { .. } => "NotCrystallographicOrder",
            Error::NoGroupWithin {
                tolerance_defect: ToleranceDefect::NearCopies { .. },
                ..
            } => "NearCopies",
            Error::NoGroupWithin {
                tolerance_defect: ToleranceDefect::Unsettled,
                ..
            } => "Unsettled",
            Error::NoGroupWithin {
                tolerance_defect: ToleranceDefect::Residual { .. },
                ..
            } => "Residual",
            Error::NoGroupWithin {
                tolerance_defect: ToleranceDefect::FarFrom { .. },
                ..
            } => "FarFrom",
            Error::ToleranceBelowDeviation { .. } => "ToleranceBelowDeviation",
            Error::NotConventional {
                conventional_defect: ConventionalDefect::Translation { .. },
                ..
            } => "Translation",
            Error::NotConventional {
                conventional_defect: ConventionalDefect::LinearParts,
                ..
            } => "LinearParts",
            Error::FormUnresolved { .. } => "FormUnresolved",
            Error::NotIntrinsicallySymmetric { .. } => "NotIntrinsicallySymmetric",
            Error::NotClosed { .. } => "NotClosed",
        }
    }

    /// The text of an error without the operation it names and without the input it quotes:
    /// what it says in its own words.
    fn own_words(error: &Error) -> String {
        let text = error.to_string();
        let text = text
            .strip_prefix(&format!("{}: ", error.operation()))
            .expect("the text begins with its operation")
            .to_string();
        match error {
            Error::Parse { input, .. } | Error::Ambiguous { input, .. } => {
                text.replacen(&quoted(input), "", 1)
            }
            _ => text,
        }
    }

    #[test]
    fn a_text_a_caller_gave_is_quoted_as_it_was_given() {
        for (input, text) in [
            ("6\u{305}", "\"6\u{305}\""),
            ("m'", "\"m'\""),
            ("∞/mm·₂", "\"∞/mm·₂\""),
            ("a\"b\\c\n", r#""a\"b\\c\n""#),
            ("", r#""""#),
            ("2/m\u{200b}", r#""2/m\u200b""#),
            ("\u{feff}m\u{a0}m", r#""\ufeffm\xa0m""#),
            ("\u{0}\u{1b}[31m", r#""\x00\x1b[31m""#),
            ("\u{0}1", r#""\x001""#),
            ("\u{305}6", r#""\u03056""#),
            ("\u{e0001}", r#""\u{e0001}""#),
        ] {
            assert_eq!(quoted(input), text);
        }
    }

    #[test]
    fn no_text_of_a_variant_names_an_item_of_rust() {
        for (error, _) in texts() {
            let items = items_of_rust::items_of_rust(&own_words(&error));
            assert!(items.is_empty(), "{error:?}: {items:?}");
        }
    }

    #[test]
    fn a_refused_tolerance_of_every_kind_says_why_its_bound_holds() {
        use crate::tolerances::{
            Components, Directions, MetricTensors, Operations, Points, Tolerance,
        };
        for refused in [
            Tolerance::<Operations>::new(0.0).err(),
            Tolerance::<Directions>::new(0.0).err(),
            Tolerance::<Points>::new(0.0).err(),
            Tolerance::<MetricTensors>::new(0.0).err(),
            Tolerance::<Components>::new(0.0).err(),
        ] {
            let error = refused.expect("0 is refused");
            let Error::InvalidTolerance { kind, .. } = error else {
                panic!("not a refused tolerance: {error:?}");
            };
            let reason = crate::tolerances::reason_of_bound(kind).expect("a kind of the crate");
            assert!(error.to_string().contains(reason), "{error}");
            let items = items_of_rust::items_of_rust(&own_words(&error));
            assert!(items.is_empty(), "{error}: {items:?}");
        }
        let unknown = Error::InvalidTolerance {
            operation: "Tolerance::new",
            value: 2.0,
            kind: "angles",
            bound: 1.0,
        };
        assert_eq!(
            unknown.to_string(),
            "Tolerance::new: the tolerance for angles must be a finite number above 0 and below 1, \
             not 2"
        );
    }

    #[test]
    fn every_variant_and_defect_has_a_case_of_its_text() {
        let covered: std::collections::BTreeSet<_> =
            texts().iter().map(|(error, _)| variant(error)).collect();
        assert_eq!(covered.len(), 36, "{covered:?}");
    }

    #[test]
    fn a_count_of_symmetry_elements_at_the_largest_exact_count_is_at_least_it() {
        assert_eq!(
            Error::SymmetryElementsExceeded {
                operation: "Setting::symmetry_elements_in",
                count: crate::tolerances::LARGEST_EXACT_COUNT,
                bound: 1_000_000
            }
            .to_string(),
            "Setting::symmetry_elements_in: the box meets at least 9007199254740991 symmetry \
             elements, \
             more than 1000000, the most one call lists, so that it takes bounded memory and time: \
             pass a smaller box"
        );
    }
}

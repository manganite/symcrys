//! The property tensors (`crates/MAPPING.md`, "Tensors"): the specifications `TensorSpec` and
//! `MagneticTensorSpec`, values of the crate's fields; `TensorForm`, the form of a tensor under a
//! group, a result that only the crate makes; `Tensor`, which the crate checks within a tolerance
//! when it is made; and `OrthogonalMatrix`, the checked input of its rotation (rule Q). The
//! enumerations of the tensors are members of the layer (`crate::vocabulary`). Every answer is
//! the crate's.

use std::borrow::Cow;

use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    Components, Magnetic, MagneticTensorSpec as CrateMagneticSpec, Matrix, NonMagnetic, Operations,
    OrthogonalMatrix as CrateOrthogonal, Tensor as CrateTensor, TensorForm as CrateForm,
    TensorSpec as CrateSpec, Tolerance, Voigt, VoigtFactor,
};

use crate::boundary::{
    GivenAs, Keyword, MatrixInput, Of, Place, RealArray, Refusal, Result, Takes, VectorInput,
    array, by_dimension, count, dimension, instance, matrix_result, not_asked_of, object,
    other_dimension, real_array, reduced, sequence_of, tolerance_of,
};
use crate::dimensions::{Pick, dimensional, with_dimension};
use crate::sites::equal_or_not;
use crate::vocabulary::Member;

/// The specification of a property tensor: its rank, its kind (polar or axial) and its intrinsic
/// symmetry, which the crate checks to apply at the rank. A value, compared and hashed by its
/// fields. The crate's ``TensorSpec``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.TensorSpec.html>.
///
/// The constructor gives the specification of the rank `rank`, a member of `TensorRank`, the kind
/// `kind`, a member of `TensorKind`, and the intrinsic symmetry `intrinsic_symmetry`, a member of
/// `IntrinsicSymmetry`.
///
/// Raises `InvalidInputError` for an intrinsic symmetry that does not apply at the rank, and
/// `TypeError` for a field that is no member of its class.
///
/// >>> spec = TensorSpec(TensorRank.Three, TensorKind.Polar, IntrinsicSymmetry.SymmetricLastPair)
/// >>> spec == TensorProperty.Piezoelectric.spec()
/// True
/// >>> spec.rank(), spec.kind()
/// (<TensorRank.Three: 'Three'>, <TensorKind.Polar: 'polar'>)
/// >>> TensorSpec(TensorRank.Two, TensorKind.Axial, IntrinsicSymmetry.General).kind()
/// <TensorKind.Axial: 'axial'>
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct TensorSpec(pub(crate) CrateSpec);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl TensorSpec {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(
        rank: &Bound<'_, PyAny>,
        kind: &Bound<'_, PyAny>,
        intrinsic_symmetry: &Bound<'_, PyAny>,
    ) -> Result<Self> {
        const OPERATION: &str = "TensorSpec";
        let spec = CrateSpec::new(
            Member::from_py(rank, Place::argument(OPERATION, "rank"))?,
            Member::from_py(kind, Place::argument(OPERATION, "kind"))?,
            Member::from_py(
                intrinsic_symmetry,
                Place::argument(OPERATION, "intrinsic_symmetry"),
            )?,
        )
        .of(OPERATION)?;
        Ok(Self(spec))
    }

    /// The rank, a member of `TensorRank`.
    ///
    /// >>> TensorProperty.Gyrotropic.spec().rank()
    /// <TensorRank.Two: 'Two'>
    fn rank<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.rank().object(py)
    }

    /// The kind, polar or axial, a member of `TensorKind`: an axial tensor changes sign under an
    /// improper operation (ITC Vol. D § 1.1.4.5.3.3, p. 14).
    ///
    /// >>> TensorProperty.Ferroaxial.spec().kind()
    /// <TensorKind.Axial: 'axial'>
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.kind().object(py)
    }

    /// The intrinsic symmetry, a member of `IntrinsicSymmetry`.
    ///
    /// >>> TensorProperty.Piezoelectric.spec().intrinsic_symmetry()
    /// <IntrinsicSymmetry.SymmetricLastPair: 'symmetric-last-pair'>
    fn intrinsic_symmetry<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.intrinsic_symmetry().object(py)
    }

    /// The fields, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "TensorSpec({}, {}, {})",
            self.rank(py)?.repr()?,
            self.kind(py)?.repr()?,
            self.intrinsic_symmetry(py)?.repr()?
        ))
    }

    /// The class and the fields, which its constructor takes, by which `pickle` and `copy` make
    /// the specification again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        reduced(
            &slf.get_type(),
            vec![this.rank(py)?, this.kind(py)?, this.intrinsic_symmetry(py)?],
            &[],
        )
    }
}

impl TensorSpec {
    /// The object of a specification of a result.
    pub(crate) fn result(py: Python<'_>, spec: CrateSpec) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(spec))?.into_any())
    }

    /// The specification that a caller passes at `place`: a `TensorSpec`, else a `TypeError`.
    pub(crate) fn given(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<CrateSpec> {
        Ok(instance::<Self>(value, place, "TensorSpec")?.get().0)
    }
}

/// The specification of a property tensor of a magnetic point group: a `TensorSpec` and its
/// time parity, odd for a tensor that changes sign under an operation with time reversal. A
/// value, compared and hashed by its fields. The crate's
/// ``MagneticTensorSpec``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.MagneticTensorSpec.html>.
///
/// The constructor gives the specification `spec`, a `TensorSpec`, with the time parity
/// `time_parity`, a member of `TimeParity`; of `spec` alone, the time-even specification of `spec`,
/// the crate's conversion of a `TensorSpec`.
///
/// Raises `TypeError` for a specification that is no `TensorSpec` or a time parity that is no
/// member of `TimeParity`, ``None`` included.
///
/// >>> spec = MagneticTensorSpec(TensorProperty.Ferroaxial.spec(), TimeParity.Odd)
/// >>> spec == MagneticTensorProperty.Ferromagnetic.spec()
/// True
/// >>> MagneticTensorSpec(TensorProperty.Pyroelectric.spec()).time_parity()
/// <TimeParity.Even: 'even'>
/// >>> MagneticTensorSpec(TensorProperty.Pyroelectric.spec(), TimeParity.Odd).time_parity()
/// <TimeParity.Odd: 'odd'>
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct MagneticTensorSpec(pub(crate) CrateMagneticSpec);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl MagneticTensorSpec {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (spec, time_parity = Keyword::default()))]
    fn new(spec: &Bound<'_, PyAny>, time_parity: Keyword<'_>) -> Result<Self> {
        const OPERATION: &str = "MagneticTensorSpec";
        let spec = TensorSpec::given(spec, Place::argument(OPERATION, "spec"))?;
        Ok(Self(match time_parity.0 {
            Some(t) => CrateMagneticSpec::new(
                spec,
                Member::from_py(&t, Place::argument(OPERATION, "time_parity"))?,
            ),
            None => CrateMagneticSpec::from(spec),
        }))
    }

    /// The specification of the tensor, a `TensorSpec`.
    ///
    /// >>> MagneticTensorProperty.Piezomagnetic.spec().spec() == TensorProperty.Piezoelectric.spec()
    /// False
    fn spec<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        TensorSpec::result(py, self.0.spec())
    }

    /// The time parity, a member of `TimeParity`: odd for a tensor that changes sign under time
    /// reversal.
    ///
    /// >>> MagneticTensorProperty.Magnetoelectric.spec().time_parity()
    /// <TimeParity.Odd: 'odd'>
    fn time_parity<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.time_parity().object(py)
    }

    /// The fields, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "MagneticTensorSpec({}, {})",
            self.spec(py)?.repr()?,
            self.time_parity(py)?.repr()?
        ))
    }

    /// The class and the fields, which its constructor takes, by which `pickle` and `copy` make
    /// the specification again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        reduced(
            &slf.get_type(),
            vec![this.spec(py)?, this.time_parity(py)?],
            &[],
        )
    }
}

impl MagneticTensorSpec {
    /// The object of a magnetic specification of a result.
    pub(crate) fn result(py: Python<'_>, spec: CrateMagneticSpec) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(spec))?.into_any())
    }

    /// The magnetic specification that a caller passes at `place`: a `MagneticTensorSpec`, else a
    /// `TypeError`.
    pub(crate) fn given(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<CrateMagneticSpec> {
        Ok(instance::<Self>(value, place, "MagneticTensorSpec")?
            .get()
            .0)
    }
}

/// The specification of a property tensor that a group of space takes, by the time reversal of
/// its operations: a `TensorSpec` without time reversal, a `MagneticTensorSpec` with it; one of
/// the other kind is a `TypeError` that says which to pass, the one text of `Setting.tensor_form`
/// and `CartesianGroup.tensor_form`.
pub(crate) trait TakesSpec {
    /// The specification of the crate.
    type Spec;

    /// The specification that a caller passes at `place`.
    fn spec_of(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Self::Spec>;
}

impl TakesSpec for NonMagnetic {
    type Spec = CrateSpec;

    fn spec_of(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<CrateSpec> {
        if value.cast::<MagneticTensorSpec>().is_ok() {
            return Err(Refusal::Type(format!(
                "{}: a group without time reversal takes a TensorSpec, without a time parity",
                place.operation
            )));
        }
        TensorSpec::given(value, place)
    }
}

impl TakesSpec for Magnetic {
    type Spec = CrateMagneticSpec;

    fn spec_of(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<CrateMagneticSpec> {
        if value.cast::<TensorSpec>().is_ok() {
            return Err(Refusal::Type(format!(
                "{}: a group with time reversal takes a MagneticTensorSpec, with a time parity: \
                 pass MagneticTensorSpec(spec) for a time-even tensor",
                place.operation
            )));
        }
        MagneticTensorSpec::given(value, place)
    }
}

/// The form of a property tensor under a point group of space: which Cartesian components it may
/// have and how they depend on each other, its 3ⁿ components of the rank n numbered in base 3,
/// the indices x, y, z = 0, 1, 2, the first index the slowest; the allowed tensors as the rows of
/// a basis, one per free parameter, and the relations of the other components. A result that only
/// the crate makes. The
/// crate's ``TensorForm``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.TensorForm.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> form = CrystalClass.SixMm.standard_setting().tensor_form(TensorProperty.Pyroelectric.spec())
/// >>> form.basis(), form.parameters()
/// (array([[0., 0., 1.]]), [[2]])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct TensorForm(Cow<'static, CrateForm>);

/// Rows of numbers of one length as a two-dimensional `NumPy` array, not writeable: one row per
/// row given, of `width` entries.
fn rows_result<'py>(
    py: Python<'py>,
    rows: &[Box<[f64]>],
    width: usize,
) -> Result<Bound<'py, PyAny>> {
    array(
        py,
        rows.iter().flat_map(|r| r.iter().copied()),
        &[rows.len(), width],
    )
}

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl TensorForm {
    /// The rank, a member of `TensorRank`.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.standard_setting().tensor_form(TensorProperty.Piezoelectric.spec()).rank()
    /// <TensorRank.Three: 'Three'>
    fn rank<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.rank().object(py)
    }

    /// The allowed tensors as the span of rows of the 3ⁿ components of the rank n in reduced row
    /// echelon form: one row per parameter, 1 at its own component and 0 at those of the others,
    /// so that every allowed tensor is the sum of the rows times the values of their parameters.
    /// No row where the tensor vanishes.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Four.standard_setting().tensor_form(TensorProperty.Ferroaxial.spec()).basis()
    /// array([[0., 0., 1.]])
    fn basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        rows_result(py, self.0.basis(), self.width())
    }

    /// The parameters, one per row of `basis`, each as the list of the n indices of its component
    /// (``[0, 1, 1]`` for xyy): each the lowest component independent of those before it.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Two22.standard_setting().tensor_form(TensorProperty.Gyrotropic.spec()).parameters()
    /// [[0, 0], [1, 1], [2, 2]]
    fn parameters(&self) -> Vec<Vec<usize>> {
        self.0
            .parameters()
            .iter()
            .map(|p| p.iter().copied().map(usize::from).collect())
            .collect()
    }

    /// The relations, one row r per component c that is no parameter, ascending, with Σ r·t = 0
    /// for every allowed tensor t: the component less its value in the parameters; a row with a
    /// single 1 says that the component vanishes.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.SixMm.standard_setting().tensor_form(TensorProperty.Pyroelectric.spec()).relations()
    /// array([[1., 0., 0.],
    ///        [0., 1., 0.]])
    fn relations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        rows_result(py, self.0.relations(), self.width())
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other.cast::<Self>().ok().map(|o| *self.0 == *o.get().0);
        equal_or_not(other.py(), equal, op)
    }

    /// The value itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The value itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The fields, as the crate holds them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "TensorForm(rank={}, basis={}, parameters={:?}, relations={})",
            self.rank(py)?.repr()?,
            self.basis(py)?.repr()?,
            self.parameters(),
            self.relations(py)?.repr()?
        ))
    }
}

impl TensorForm {
    /// The number of the components, the length of each row of the basis and of the relations, as
    /// the crate gives the rows: a component is a parameter, with its row of the basis, or not,
    /// with its row of the relations, so that the two lists together have a row per component
    /// and one of them is never empty.
    fn width(&self) -> usize {
        self.0
            .basis()
            .iter()
            .chain(self.0.relations())
            .next()
            .expect("a form has a row of its basis or of its relations for each component")
            .len()
    }

    /// The object of a form of the catalogue, static data of the crate.
    pub(crate) fn of_catalogue<'py>(
        py: Python<'py>,
        form: &'static CrateForm,
    ) -> Result<Bound<'py, PyAny>> {
        Ok(Bound::new(py, Self(Cow::Borrowed(form)))?.into_any())
    }

    /// The object of a form that a caller's group keeps, a copy of it.
    pub(crate) fn of_group<'py>(py: Python<'py>, form: &CrateForm) -> Result<Bound<'py, PyAny>> {
        Ok(Bound::new(py, Self(Cow::Owned(form.clone())))?.into_any())
    }
}

dimensional!(
    /// The crate's tensor of the dimension 1, 2 or 3.
    #[derive(Clone, PartialEq)]
    AnyTensor(CrateTensor)
);

dimensional!(
    /// The crate's orthogonal matrix of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq)]
    AnyOrthogonal(CrateOrthogonal)
);

/// A property tensor of the dimension 1, 2 or 3, of a specification: its components, the first
/// index the slowest, checked by the crate when it is made against the intrinsic symmetry of the
/// specification within the tolerance of components; turned into another frame by an
/// `OrthogonalMatrix`, and of space read from and written in Voigt's notation. Prepared once when
/// it is made. The crate's ``Tensor``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.Tensor.html>.
///
/// The constructor gives the tensor of the specification `spec`, a `TensorSpec`, and the components
/// `components`, an array-like of `float` (`int` entries allowed), Nⁿ of them for the rank n in the
/// dimension N, the first index the slowest, their dimension `dimension`, 1, 2 or 3, which the
/// number of components gives but for a tensor of rank 0, of one component in every dimension;
/// checked against the intrinsic symmetry within `tolerance`, a tolerance of components, `EPSILON`
/// where it is not given.
///
/// Raises `NotIntrinsicallySymmetricError` for components without the intrinsic symmetry,
/// `NotFiniteError` for a component that is not finite, `InvalidInputError` for a number of
/// components of another dimension than the one given, `InvalidToleranceError` for a tolerance
/// that cannot hold, `ValueError` for a number of components of no dimension, a tensor of rank
/// 0 without its dimension or a dimension other than 1, 2 and 3, and `TypeError` for a value
/// of another type.
///
/// >>> spec = TensorSpec(TensorRank.Two, TensorKind.Polar, IntrinsicSymmetry.TotallySymmetric)
/// >>> tensor = Tensor(spec, [1.0, 2.0, 2.0, 3.0])
/// >>> tensor.components()
/// [1.0, 2.0, 2.0, 3.0]
/// >>> tensor.rotated(OrthogonalMatrix([[0.0, 1.0], [-1.0, 0.0]])).components()
/// [3.0, -2.0, -2.0, 1.0]
/// >>> Tensor(TensorProperty.Pyroelectric.spec(), [0, 0, 1]).components()
/// [0.0, 0.0, 1.0]
/// >>> Tensor(TensorSpec(TensorRank.Zero, TensorKind.Polar, IntrinsicSymmetry.General), [5.0], dimension=2).components()
/// [5.0]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct Tensor {
    tensor: AnyTensor,
    /// The tolerance the caller gave, of the tensor or of the tensor it was rotated from, which
    /// `pickle` passes again; none for the crate's default.
    tolerance: Option<f64>,
}

/// The tolerance of components that a caller gave, the crate's default where it gave none.
fn components_tolerance(
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<Tolerance<Components>> {
    tolerance.map_or(Ok(Tolerance::default()), |t| {
        Tolerance::try_from(t).of(operation)
    })
}

/// The dimension of a tensor of `count` components of the rank `rank`: the one given at `place`,
/// or the one whose `rank`-th power is the count, which a tensor of rank 0, of one component in
/// every dimension, does not tell (decision 2).
fn tensor_dimension(
    rank: usize,
    count: usize,
    given: Option<&Bound<'_, PyAny>>,
    place: Place<'_>,
) -> Result<usize> {
    let operation = place.operation;
    if let Some(n) = given.filter(|g| !g.is_none()) {
        return dimension(self::count(n, place)?, place, GivenAs::Argument);
    }
    if rank == 0 {
        return Err(Refusal::Value(format!(
            "{operation}: a tensor of rank 0 has one component in every dimension: pass \
             dimension=1, 2 or 3"
        )));
    }
    (1..=3_usize)
        .find(|n| u32::try_from(rank).is_ok_and(|r| n.checked_pow(r) == Some(count)))
        .ok_or_else(|| {
            Refusal::Value(format!(
                "{operation}: a tensor of rank n = {rank} has Nⁿ components in N dimensions, 1, \
                 2ⁿ or 3ⁿ, not {count}: pass all of them, the first index the slowest"
            ))
        })
}

/// The tensor of the dimension `N` of the specification and the components.
fn tensor_made<const N: usize>(
    spec: CrateSpec,
    components: Vec<f64>,
    tolerance: Tolerance<Components>,
    operation: &'static str,
) -> Result<AnyTensor>
where
    CrateTensor<N>: Into<AnyTensor>,
{
    Ok(CrateTensor::<N>::new_with(spec, components, tolerance)
        .of(operation)?
        .into())
}

/// The factors of Voigt's notation that a caller passes at `place`: a sequence of members of
/// `VoigtFactor`.
fn factors_given(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Vec<VoigtFactor>> {
    sequence_of(value, place, "VoigtFactor", VoigtFactor::from_py)
}

/// The array in Voigt's notation that a caller passes at `place`, an array-like of `float` of the
/// shape of a variant: 6 numbers, or a matrix of 3 × 6, 6 × 3 or 6 × 6; another shape is a
/// `ValueError` (decision 9).
fn voigt_given(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Voigt> {
    let operation = place.operation;
    let shape = || {
        Refusal::Value(format!(
            "{operation}: {place} is no array of Voigt's notation, of 6 numbers or of the rows of \
             a matrix of 3 × 6, 6 × 3 or 6 × 6"
        ))
    };
    let fixed = |row: Vec<f64>| -> Option<[f64; 6]> { row.try_into().ok() };
    match real_array(value, place)? {
        RealArray::Vector(v) => v.try_into().map(Voigt::Vector).map_err(|_| shape()),
        RealArray::Rows(m) => match m.len() {
            3 => m
                .into_iter()
                .map(fixed)
                .collect::<Option<Vec<_>>>()
                .and_then(|r| r.try_into().ok())
                .map(Voigt::ThreeBySix)
                .ok_or_else(shape),
            6 if m.iter().all(|r| r.len() == 3) => m
                .into_iter()
                .map(|r| <[f64; 3]>::try_from(r).ok())
                .collect::<Option<Vec<_>>>()
                .and_then(|r| r.try_into().ok())
                .map(Voigt::SixByThree)
                .ok_or_else(shape),
            6 => m
                .into_iter()
                .map(fixed)
                .collect::<Option<Vec<_>>>()
                .and_then(|r| r.try_into().ok())
                .map(Voigt::SixBySix)
                .ok_or_else(shape),
            _ => Err(shape()),
        },
    }
}

/// An array in Voigt's notation as a `NumPy` array of the shape of its variant, not writeable
/// (decision 9).
fn voigt_result<'py>(py: Python<'py>, voigt: &Voigt) -> Result<Bound<'py, PyAny>> {
    match voigt {
        Voigt::Vector(v) => array(py, v.iter().copied(), &[6]),
        Voigt::ThreeBySix(m) => array(py, m.iter().flatten().copied(), &[3, 6]),
        Voigt::SixByThree(m) => array(py, m.iter().flatten().copied(), &[6, 3]),
        Voigt::SixBySix(m) => array(py, m.iter().flatten().copied(), &[6, 6]),
    }
}

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Tensor {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (spec, components, *, dimension = None, tolerance = Keyword::default()))]
    fn new(
        spec: &Bound<'_, PyAny>,
        components: &Bound<'_, PyAny>,
        dimension: Option<&Bound<'_, PyAny>>,
        tolerance: Keyword<'_>,
    ) -> Result<Self> {
        const OPERATION: &str = "Tensor";
        let spec = TensorSpec::given(spec, Place::argument(OPERATION, "spec"))?;
        let components = VectorInput::read(
            components,
            Place::argument(OPERATION, "components"),
            Takes::Real,
        )?
        .values::<f64>()?;
        let n = tensor_dimension(
            spec.rank().number(),
            components.len(),
            dimension,
            Place::argument(OPERATION, "dimension"),
        )?;
        let given = tolerance_of(tolerance, OPERATION)?;
        let t = components_tolerance(given, OPERATION)?;
        Ok(Self {
            tensor: by_dimension!(n, tensor_made(spec, components, t, OPERATION))?,
            tolerance: given,
        })
    }

    /// The tensor of space of the specification `spec`, a `TensorSpec`, whose array in Voigt's
    /// notation `voigt` is, an array-like of `float` of the shape of the specification (6 numbers
    /// of rank 2; 3 × 6 of rank 3 symmetric in its last pair, 6 × 3 in its first; 6 × 6 of rank
    /// 4), each component of a contracted index 4, 5 or 6 divided by its factor in `factors`, a
    /// sequence of `VoigtFactor`, one per contracted pair (ITC Vol. D § 1.1.4.10, pp. 24–27);
    /// checked against the intrinsic symmetry within `tolerance`, a tolerance of components,
    /// `EPSILON` where it is not given.
    ///
    /// Raises `InvalidInputError` for a specification without Voigt's notation, an array of another
    /// shape than its own or another number of factors, `NotFiniteError` for an entry that is not
    /// finite, `OutOfRangeError` for a component that is not zero and underflows to zero,
    /// `NotIntrinsicallySymmetricError` for an array of no tensor of the specification,
    /// `InvalidToleranceError` for a tolerance that cannot hold, `ValueError` for an array of no
    /// shape of the notation, and `TypeError` for a value of another type.
    ///
    /// >>> d = Tensor.read_voigt(TensorProperty.Piezoelectric.spec(), [[0, 0, 0, 1, 0, 0], [0] * 6, [0] * 6], [VoigtFactor.Two])
    /// >>> d.components()[5]
    /// 0.5
    #[staticmethod]
    #[pyo3(signature = (spec, voigt, factors, *, tolerance = Keyword::default()))]
    fn read_voigt(
        spec: &Bound<'_, PyAny>,
        voigt: &Bound<'_, PyAny>,
        factors: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Self> {
        const OPERATION: &str = "Tensor.read_voigt";
        let spec = TensorSpec::given(spec, Place::argument(OPERATION, "spec"))?;
        let voigt = voigt_given(voigt, Place::argument(OPERATION, "voigt"))?;
        let factors = factors_given(factors, Place::argument(OPERATION, "factors"))?;
        let given = tolerance_of(tolerance, OPERATION)?;
        let t = components_tolerance(given, OPERATION)?;
        let tensor = CrateTensor::<3>::read_voigt_with(spec, &voigt, &factors, t).of(OPERATION)?;
        Ok(Self {
            tensor: tensor.into(),
            tolerance: given,
        })
    }

    /// The specification, a `TensorSpec`.
    ///
    /// >>> Tensor(TensorProperty.Pyroelectric.spec(), [0, 0, 1]).spec() == TensorProperty.Pyroelectric.spec()
    /// True
    fn spec<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.tensor, AnyTensor, |t| TensorSpec::result(
            py,
            t.spec()
        ))
    }

    /// The components, the first index the slowest.
    ///
    /// >>> Tensor(TensorProperty.Ferroaxial.spec(), [0.0, 0.0, 2.0]).components()
    /// [0.0, 0.0, 2.0]
    fn components(&self) -> Vec<f64> {
        with_dimension!(&self.tensor, AnyTensor, |t| t.components().to_vec())
    }

    /// The tensor in the frame of the orthogonal matrix `matrix`, an `OrthogonalMatrix` of its
    /// dimension, whose rows are the new axes in the old frame: T'ᵢⱼ… = Rᵢₖ Rⱼₗ … Tₖₗ…, an axial
    /// tensor also multiplied by det R (ITC Vol. D § 1.1.3.2, eq. (1.1.3.2), p. 7; the sign of an
    /// axial tensor, § 1.1.4.5.3.3, p. 14). The result has the intrinsic symmetry of its
    /// specification exactly: the rotated components are projected onto it, each set of components
    /// that the symmetry relates set to their mean, with their signs, and a component that it
    /// forbids to zero, so that `Tensor` accepts them again at every tolerance. It keeps the
    /// tolerance of this tensor.
    ///
    /// Raises `OutOfRangeError` for a component beyond the range of floating point, or one that is
    /// not zero and underflows to zero before the projection, `ValueError` for a matrix of another
    /// dimension, and `TypeError` for a value that is no `OrthogonalMatrix`.
    ///
    /// >>> mirror = OrthogonalMatrix([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]])
    /// >>> Tensor(TensorProperty.Ferroaxial.spec(), [0.0, 0.0, 1.0]).rotated(mirror).components()
    /// [0.0, 0.0, 1.0]
    fn rotated(&self, matrix: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Tensor.rotated";
        fn of<const N: usize>(tensor: &CrateTensor<N>, matrix: &AnyOrthogonal) -> Result<AnyTensor>
        where
            CrateTensor<N>: Into<AnyTensor>,
            CrateOrthogonal<N>: Pick<AnyOrthogonal>,
        {
            let place = Place::argument(OPERATION, "matrix");
            let m = CrateOrthogonal::<N>::pick(matrix)
                .ok_or_else(|| other_dimension(place, matrix.dimension(), "this tensor", N))?;
            Ok(tensor.rotated(m).of(OPERATION)?.into())
        }
        let matrix = instance::<OrthogonalMatrix>(
            matrix,
            Place::argument(OPERATION, "matrix"),
            "OrthogonalMatrix",
        )?;
        let m = &matrix.get().matrix;
        Ok(Self {
            tensor: with_dimension!(&self.tensor, AnyTensor, |t| of(t, m))?,
            tolerance: self.tolerance,
        })
    }

    /// The tensor of space in Voigt's notation, a `float` array of the shape of its specification,
    /// each component of a contracted index 4, 5 or 6 multiplied by its factor in `factors`, a
    /// sequence of `VoigtFactor`, one per contracted pair (ITC Vol. D § 1.1.4.10, pp. 24–27).
    ///
    /// Raises `InvalidInputError` for a specification without Voigt's notation or another number of
    /// factors, `OutOfRangeError` for a component that its factors take beyond the range of
    /// floating point, `ValueError` for a tensor of another dimension than 3, and `TypeError` for a
    /// value that is no sequence of members of `VoigtFactor`.
    ///
    /// >>> spec = TensorSpec(TensorRank.Two, TensorKind.Polar, IntrinsicSymmetry.TotallySymmetric)
    /// >>> strain = Tensor(spec, [1, 6, 5, 6, 2, 4, 5, 4, 3])
    /// >>> strain.to_voigt([VoigtFactor.Two])
    /// array([ 1.,  2.,  3.,  8., 10., 12.])
    fn to_voigt<'py>(
        &self,
        py: Python<'py>,
        factors: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Tensor.to_voigt";
        let AnyTensor::Three(t) = &self.tensor else {
            return Err(not_asked_of(
                OPERATION,
                "tensors",
                &[3],
                self.tensor.dimension(),
            ));
        };
        let factors = factors_given(factors, Place::argument(OPERATION, "factors"))?;
        voigt_result(py, &t.to_voigt(&factors).of(OPERATION)?)
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other
            .cast::<Self>()
            .ok()
            .map(|o| self.tensor == o.get().tensor);
        equal_or_not(other.py(), equal, op)
    }

    /// The tensor itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The tensor itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The specification, the components, the dimension and the tolerance the caller gave, as the
    /// constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let tolerance = match self.tolerance {
            Some(t) => format!(", tolerance={}", object(py, t)?.repr()?),
            None => String::new(),
        };
        Ok(format!(
            "Tensor({}, {}, dimension={}{tolerance})",
            self.spec(py)?.repr()?,
            object(py, self.components())?.repr()?,
            self.tensor.dimension()
        ))
    }

    /// The class, the specification, the components, the dimension and the tolerance the caller
    /// gave, which its constructor takes, by which `pickle` makes the tensor again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        let mut keywords = vec![("dimension", object(py, this.tensor.dimension())?)];
        if let Some(t) = this.tolerance {
            keywords.push(("tolerance", object(py, t)?));
        }
        reduced(
            &slf.get_type(),
            vec![this.spec(py)?, object(py, this.components())?],
            &keywords,
        )
    }
}

/// An orthogonal matrix of the dimension 1, 2 or 3, proper or improper, checked once within a
/// tolerance of operations when it is made: the change of a right-handed orthonormal frame, its
/// rows the new axes in the old frame, by which a `Tensor` is turned into another frame.
/// The crate's ``OrthogonalMatrix``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.OrthogonalMatrix.html>.
///
/// The constructor gives the matrix `matrix`, a square array-like of `float` (`int` entries
/// allowed) of the dimension 1, 2 or 3, if it is orthogonal within `tolerance`, a tolerance of
/// operations, `EPSILON` where it is not given, per entry of ``MᵀM − 1``.
///
/// Raises `NotOrthogonalError` for a matrix that is not orthogonal within the tolerance,
/// `NotFiniteError` for an entry that is not finite, `InvalidToleranceError` for a tolerance
/// that cannot hold, `ValueError` for a matrix that is not square or of another dimension than
/// 1, 2 and 3, and `TypeError` for a value that is no array-like of numbers.
///
/// >>> OrthogonalMatrix([[0.0, 1.0], [1.0, 0.0]]).is_proper()
/// False
/// >>> OrthogonalMatrix([[0.6, 0.8], [-0.8, 0.6]]).is_proper()
/// True
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct OrthogonalMatrix {
    matrix: AnyOrthogonal,
    /// The tolerance the caller gave, which `pickle` passes again; none for the crate's default.
    tolerance: Option<f64>,
}

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl OrthogonalMatrix {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (matrix, *, tolerance = Keyword::default()))]
    fn new(matrix: &Bound<'_, PyAny>, tolerance: Keyword<'_>) -> Result<Self> {
        const OPERATION: &str = "OrthogonalMatrix";
        fn of<const N: usize>(
            matrix: MatrixInput<'_>,
            tolerance: Option<f64>,
        ) -> Result<AnyOrthogonal>
        where
            CrateOrthogonal<N>: Into<AnyOrthogonal>,
        {
            let m: Matrix<f64, N> = matrix.matrix::<f64, N>("the matrix")?;
            let made = match tolerance {
                None => CrateOrthogonal::new(m),
                Some(t) => Tolerance::<Operations>::try_from(t)
                    .and_then(|t| CrateOrthogonal::new_with(m, t)),
            };
            Ok(made.of(OPERATION)?.into())
        }
        let place = Place::argument(OPERATION, "matrix");
        let given = tolerance_of(tolerance, OPERATION)?;
        let input = MatrixInput::read(matrix, place, Takes::Real)?;
        let n = dimension(input.len(), place, GivenAs::Rows)?;
        Ok(Self {
            matrix: by_dimension!(n, of(input, given))?,
            tolerance: given,
        })
    }

    /// The matrix.
    ///
    /// >>> OrthogonalMatrix([[0.0, 1.0], [1.0, 0.0]]).matrix()
    /// array([[0., 1.],
    ///        [1., 0.]])
    fn matrix<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.matrix, AnyOrthogonal, |m| matrix_result(
            py,
            m.matrix()
        ))
    }

    /// Whether the matrix is proper, of determinant 1, a rotation; improper, of determinant −1,
    /// otherwise.
    ///
    /// >>> OrthogonalMatrix([[-1.0]]).is_proper()
    /// False
    fn is_proper(&self) -> bool {
        with_dimension!(&self.matrix, AnyOrthogonal, |m| m.is_proper())
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other
            .cast::<Self>()
            .ok()
            .map(|o| self.matrix == o.get().matrix);
        equal_or_not(other.py(), equal, op)
    }

    /// The matrix itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The matrix itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The matrix and the tolerance the caller gave, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let matrix = self.matrix(py)?.call_method0("tolist")?.repr()?;
        Ok(match self.tolerance {
            None => format!("OrthogonalMatrix({matrix})"),
            Some(t) => format!(
                "OrthogonalMatrix({matrix}, tolerance={})",
                object(py, t)?.repr()?
            ),
        })
    }

    /// The class, the matrix and the tolerance the caller gave, which its constructor takes, by
    /// which `pickle` makes the matrix again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        let keywords: Vec<(&str, Bound<'_, PyAny>)> = match this.tolerance {
            Some(t) => vec![("tolerance", object(py, t)?)],
            None => vec![],
        };
        let matrix = this.matrix(py)?.call_method0("tolist")?;
        reduced(&slf.get_type(), vec![matrix], &keywords)
    }
}

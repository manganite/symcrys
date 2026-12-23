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

/// The specification of a property tensor: its rank, whether it is polar or axial, and its
/// intrinsic symmetry.
///
/// The form of a tensor under a group is asked for with it (`Setting.tensor_form`). It says nothing
/// about time reversal: a crystal class takes it for a time-even tensor, and for a magnetic point
/// group a `MagneticTensorSpec` adds the time parity. A property with a name has its own
/// (`TensorProperty.spec`). Made from its parts, `rank`, a `TensorRank`, `kind`, a `TensorKind`,
/// and `intrinsic_symmetry`, an `IntrinsicSymmetry`; two of the same parts are equal.
///
/// Raises `InvalidInputError` for an intrinsic symmetry that does not apply at the rank
/// (`IntrinsicSymmetry.applies_at`), and `TypeError` for a part of another type.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.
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

    /// The rank.
    ///
    /// >>> TensorProperty.Gyrotropic.spec().rank()
    /// <TensorRank.Two: 'Two'>
    fn rank<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.rank().object(py)
    }

    /// Whether the tensor is polar or axial.
    ///
    /// >>> TensorProperty.Ferroaxial.spec().kind()
    /// <TensorKind.Axial: 'axial'>
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.kind().object(py)
    }

    /// The symmetry under exchange of its own indices.
    ///
    /// >>> TensorProperty.Piezoelectric.spec().intrinsic_symmetry()
    /// <IntrinsicSymmetry.SymmetricLastPair: 'symmetric last pair'>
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

/// The specification of a property tensor for a magnetic point group: a `TensorSpec` and whether
/// the tensor is time-even or time-odd.
///
/// Made from its parts, `spec`, a `TensorSpec`, and `time_parity`, a `TimeParity`, time-even where
/// it is not given; two of the same parts are equal.
///
/// Raises `TypeError` for a part of another type, ``None`` as the time parity included.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.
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

    /// The specification without the time parity.
    ///
    /// >>> MagneticTensorProperty.Piezomagnetic.spec().spec() == TensorProperty.Piezoelectric.spec()
    /// False
    fn spec<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        TensorSpec::result(py, self.0.spec())
    }

    /// Whether the tensor is time-even or time-odd.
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

/// The form of a property tensor under a point group of space: which components vanish, which are
/// independent, and how the others follow from these.
///
/// The components belong to Cartesian axes x, y, z, those of the setting
/// (`Setting.cartesian_operations`) or of the matrices of a caller's group. A tensor of rank n has
/// 3ⁿ of them, listed with the last index varying fastest (xx, xy, xz, yx, … at rank 2). Given by
/// `Setting.tensor_form` and `CartesianGroup.tensor_form`.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-form-of-a-tensor>.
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
    /// The rank of the tensor.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.standard_setting().tensor_form(TensorProperty.Piezoelectric.spec()).rank()
    /// <TensorRank.Three: 'Three'>
    fn rank<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.rank().object(py)
    }

    /// The allowed tensors as rows of components, one row per independent component: every allowed
    /// tensor is the sum of the rows, each times the value of its independent component.
    ///
    /// A row lists the 3ⁿ components of a tensor: 1 at its own independent component, 0 at the
    /// other independent ones, and at each dependent component the factor with which it follows.
    /// There is no row where the tensor vanishes. Under a setting each factor is 0, ±1/3, ±1/2, ±1
    /// or ±2, as the nearest `float`; under a caller's group it carries the rounding of the
    /// matrices.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Four.standard_setting().tensor_form(TensorProperty.Ferroaxial.spec()).basis()
    /// array([[0., 0., 1.]])
    fn basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        rows_result(py, self.0.basis(), self.width())
    }

    /// The independent components, one per row of `basis`, each by its indices, 0, 1, 2 for x, y,
    /// z: ``[0, 1, 1]`` is xyy.
    ///
    /// They are the first components, in the order of the list, that do not follow from those
    /// before them. A printed table may take others for the same form.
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

    /// The equations that the dependent components satisfy, one row for each of them: a row holds
    /// coefficients c with Σ c·t = 0 over the components t of every allowed tensor.
    ///
    /// The rows are in the order of the components. The coefficient is 1 at the component itself; a
    /// row with this 1 alone says that the component vanishes.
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

/// A property tensor with its components, in one, two or three dimensions.
///
/// The components belong to Cartesian axes. A tensor of rank n in N dimensions has Nⁿ of them,
/// listed with the last index varying fastest: in space ``t_ijk`` stands at ``9i + 3j + k``, the
/// indices counted from 0. The tensor is turned into other axes (`rotated`) and, in space, written
/// and read in Voigt's notation (`to_voigt`, `read_voigt`). Whether it is time-even or time-odd
/// plays no role for its values.
///
/// Made from `spec`, a `TensorSpec`, and `components`, a list of numbers. Their number gives the
/// dimension, except at rank 0, where `dimension` is needed. The components must have the intrinsic
/// symmetry of the specification within `tolerance`, 10⁻⁵ (`symcrys.EPSILON`) where it is not
/// given. It bounds the difference of two components that the symmetry makes equal, up to the sign,
/// relative to the largest component: 5.1 and 5.3 beside a largest component of 52 are accepted
/// within 0.004; of a component that it forbids it bounds twice the value. The components are kept
/// as given, their differences within the tolerance included.
///
/// Raises `NotIntrinsicallySymmetricError` where two components that the symmetry makes equal, up
/// to the sign, differ by the tolerance or more, or one that it forbids is half the tolerance or
/// more, `NotFiniteError` for a component that is not finite, `InvalidInputError` for a number of
/// components that does not fit `dimension`, `InvalidToleranceError` for a tolerance that is not
/// above 0 and below 1 (`symcrys.tolerances.COMPONENTS_TOLERANCE_BOUND`), `ValueError` for a number
/// of components that fits no dimension, for rank 0 without `dimension` and for a dimension other
/// than 1, 2 and 3, `OverflowError` for an `int` that no `float` holds exactly, such as
/// ``2**53 + 1``, and `TypeError` for a value of another type.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#tensors-with-values>.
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

    /// The tensor of space that an array in Voigt's notation stands for, checked within a
    /// tolerance: the reverse of `to_voigt`.
    ///
    /// The array `voigt` has 6 numbers at rank 2, 3 × 6 at rank 3 for a tensor symmetric in its
    /// last pair or totally and 6 × 3 for one symmetric in its first alone, and 6 × 6 at rank 4. A
    /// component whose pair is 4, 5 or 6 is divided by the factor of the pair in `factors`, a list
    /// of `VoigtFactor`, one at rank 2 and 3, two at rank 4. The components must have the intrinsic
    /// symmetry of `spec` within `tolerance`, 10⁻⁵ (`symcrys.EPSILON`) where it is not given, as
    /// for the class `Tensor`: a matrix of elastic stiffnesses must be symmetric.
    ///
    /// Raises `InvalidInputError` for a specification that Voigt's notation does not write, another
    /// number of factors, or an array of another shape than the specification gives,
    /// `NotFiniteError` for an entry that is not finite, `OutOfRangeError` for a component that is
    /// not zero and is rounded to zero, `NotIntrinsicallySymmetricError` for an array that lacks
    /// the intrinsic symmetry, `InvalidToleranceError` for a tolerance that is not above 0 and
    /// below 1 (`symcrys.tolerances.COMPONENTS_TOLERANCE_BOUND`), `ValueError` for an array of none
    /// of these shapes, `OverflowError` for an `int` that no `float` holds exactly, and `TypeError`
    /// for a value of another type.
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

    /// The specification of the tensor.
    ///
    /// >>> Tensor(TensorProperty.Pyroelectric.spec(), [0, 0, 1]).spec() == TensorProperty.Pyroelectric.spec()
    /// True
    fn spec<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.tensor, AnyTensor, |t| TensorSpec::result(
            py,
            t.spec()
        ))
    }

    /// The components, the last index varying fastest.
    ///
    /// >>> Tensor(TensorProperty.Ferroaxial.spec(), [0.0, 0.0, 2.0]).components()
    /// [0.0, 0.0, 2.0]
    fn components(&self) -> Vec<f64> {
        with_dimension!(&self.tensor, AnyTensor, |t| t.components().to_vec())
    }

    /// The tensor in other Cartesian axes, the rows of an orthogonal matrix R: each row is a new
    /// axis in the old ones.
    ///
    /// The components are ``t′_ijk = Σ R_ia R_jb R_kc t_abc``, for an axial tensor times det R,
    /// which is −1 for an improper matrix. The result has the intrinsic symmetry exactly:
    /// components that it makes equal, up to the sign, are set to their mean, each with its sign,
    /// those that it forbids to zero. A tensor that had the symmetry within a tolerance only is so
    /// replaced by its symmetric part.
    ///
    /// Raises `OutOfRangeError` for a component beyond the range of a `float`, `ValueError` for a
    /// matrix of another dimension, and `TypeError` for a value that is no `OrthogonalMatrix`.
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

    /// The tensor in Voigt's notation, which writes a symmetric pair of indices as one index: 11 as
    /// 1, 22 as 2, 33 as 3, 23 as 4, 31 as 5, 12 as 6.
    ///
    /// It writes a symmetric tensor of rank 2 as 6 numbers, one of rank 3 as an array of 3 × 6
    /// where it is symmetric in its last pair or totally and of 6 × 3 where in its first alone, and
    /// one of rank 4 symmetric in both pairs as one of 6 × 6. Where a pair is 4, 5 or 6, the
    /// component is multiplied by the factor of the pair in `factors`, a list of `VoigtFactor`, one
    /// at rank 2 and 3, two at rank 4. Of two components that differ within the tolerance of the
    /// tensor, the one with the pair as written here is taken: 23, 31, 12.
    ///
    /// Raises `InvalidInputError` for a specification that has no such pair, or another number of
    /// factors, `OutOfRangeError` for a component that its factors take beyond the largest `float`,
    /// `ValueError` for a tensor of the plane or of the line, and `TypeError` for a value that is
    /// no list of `VoigtFactor`.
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

/// An orthogonal matrix that leads from one Cartesian frame to another, such as that of a surface:
/// its rows are the new axes in the old frame.
///
/// It turns a property tensor into the new frame (`Tensor.rotated`). It is a rotation or, with a
/// determinant −1, a rotation combined with a reflection (`is_proper`). Made from its rows
/// `matrix`, a square array-like of numbers, checked to be orthogonal within a tolerance: every
/// entry of ``MᵀM − 1`` is below `tolerance`, 10⁻⁵ (`symcrys.EPSILON`) where it is not given.
///
/// Raises `NotOrthogonalError` for a matrix that is not orthogonal within the tolerance,
/// `NotFiniteError` for an entry that is not finite, `InvalidToleranceError` for a tolerance that
/// is not above 0 and below √2/6 ≈ 0.236 (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`),
/// `ValueError` for a matrix that is not square of 1, 2 or 3 rows, `OverflowError` for an `int`
/// that no `float` holds exactly, such as ``2**53 + 1``, and `TypeError` for an entry that is no
/// number.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#a-tensor-in-another-frame>.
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

    /// Whether the matrix is a rotation, of determinant 1 and not −1.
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

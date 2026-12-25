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
    ComponentClass as CrateClass, Components, Magnetic, MagneticTensorSpec as CrateMagneticSpec,
    Matrix, NonMagnetic, Operations, OrthogonalMatrix as CrateOrthogonal, Tensor as CrateTensor,
    TensorForm as CrateForm, TensorSpec as CrateSpec, Tolerance, Voigt, VoigtFactor,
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
/// The form of a tensor under a group is asked for with it (`Setting.tensor_form`), and a tensor
/// with values is made of it (`Tensor`). A property with a name has its own
/// (`TensorProperty.spec`).
///
/// Parameters
/// ----------
/// rank : TensorRank
///     The number of indices.
/// kind : TensorKind
///     Whether the tensor is polar or axial.
/// intrinsic_symmetry : IntrinsicSymmetry
///     Which of its own indices can be exchanged. It must apply at the rank
///     (`IntrinsicSymmetry.applies_at`).
///
/// Raises
/// ------
/// InvalidInputError
///     For an intrinsic symmetry that does not apply at the rank.
/// TypeError
///     For a part of another type.
///
/// See Also
/// --------
/// MagneticTensorSpec : The specification for a magnetic point group, with the time parity.
/// TensorProperty.spec : The specification of the tensor of a named property.
///
/// Notes
/// -----
/// It says nothing about time reversal: a crystal class takes it for a time-even tensor, and for a
/// magnetic point group a `MagneticTensorSpec` adds the time parity.
///
/// Two specifications of the same parts are equal.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tensors>.
///
/// Examples
/// --------
/// The permittivity is a symmetric polar tensor of rank 2. Under the class ``4mm`` of tetragonal
/// BaTiO₃ it has two independent components, across and along the fourfold axis:
///
/// >>> from symcrys import IntrinsicSymmetry, TensorKind
/// >>> from symcrys import TensorRank, TensorSpec
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> symmetric = IntrinsicSymmetry.SymmetricFirstPair
/// >>> permittivity = TensorSpec(TensorRank.Two, TensorKind.Polar, symmetric)
/// >>> batio3 = CrystalClass("4mm").standard_setting()
/// >>> form = batio3.tensor_form(permittivity)
/// >>> ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
/// ['xx', 'zz']
///
/// The elastic stiffnesses, of rank 4. In a triclinic crystal 21 of them are independent, in a
/// cubic one three:
///
/// >>> exchangeable = IntrinsicSymmetry.SymmetricPairsExchangeable
/// >>> elastic = TensorSpec(TensorRank.Four, TensorKind.Polar, exchangeable)
/// >>> for symbol in ("1", "m-3m"):
/// ...     setting = CrystalClass(symbol).standard_setting()
/// ...     print(symbol, len(setting.tensor_form(elastic).parameters()))
/// 1 21
/// m-3m 3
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
    /// Returns
    /// -------
    /// TensorRank
    ///     The number of indices, `TensorRank.number` as an `int`.
    ///
    /// Examples
    /// --------
    /// The piezoelectric tensor d_ijk has three indices:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> TensorProperty.Piezoelectric.spec().rank()
    /// <TensorRank.Three: 'Three'>
    fn rank<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.rank().object(py)
    }

    /// Whether the tensor is polar or axial.
    ///
    /// Returns
    /// -------
    /// TensorKind
    ///     `TensorKind.Polar` or `TensorKind.Axial`.
    ///
    /// Examples
    /// --------
    /// The gyration tensor of optical activity is axial, the piezoelectric tensor polar:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> str(TensorProperty.Gyrotropic.spec().kind())
    /// 'axial'
    /// >>> str(TensorProperty.Piezoelectric.spec().kind())
    /// 'polar'
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.kind().object(py)
    }

    /// The symmetry under exchange of its own indices.
    ///
    /// Returns
    /// -------
    /// IntrinsicSymmetry
    ///     `IntrinsicSymmetry.General` where no indices can be exchanged.
    ///
    /// Examples
    /// --------
    /// The piezoelectric tensor d_ijk is symmetric in j and k, the indices of the stress:
    ///
    /// >>> from symcrys import TensorProperty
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
/// Parameters
/// ----------
/// spec : TensorSpec
///     The rank, the kind and the intrinsic symmetry.
/// time_parity : TimeParity, optional
///     Whether time reversal leaves the tensor unchanged or changes its sign. Where it is not
///     given, the tensor is time-even.
///
/// Raises
/// ------
/// TypeError
///     For a part of another type, ``None`` as the time parity included.
///
/// See Also
/// --------
/// MagneticTensorProperty.spec : The specification of the tensor of a named property.
/// Setting.tensor_form : The form of the tensor under a group.
///
/// Notes
/// -----
/// Two specifications of the same parts are equal.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-kind-of-a-tensor>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tensors>.
///
/// Examples
/// --------
/// Magnetic order can add a time-odd part to the susceptibility of second-harmonic generation, a
/// tensor of the kind of the piezoelectric one. In antiferromagnetic Cr₂O₃, group ``-3'm'``, the
/// time-odd part does not vanish, while the time-even one does. Here x lies along the twofold axis;
/// much of the literature takes y there and writes yyy for xxx:
///
/// >>> from symcrys import MagneticTensorSpec, TensorProperty, TimeParity
/// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
/// >>> susceptibility = TensorProperty.Piezoelectric.spec()
/// >>> cr2o3 = MagneticPointGroup("-3'm'").standard_setting()
/// >>> for parity in TimeParity:
/// ...     spec = MagneticTensorSpec(susceptibility, parity)
/// ...     form = cr2o3.tensor_form(spec)
/// ...     names = ["".join("xyz"[i] for i in p) for p in form.parameters()]
/// ...     print(parity, names)
/// even []
/// odd ['xxx', 'xyz']
///
/// Without a time parity the tensor is time-even:
///
/// >>> MagneticTensorSpec(susceptibility).time_parity()
/// <TimeParity.Even: 'even'>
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
    /// Returns
    /// -------
    /// TensorSpec
    ///     The rank, the kind and the intrinsic symmetry. A `Tensor` with values is made of it,
    ///     since the time parity plays no role for its values.
    ///
    /// Examples
    /// --------
    /// The magnetoelectric tensor α_ij, whose two indices belong to the polarization and the
    /// magnetic field, has no intrinsic symmetry:
    ///
    /// >>> from symcrys import MagneticTensorProperty
    /// >>> spec = MagneticTensorProperty.Magnetoelectric.spec().spec()
    /// >>> spec.rank().number(), str(spec.kind()), str(spec.intrinsic_symmetry())
    /// (2, 'axial', 'general')
    fn spec<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        TensorSpec::result(py, self.0.spec())
    }

    /// Whether the tensor is time-even or time-odd.
    ///
    /// Returns
    /// -------
    /// TimeParity
    ///     `TimeParity.Even` or `TimeParity.Odd`.
    ///
    /// Examples
    /// --------
    /// Time reversal leaves an electric polarization unchanged and reverses a magnetization:
    ///
    /// >>> from symcrys import MagneticTensorProperty
    /// >>> str(MagneticTensorProperty.Pyroelectric.spec().time_parity())
    /// 'even'
    /// >>> str(MagneticTensorProperty.Ferromagnetic.spec().time_parity())
    /// 'odd'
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
/// 3ⁿ of them, listed with the last index varying fastest (xx, xy, xz, yx, … at rank 2).
///
/// Given by `Setting.tensor_form` and `CartesianGroup.tensor_form`.
///
/// See Also
/// --------
/// Tensor : A tensor with its values, which can be made from the form.
///
/// Notes
/// -----
/// Which components are taken as the independent ones is a choice. symcrys takes the first ones in
/// the order of the list; a printed table may take others for the same form.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-form-of-a-tensor>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tensors>.
///
/// Examples
/// --------
/// The piezoelectric tensor of tetragonal BaTiO₃, class ``4mm``, has three independent components.
/// In Voigt's notation they are d₁₅ = 2 d_xxz, d₃₁ = d_zxx and d₃₃ = d_zzz:
///
/// >>> from symcrys import TensorProperty
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> batio3 = CrystalClass("4mm").standard_setting()
/// >>> form = batio3.tensor_form(TensorProperty.Piezoelectric.spec())
/// >>> ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
/// ['xxz', 'zxx', 'zzz']
///
/// Each row of the basis tells which components are equal to an independent one, or follow from it
/// with a factor:
///
/// >>> from itertools import product
/// >>> names = ["".join(indices) for indices in product("xyz", repeat=3)]
/// >>> for row in form.basis():
/// ...     print({n: float(x) for n, x in zip(names, row) if x != 0})
/// {'xxz': 1.0, 'xzx': 1.0, 'yyz': 1.0, 'yzy': 1.0}
/// {'zxx': 1.0, 'zyy': 1.0}
/// {'zzz': 1.0}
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
    /// Returns
    /// -------
    /// TensorRank
    ///     The number of indices of a component.
    ///
    /// Examples
    /// --------
    /// The form of a piezoelectric tensor has the rank 3, and its rows have 3³ = 27 entries:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> form = quartz.tensor_form(TensorProperty.Piezoelectric.spec())
    /// >>> form.rank().number(), form.basis().shape
    /// (3, (2, 27))
    fn rank<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.rank().object(py)
    }

    /// The allowed tensors as rows of components, one row per independent component: every allowed
    /// tensor is the sum of the rows, each times the value of its independent component.
    ///
    /// A row lists the 3ⁿ components of a tensor: 1 at its own independent component, 0 at the
    /// other independent ones, and at each dependent component the factor with which it follows.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     An array of two dimensions. It has no row where the tensor vanishes. Under a setting
    ///     each factor is 0, 1/3, ±1/2, ±1 or ±2, as the nearest `float`; under a caller's group it
    ///     carries the rounding of the matrices.
    ///
    /// See Also
    /// --------
    /// TensorForm.parameters : The independent component of each row.
    /// Tensor.rotated : A row, as a tensor, in another frame.
    ///
    /// Notes
    /// -----
    /// In a frame slightly tilted against that of a setting some factors are large, so that rounded
    /// values of the independent components lose the others. `Tensor.rotated` turns the basis of the
    /// setting there instead.
    ///
    /// Examples
    /// --------
    /// A spontaneous polarization of a crystal of the class ``4mm`` lies along z:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> batio3 = CrystalClass("4mm").standard_setting()
    /// >>> batio3.tensor_form(TensorProperty.Pyroelectric.spec()).basis()
    /// array([[0., 0., 1.]])
    ///
    /// The product of the values of the independent components with the basis gives all components.
    /// Right-handed quartz, class ``32``, has d₁₁ = 2.27 pC/N, for one of the two senses of x along
    /// the polar twofold axis, and d₁₄ = −0.67 pC/N, so that d_xxx = d₁₁ and d_xyz = d₁₄/2:
    ///
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> form = quartz.tensor_form(TensorProperty.Piezoelectric.spec())
    /// >>> d = ([2.27, -0.67 / 2] @ form.basis()).reshape(3, 3, 3)
    /// >>> d[0].round(3)
    /// array([[ 2.27 ,  0.   ,  0.   ],
    ///        [ 0.   , -2.27 , -0.335],
    ///        [ 0.   , -0.335,  0.   ]])
    ///
    /// These are the components d_xjk. The tensor vanishes where there is no row, as the
    /// polarization does in quartz:
    ///
    /// >>> form = quartz.tensor_form(TensorProperty.Pyroelectric.spec())
    /// >>> form.basis().shape
    /// (0, 3)
    fn basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        rows_result(py, self.0.basis(), self.width())
    }

    /// The independent components, one per row of `basis`, each by its indices, 0, 1, 2 for x, y,
    /// z: ``[0, 1, 1]`` is xyy.
    ///
    /// They are the first components, in the order of the list, that do not follow from those
    /// before them. A printed table may take others for the same form. In a frame slightly tilted
    /// against that of a setting they are nearly dependent (`TensorForm.basis`).
    ///
    /// Returns
    /// -------
    /// list of list of int
    ///     As many indices as the rank for each component. The list is empty where the tensor
    ///     vanishes.
    ///
    /// See Also
    /// --------
    /// TensorForm.relations : The equations for the other components.
    ///
    /// Examples
    /// --------
    /// The magnetoelectric tensor α_ij of antiferromagnetic Cr₂O₃, group ``-3'm'``, has the
    /// independent components α_xx and α_zz:
    ///
    /// >>> from symcrys import MagneticTensorProperty
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> cr2o3 = MagneticPointGroup("-3'm'").standard_setting()
    /// >>> form = cr2o3.tensor_form(MagneticTensorProperty.Magnetoelectric.spec())
    /// >>> form.parameters()
    /// [[0, 0], [2, 2]]
    ///
    /// Written with the letters of the axes:
    ///
    /// >>> ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
    /// ['xx', 'zz']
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
    /// Returns
    /// -------
    /// ndarray of float
    ///     An array of two dimensions, its rows in the order of the components. The coefficient is
    ///     1 at the component itself; a row with this 1 alone says that the component vanishes.
    ///
    /// See Also
    /// --------
    /// TensorForm.basis : The dependent components from the independent ones.
    ///
    /// Examples
    /// --------
    /// Under the class ``4mm`` the components x and y of a polarization vanish:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> batio3 = CrystalClass("4mm").standard_setting()
    /// >>> batio3.tensor_form(TensorProperty.Pyroelectric.spec()).relations()
    /// array([[1., 0., 0.],
    ///        [0., 1., 0.]])
    ///
    /// The gyration tensor g_ij of quartz has nine components, two of them independent. Of the
    /// seven relations, that of yy says that g_yy − g_xx = 0:
    ///
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> form = quartz.tensor_form(TensorProperty.Gyrotropic.spec())
    /// >>> len(form.relations())
    /// 7
    /// >>> form.relations()[3].reshape(3, 3)
    /// array([[-1.,  0.,  0.],
    ///        [ 0.,  1.,  0.],
    ///        [ 0.,  0.,  0.]])
    fn relations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        rows_result(py, self.0.relations(), self.width())
    }

    /// The components that do not vanish, in classes: those of a class are the same up to a factor
    /// in every allowed tensor.
    ///
    /// This is what a scheme of the form shows, and a list of its relations: equal components in one
    /// class, a component in no class zero, and a class that is not independent the sum of others.
    ///
    /// Returns
    /// -------
    /// list of ComponentClass
    ///     The classes in the order of their first components. One class begins with each of the
    ///     independent components (`TensorForm.parameters`).
    ///
    /// See Also
    /// --------
    /// TensorForm.relations : The same as one equation for each dependent component.
    ///
    /// Notes
    /// -----
    /// Under a caller's group components count as equal, or as zero, within the errors of the
    /// matrices given, and at least within about 10⁻⁸ in a tensor of length 1, the root of the
    /// sum of the squares of its components: the bound by which the independent components are told
    /// from the others. A smaller difference is in `basis` and not in the classes.
    ///
    /// Examples
    /// --------
    /// The piezoelectric tensor of quartz has two classes, d_xxx = −d_xyy = −d_yxy = −d_yyx and
    /// d_xyz = d_xzy = −d_yxz = −d_yzx:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> form = quartz.tensor_form(TensorProperty.Piezoelectric.spec())
    /// >>> for one in form.component_classes():
    /// ...     names = ["".join("xyz"[i] for i in c) for c in one.components()]
    /// ...     print(names, one.factors())
    /// ['xxx', 'xyy', 'yxy', 'yyx'] [ 1. -1. -1. -1.]
    /// ['xyz', 'xzy', 'yxz', 'yzx'] [ 1.  1. -1. -1.]
    fn component_classes(&self) -> Vec<ComponentClass> {
        let classes = self.0.component_classes().iter();
        classes.map(|class| ComponentClass(class.clone())).collect()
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

/// The components of a tensor form that are the same up to a factor in every allowed tensor.
///
/// Given by `TensorForm.component_classes`. Under a setting the components of a class are equal, or
/// equal and opposite, the factor being 1 or −1; only a totally symmetric tensor of rank 4 has the
/// factor 1/3 as well, xxyy = xxxx/3. A class is independent, or a sum of independent classes
/// determines it.
///
/// See Also
/// --------
/// TensorForm.parameters : The first components of the independent classes.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/tensors.html#the-scheme-of-a-form>.
///
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tensors>.
///
/// Examples
/// --------
/// The polarization of a crystal of the class ``6mm`` lies along z, one class of one component:
///
/// >>> from symcrys import TensorProperty
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("6mm").standard_setting()
/// >>> form = setting.tensor_form(TensorProperty.Pyroelectric.spec())
/// >>> [polarization] = form.component_classes()
/// >>> polarization.components(), polarization.is_independent()
/// ([[2]], True)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct ComponentClass(CrateClass);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl ComponentClass {
    /// The components of the class, each by its indices, 0, 1, 2 for x, y, z: ``[0, 1, 1]`` is
    /// xyy.
    ///
    /// Returns
    /// -------
    /// list of list of int
    ///     As many indices as the rank for each component, one component at least. An independent
    ///     class begins with its independent component; the others follow in their order. Under a
    ///     setting all are in their order.
    ///
    /// Examples
    /// --------
    /// The gyration tensor of a tetragonal crystal of the class ``422`` has g_xx = g_yy, and g_zz
    /// of its own:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("422").standard_setting()
    /// >>> form = setting.tensor_form(TensorProperty.Gyrotropic.spec())
    /// >>> [one.components() for one in form.component_classes()]
    /// [[[0, 0], [1, 1]], [[2, 2]]]
    fn components(&self) -> Vec<Vec<usize>> {
        let components = self.0.components().iter();
        components
            .map(|c| c.iter().copied().map(usize::from).collect())
            .collect()
    }

    /// The factor of each component: its value over that of the first component.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     One factor for each component, the first one 1. Under a setting a factor is 1 or −1, for a
    ///     totally symmetric tensor of rank 4 also 1/3; under a caller's group it carries the
    ///     rounding of the matrices.
    ///
    /// Examples
    /// --------
    /// The gyration tensor of the class ``-42m`` has g_yy = −g_xx, and no g_zz:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("-42m").standard_setting()
    /// >>> form = setting.tensor_form(TensorProperty.Gyrotropic.spec())
    /// >>> [one] = form.component_classes()
    /// >>> one.components(), one.factors()
    /// ([[0, 0], [1, 1]], array([ 1., -1.]))
    fn factors<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        let factors = self.0.factors();
        array(py, factors.iter().copied(), &[factors.len()])
    }

    /// Whether the class is independent: its first component is one of the independent components
    /// of the form.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `False` for a class that a sum of others determines (`ComponentClass.terms`).
    ///
    /// Examples
    /// --------
    /// The elastic constants of a hexagonal crystal have six classes, one of which depends on others;
    /// those of a cubic crystal have three, all independent:
    ///
    /// >>> from symcrys import IntrinsicSymmetry, TensorSpec
    /// >>> from symcrys import TensorKind, TensorRank
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> pairs = IntrinsicSymmetry.SymmetricPairsExchangeable
    /// >>> elastic = TensorSpec(TensorRank.Four, TensorKind.Polar, pairs)
    /// >>> for name in ("6/mmm", "m-3m"):
    /// ...     form = CrystalClass(name).standard_setting().tensor_form(elastic)
    /// ...     classes = form.component_classes()
    /// ...     print(name, [one.is_independent() for one in classes])
    /// 6/mmm [True, True, True, False, True, True]
    /// m-3m [True, True, True]
    fn is_independent(&self) -> bool {
        self.0.is_independent()
    }

    /// The sum that determines the class: the independent classes in it, by their indices in the
    /// list, each with the coefficient of its first component.
    ///
    /// Returns
    /// -------
    /// list of tuple of (int, float)
    ///     The first component of the class is the sum of the first components of these classes, each
    ///     times its coefficient. The list is empty for an independent class, and has two entries or
    ///     more for another.
    ///
    /// Examples
    /// --------
    /// The elastic constants of a hexagonal crystal have c₆₆ = (c₁₁ − c₁₂)/2, that is xyxy = xxxx/2 −
    /// xxyy/2:
    ///
    /// >>> from symcrys import IntrinsicSymmetry, TensorSpec
    /// >>> from symcrys import TensorKind, TensorRank
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> pairs = IntrinsicSymmetry.SymmetricPairsExchangeable
    /// >>> elastic = TensorSpec(TensorRank.Four, TensorKind.Polar, pairs)
    /// >>> form = CrystalClass("6/mmm").standard_setting().tensor_form(elastic)
    /// >>> classes = form.component_classes()
    /// >>> [dependent] = [one for one in classes if not one.is_independent()]
    /// >>> dependent.components()[0], dependent.terms()
    /// ([0, 1, 0, 1], [(0, 0.5), (1, -0.5)])
    /// >>> classes[0].components()[0], classes[1].components()[0]
    /// ([0, 0, 0, 0], [0, 0, 1, 1])
    fn terms(&self) -> Vec<(usize, f64)> {
        self.0.terms().to_vec()
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other.cast::<Self>().ok().map(|o| self.0 == o.get().0);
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
            "ComponentClass(components={:?}, factors={}, terms={:?})",
            self.components(),
            self.factors(py)?.repr()?,
            self.terms()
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
/// The components belong to Cartesian axes. The tensor is turned into other axes (`rotated`) and,
/// in space, written and read in Voigt's notation (`to_voigt`, `read_voigt`).
///
/// Parameters
/// ----------
/// spec : TensorSpec
///     The rank, the kind and the intrinsic symmetry. For a time-odd tensor it is
///     `MagneticTensorSpec.spec`: whether a tensor is time-even or time-odd plays no role for its
///     values.
/// components : array_like of float or int
///     All Nⁿ components of a tensor of rank n in N dimensions, as one list with the last index
///     varying fastest: in space ``t_ijk`` stands at ``9i + 3j + k``, the indices counted from 0.
///     An array ``t`` with one axis for each index is passed as ``t.ravel()``.
/// dimension : int, optional
///     The dimension N, 1, 2 or 3. Where it is not given, the number of the components tells it. At
///     rank 0, one component in every dimension, it is needed.
/// tolerance : float, optional
///     The difference, relative to the largest component, below which two components count as
///     equal, above 0 and below 1 (`symcrys.tolerances.COMPONENTS_TOLERANCE_BOUND`); 10⁻⁵
///     (`EPSILON`) where it is not given. For measured components it lies above the difference that
///     their errors allow, divided by the largest component.
///
/// Raises
/// ------
/// NotIntrinsicallySymmetricError
///     Where two components that the intrinsic symmetry makes equal, up to the sign, differ by the
///     tolerance or more, or one that it forbids is half the tolerance or more.
/// NotFiniteError
///     For a component that is not finite.
/// InvalidInputError
///     For a number of components that does not fit `dimension`.
/// InvalidToleranceError
///     For a tolerance that is not above 0 and below 1.
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
/// ValueError
///     For a number of components that fits no dimension, for components that are not one list, for
///     rank 0 without `dimension`, and for a dimension other than 1, 2 and 3.
/// TypeError
///     For a value of another type.
///
/// See Also
/// --------
/// Tensor.read_voigt : A tensor from its matrix in Voigt's notation.
/// TensorForm.basis : The components that a group allows, from the independent ones.
///
/// Notes
/// -----
/// The components must have the intrinsic symmetry of the specification. Whether they have the
/// symmetry of a crystal is not checked: a tensor with it is made from the form.
///
/// The tolerance bounds the difference of two components that the intrinsic symmetry makes equal,
/// up to the sign; of a component that it forbids it bounds twice the value. The components are
/// kept as given, their differences within the tolerance included.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#tensors-with-values>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tensors>.
///
/// Examples
/// --------
/// The piezoelectric tensor of right-handed quartz, class ``32``, from its two independent
/// components, d_xxx = d₁₁ = 2.27 pC/N and d_xyz = d₁₄/2 with d₁₄ = −0.67 pC/N. In Voigt's notation
/// it is the matrix of a handbook. The sign of d₁₁ depends on the sense in which x is taken along
/// the twofold axis, which is polar, and authors differ in it:
///
/// >>> from symcrys import Tensor, TensorProperty, VoigtFactor
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> spec = TensorProperty.Piezoelectric.spec()
/// >>> form = CrystalClass("32").standard_setting().tensor_form(spec)
/// >>> quartz = Tensor(spec, [2.27, -0.67 / 2] @ form.basis())
/// >>> quartz.to_voigt([VoigtFactor.Two])
/// array([[ 2.27, -2.27,  0.  , -0.67,  0.  ,  0.  ],
///        [ 0.  ,  0.  ,  0.  ,  0.  ,  0.67, -4.54],
///        [ 0.  ,  0.  ,  0.  ,  0.  ,  0.  ,  0.  ]])
///
/// A measured symmetric tensor of rank 2. Its components xy and yx, 5.1 and 5.3, differ by 0.0038
/// of the largest component, and are taken for equal within 0.004:
///
/// >>> from symcrys import IntrinsicSymmetry, TensorKind
/// >>> from symcrys import TensorRank, TensorSpec
/// >>> symmetric = IntrinsicSymmetry.SymmetricFirstPair
/// >>> spec = TensorSpec(TensorRank.Two, TensorKind.Polar, symmetric)
/// >>> measured = [52, 5.1, 0, 5.3, 52, 0, 0, 0, 48]
/// >>> Tensor(spec, measured, tolerance=0.004).components()
/// [52.0, 5.1, 0.0, 5.3, 52.0, 0.0, 0.0, 0.0, 48.0]
///
/// A tensor of the plane has four components at rank 2:
///
/// >>> plane = Tensor(spec, [1, 0.5, 0.5, 2])
/// >>> plane.components()
/// [1.0, 0.5, 0.5, 2.0]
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
    /// Parameters
    /// ----------
    /// spec : TensorSpec
    ///     The rank, the kind and the intrinsic symmetry of the tensor.
    /// voigt : array_like of float or int
    ///     The array: 6 numbers at rank 2, 3 × 6 at rank 3 for a tensor symmetric in its last pair
    ///     or totally and 6 × 3 for one symmetric in its first alone, and 6 × 6 at rank 4.
    /// factors : sequence of VoigtFactor
    ///     The factor of each pair of indices, one at rank 2 and 3, two at rank 4. A component
    ///     whose pair is 4, 5 or 6 is divided by it.
    /// tolerance : float, optional
    ///     The difference, relative to the largest component, below which two components count as
    ///     equal, above 0 and below 1 (`symcrys.tolerances.COMPONENTS_TOLERANCE_BOUND`), as for the
    ///     class `Tensor`; 10⁻⁵ (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// Tensor
    ///     The tensor with all its 3ⁿ components.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     For a specification that Voigt's notation does not write, another number of factors, or
    ///     an array of another shape than the specification gives.
    /// NotFiniteError
    ///     For an entry that is not finite.
    /// OutOfRangeError
    ///     For a component that is not zero and is rounded to zero.
    /// NotIntrinsicallySymmetricError
    ///     For an array that lacks the intrinsic symmetry: a matrix of elastic stiffnesses must be
    ///     symmetric.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For an array of none of these shapes.
    /// TypeError
    ///     For a value of another type.
    ///
    /// See Also
    /// --------
    /// VoigtFactor : Which quantity has which factor.
    /// Tensor.to_voigt : The array of a tensor.
    ///
    /// Examples
    /// --------
    /// The piezoelectric matrix of right-handed quartz in pC/N, as a handbook gives it, with d₁₁ =
    /// 2.27 and d₁₄ = −0.67; with the opposite sense of x along the twofold axis, d₁₁ is negative.
    /// The coefficients d have the factor 2, so that the component of the tensor is d_xyz = d₁₄/2:
    ///
    /// >>> from symcrys import Tensor, TensorProperty, VoigtFactor
    /// >>> quartz = Tensor.read_voigt(
    /// ...     TensorProperty.Piezoelectric.spec(),
    /// ...     [[2.27, -2.27, 0, -0.67, 0, 0],
    /// ...      [0, 0, 0, 0, 0.67, -4.54],
    /// ...      [0, 0, 0, 0, 0, 0]],
    /// ...     [VoigtFactor.Two],
    /// ... )
    /// >>> x, y, z = 0, 1, 2
    /// >>> quartz.components()[9 * x + 3 * y + z]
    /// -0.335
    ///
    /// The elastic stiffnesses of silicon in 10¹¹ N/m², a cubic crystal with c₁₁ = 1.66, c₁₂ = 0.64
    /// and c₄₄ = 0.80. They have the factor 1 for both pairs. In a frame with x along [111] the
    /// component c₁₁ is larger than along [100], and silicon is stiffer in this direction:
    ///
    /// >>> from symcrys import IntrinsicSymmetry, TensorKind
    /// >>> from symcrys import TensorRank, TensorSpec
    /// >>> elastic = TensorSpec(
    /// ...     TensorRank.Four,
    /// ...     TensorKind.Polar,
    /// ...     IntrinsicSymmetry.SymmetricPairsExchangeable,
    /// ... )
    /// >>> stiffnesses = [[1.66, 0.64, 0.64, 0, 0, 0],
    /// ...                [0.64, 1.66, 0.64, 0, 0, 0],
    /// ...                [0.64, 0.64, 1.66, 0, 0, 0],
    /// ...                [0, 0, 0, 0.80, 0, 0],
    /// ...                [0, 0, 0, 0, 0.80, 0],
    /// ...                [0, 0, 0, 0, 0, 0.80]]
    /// >>> factors = [VoigtFactor.One, VoigtFactor.One]
    /// >>> silicon = Tensor.read_voigt(elastic, stiffnesses, factors)
    /// >>> from math import sqrt
    /// >>> from symcrys import OrthogonalMatrix
    /// >>> a, b, c = sqrt(1 / 3), sqrt(1 / 2), sqrt(1 / 6)
    /// >>> along_111 = OrthogonalMatrix([[a, a, a], [b, -b, 0], [c, c, -2 * c]])
    /// >>> matrix = silicon.rotated(along_111).to_voigt(factors)
    /// >>> float(matrix[0, 0].round(3))
    /// 2.047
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
    /// Returns
    /// -------
    /// TensorSpec
    ///     The rank, the kind and the intrinsic symmetry, as they were given.
    ///
    /// Examples
    /// --------
    /// A polarization is a tensor of rank 1:
    ///
    /// >>> from symcrys import Tensor, TensorProperty
    /// >>> polarization = Tensor(TensorProperty.Pyroelectric.spec(), [0, 0, 1])
    /// >>> polarization.spec().rank().number()
    /// 1
    fn spec<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.tensor, AnyTensor, |t| TensorSpec::result(
            py,
            t.spec()
        ))
    }

    /// The components, the last index varying fastest.
    ///
    /// Returns
    /// -------
    /// list of float
    ///     All Nⁿ components. In space ``t_ij`` stands at ``3i + j`` and ``t_ijk`` at
    ///     ``9i + 3j + k``, the indices counted from 0.
    ///
    /// Examples
    /// --------
    /// A uniaxial stress of 100 MPa along z. As an array of two axes it is the matrix of the
    /// stress:
    ///
    /// >>> import numpy as np
    /// >>> from symcrys import IntrinsicSymmetry, Tensor
    /// >>> from symcrys import TensorKind, TensorRank, TensorSpec
    /// >>> symmetric = IntrinsicSymmetry.SymmetricFirstPair
    /// >>> spec = TensorSpec(TensorRank.Two, TensorKind.Polar, symmetric)
    /// >>> stress = Tensor(spec, [0, 0, 0, 0, 0, 0, 0, 0, 100])
    /// >>> stress.components()
    /// [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 100.0]
    /// >>> np.reshape(stress.components(), (3, 3))
    /// array([[  0.,   0.,   0.],
    ///        [  0.,   0.,   0.],
    ///        [  0.,   0., 100.]])
    fn components(&self) -> Vec<f64> {
        with_dimension!(&self.tensor, AnyTensor, |t| t.components().to_vec())
    }

    /// The tensor in other Cartesian axes, the rows of an orthogonal matrix R: each row is a new
    /// axis in the old ones.
    ///
    /// The components are ``t′_ijk = Σ R_ia R_jb R_kc t_abc``, for an axial tensor times det R,
    /// which is −1 for an improper matrix.
    ///
    /// Parameters
    /// ----------
    /// matrix : OrthogonalMatrix
    ///     The matrix R, of the dimension of the tensor.
    ///
    /// Returns
    /// -------
    /// Tensor
    ///     The tensor in the new axes, of the same specification.
    ///
    /// Raises
    /// ------
    /// OutOfRangeError
    ///     For a component beyond the range of a `float`.
    /// ValueError
    ///     For a matrix of another dimension.
    /// TypeError
    ///     For a value that is no `OrthogonalMatrix`.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.tensor_form : The form of a tensor in the frame of a caller.
    ///
    /// Notes
    /// -----
    /// The result has the intrinsic symmetry exactly: components that it makes equal, up to the
    /// sign, are set to their mean, each with its sign, those that it forbids to zero. A tensor
    /// that had the symmetry within a tolerance only is so replaced by its symmetric part.
    ///
    /// The matrix describes the new frame, not a motion of the crystal. Where the crystal is turned
    /// in a fixed frame instead, the rotation that carries the crystal from the old orientation to
    /// the new one is passed as it is, with the images of the axes as its columns.
    ///
    /// Examples
    /// --------
    /// A crystal of BaTiO₃, tetragonal but nearly cubic and polarized along z, is cut with a face
    /// (111). Its polarization, here of the length 1, in a frame with z normal to the face and x
    /// along [1-10]:
    ///
    /// >>> from math import sqrt
    /// >>> from symcrys import OrthogonalMatrix, Tensor, TensorProperty
    /// >>> a, b, c = sqrt(1 / 2), sqrt(1 / 6), sqrt(1 / 3)
    /// >>> face = OrthogonalMatrix([[a, -a, 0], [b, b, -2 * b], [c, c, c]])
    /// >>> polarization = Tensor(TensorProperty.Pyroelectric.spec(), [0, 0, 1])
    /// >>> [round(x, 3) for x in polarization.rotated(face).components()]
    /// [0.0, -0.816, 0.577]
    ///
    /// The piezoelectric tensor of quartz in a frame turned by 60° about the threefold axis z. The
    /// new axis x lies along a twofold axis again, but against its polar sense, and d₁₁ = 2.27 pC/N
    /// has changed its sign:
    ///
    /// >>> from symcrys import VoigtFactor
    /// >>> quartz = Tensor.read_voigt(
    /// ...     TensorProperty.Piezoelectric.spec(),
    /// ...     [[2.27, -2.27, 0, -0.67, 0, 0],
    /// ...      [0, 0, 0, 0, 0.67, -4.54],
    /// ...      [0, 0, 0, 0, 0, 0]],
    /// ...     [VoigtFactor.Two],
    /// ... )
    /// >>> s = sqrt(3) / 2
    /// >>> turned = OrthogonalMatrix([[0.5, s, 0], [-s, 0.5, 0], [0, 0, 1]])
    /// >>> matrix = quartz.rotated(turned).to_voigt([VoigtFactor.Two])
    /// >>> float(matrix[0, 0].round(3)), float(matrix[0, 3].round(3))
    /// (-2.27, -0.67)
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
    /// Parameters
    /// ----------
    /// factors : sequence of VoigtFactor
    ///     The factor of each pair of indices, one at rank 2 and 3, two at rank 4. Where a pair is
    ///     4, 5 or 6, the component is multiplied by it.
    ///
    /// Returns
    /// -------
    /// ndarray of float
    ///     A symmetric tensor of rank 2 as 6 numbers, one of rank 3 as an array of 3 × 6 where it
    ///     is symmetric in its last pair or totally and of 6 × 3 where in its first alone, and one
    ///     of rank 4 symmetric in both pairs as one of 6 × 6.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     For a specification that Voigt's notation does not write: one without a symmetric pair,
    ///     or of rank 4 symmetric in one pair only; or for another number of factors.
    /// OutOfRangeError
    ///     For a component that its factors take beyond the largest `float`.
    /// ValueError
    ///     For a tensor of the plane or of the line.
    /// TypeError
    ///     For a value that is no sequence of `VoigtFactor`.
    ///
    /// See Also
    /// --------
    /// VoigtFactor : Which quantity has which factor.
    /// Tensor.read_voigt : The tensor that such an array stands for.
    ///
    /// Notes
    /// -----
    /// Of two components that differ within the tolerance of the tensor, the one with the pair as
    /// written here is taken: 23, 31, 12.
    ///
    /// Examples
    /// --------
    /// A strain with the shear component yz. In Voigt's notation S₄ = 2 S_yz:
    ///
    /// >>> from symcrys import IntrinsicSymmetry, Tensor, VoigtFactor
    /// >>> from symcrys import TensorKind, TensorRank, TensorSpec
    /// >>> symmetric = IntrinsicSymmetry.SymmetricFirstPair
    /// >>> spec = TensorSpec(TensorRank.Two, TensorKind.Polar, symmetric)
    /// >>> shear = Tensor(spec, [0, 0, 0, 0, 0, 0.001, 0, 0.001, 0])
    /// >>> shear.to_voigt([VoigtFactor.Two])
    /// array([0.   , 0.   , 0.   , 0.002, 0.   , 0.   ])
    ///
    /// A stress with the same components has the factor 1:
    ///
    /// >>> shear.to_voigt([VoigtFactor.One])
    /// array([0.   , 0.   , 0.   , 0.001, 0.   , 0.   ])
    ///
    /// A tensor of rank 3, here with d_xyz = d_xzy = 1 alone, is a matrix of 3 × 6:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> components = [0] * 27
    /// >>> components[5] = components[7] = 1
    /// >>> d = Tensor(TensorProperty.Piezoelectric.spec(), components)
    /// >>> d.to_voigt([VoigtFactor.Two])
    /// array([[0., 0., 0., 2., 0., 0.],
    ///        [0., 0., 0., 0., 0., 0.],
    ///        [0., 0., 0., 0., 0., 0.]])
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
/// It turns a property tensor into the new frame (`Tensor.rotated`).
///
/// Parameters
/// ----------
/// matrix : array_like of float or int
///     A square matrix of 1, 2 or 3 rows, each of them a new axis, a unit vector normal to the
///     others.
/// tolerance : float, optional
///     The matrix M counts as orthogonal where every entry of ``MᵀM − 1`` is below it, above 0 and
///     below √2/6 ≈ 0.236 (`symcrys.tolerances.OPERATIONS_TOLERANCE_BOUND`); 10⁻⁵ (`EPSILON`) where
///     it is not given. That takes a computed matrix or one written to six decimals.
///
/// Raises
/// ------
/// NotOrthogonalError
///     For a matrix that is not orthogonal within the tolerance.
/// NotFiniteError
///     For an entry that is not finite.
/// InvalidToleranceError
///     For a tolerance that is not above 0 and below √2/6.
/// OverflowError
///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
/// ValueError
///     For a matrix that is not square of 1, 2 or 3 rows.
/// TypeError
///     For an entry that is no number, or a tolerance that is no number.
///
/// See Also
/// --------
/// CartesianOp : A symmetry operation as an orthogonal matrix.
///
/// Notes
/// -----
/// It is a rotation or, with a determinant −1, a rotation combined with a reflection (`is_proper`).
///
/// The matrix is kept as given, not made orthogonal, so that its rounding errors pass into the
/// tensors it turns. An entry such as √½ is better computed than written to a few decimals.
///
/// Guide: <https://manganite.github.io/symcrys/tensors.html#a-tensor-in-another-frame>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#tolerances>.
///
/// Examples
/// --------
/// The frame of the surface (110) of a cubic crystal, with z along the normal, x along [-110] and y
/// along [001]:
///
/// >>> from math import sqrt
/// >>> from symcrys import OrthogonalMatrix, Tensor, TensorProperty
/// >>> r = sqrt(1 / 2)
/// >>> surface = OrthogonalMatrix([[-r, r, 0], [0, 0, 1], [r, r, 0]])
///
/// A vector along [100] of the crystal in this frame, between the surface and its normal:
///
/// >>> vector = Tensor(TensorProperty.Pyroelectric.spec(), [1, 0, 0])
/// >>> [round(x, 3) for x in vector.rotated(surface).components()]
/// [-0.707, 0.0, 0.707]
///
/// With 0.707 for √½ the matrix is refused within 10⁻⁵, where no tolerance is given, and taken
/// within 10⁻³:
///
/// >>> rows = [[-0.707, 0.707, 0], [0, 0, 1], [0.707, 0.707, 0]]
/// >>> OrthogonalMatrix(rows, tolerance=1e-3).is_proper()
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
    /// Returns
    /// -------
    /// ndarray of float
    ///     The matrix as it was given, its rows the new axes.
    ///
    /// Examples
    /// --------
    /// A frame of the plane turned by 90°, with the new x along the old y:
    ///
    /// >>> from symcrys import OrthogonalMatrix
    /// >>> OrthogonalMatrix([[0, 1], [-1, 0]]).matrix()
    /// array([[ 0.,  1.],
    ///        [-1.,  0.]])
    fn matrix<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.matrix, AnyOrthogonal, |m| matrix_result(
            py,
            m.matrix()
        ))
    }

    /// Whether the matrix is a rotation, of determinant 1 and not −1.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a rotation, which leads from a right-handed frame to a right-handed one;
    ///     `False` where the handedness changes.
    ///
    /// Examples
    /// --------
    /// A frame turned about z, and one with the opposite sense of z:
    ///
    /// >>> from symcrys import OrthogonalMatrix
    /// >>> turned = [[0, 1, 0], [-1, 0, 0], [0, 0, 1]]
    /// >>> OrthogonalMatrix(turned).is_proper()
    /// True
    /// >>> reversed_z = [[1, 0, 0], [0, 1, 0], [0, 0, -1]]
    /// >>> OrthogonalMatrix(reversed_z).is_proper()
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

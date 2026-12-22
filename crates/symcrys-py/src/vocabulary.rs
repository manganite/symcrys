//! The enumerations of the crate without data (`crates/MAPPING.md`, rule E): each an `enum.Enum`
//! of the layer in Python, whose members are named as the variants and generated from
//! `crates/members.txt`. A member crosses the boundary as the name of its variant: the native
//! module finds the variant by its name, written once per enumeration by `named!`, whose
//! `match` over the variants fails to compile where the crate has a variant it does not name; and
//! the class of the layer gives the member of a variant by its name. The methods of the
//! enumerations, their text read (`FromStr`) and their order (`Ord`) are functions of this
//! module, which the classes of the layer call; and `Eigensymmetry`, the one enumeration with
//! data of the point groups (rule D), crosses as the class of its variant with its field.

use std::cmp::Ordering;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyfunction};
use pyo3::types::PyTypeMethods;
use symcrys::crystal_classes::{
    CrystalFamily, CrystalFormType, CrystalSystem, Eigensymmetry, HhlCondition,
};
use symcrys::lattices::{
    AxialSystem, BodyCentredTetragonalCell, BravaisLattice, CellAngle, CellChoice, CellParameter,
    CentredCubicCell, HexagonalCell, LatticeSystem, OrthorhombicSetting, PlaneBravaisLattice,
    PlaneLatticeSystem, PrimitiveTetragonalCell, RhombohedralSetting, TripleHexagonalCell,
    UniqueAxis,
};
use symcrys::line_point_groups::LineCrystalFormType;
use symcrys::plane_point_groups::{PlaneCrystalFamily, PlaneCrystalFormType, PlaneCrystalSystem};
use symcrys::{
    AffineOperationKind, IntrinsicSymmetry, MagneticTensorProperty, OperationKind, Sense,
    SymmetryElementKind, TensorKind, TensorProperty, TensorRank, TimeParity, VoigtFactor,
};

use crate::boundary::{
    Of, Place, Refusal, Result, count, hashed, integer, is_number, list, matrix_result, object,
    text, type_name,
};
use crate::cells::lattice_cell_object;
use crate::keys::Key;
use crate::tensors::{MagneticTensorSpec, TensorSpec};

/// An enumeration of the crate whose members cross the boundary by the names of their variants,
/// as the members of the class `CLASS` of the module `MODULE` of the package.
pub(crate) trait Member: Sized + Copy + 'static {
    /// The module of the package that exports the class.
    const MODULE: &'static str;
    /// The name of the class, which is that of the type.
    const CLASS: &'static str;
    /// The names of the variants.
    const NAMES: &'static [&'static str];
    /// The variants, in the order of [`NAMES`](Self::NAMES).
    const VALUES: &'static [Self];
    /// The name of the variant.
    fn name(self) -> &'static str;

    /// The member of the class of the layer.
    fn object(self, py: Python<'_>) -> Result<Bound<'_, PyAny>> {
        Ok(py
            .import(Self::MODULE)?
            .getattr(Self::CLASS)?
            .getattr(self.name())?)
    }

    /// The variant of a member that a caller passes at `place`: a member of the class of the
    /// layer, else a `TypeError`.
    fn from_py(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Self> {
        let class = value.py().import(Self::MODULE)?.getattr(Self::CLASS)?;
        if value.get_type().is(&class) {
            let name: String = value.getattr("name")?.extract()?;
            if let Some(i) = Self::NAMES.iter().position(|&n| n == name) {
                return Ok(Self::VALUES[i]);
            }
        }
        Err(Refusal::Type(format!(
            "{}: {place} must be a member of {}, not {}",
            place.operation,
            Self::CLASS,
            type_name(value)
        )))
    }
}

/// Names the variants of the enumeration `$ty` by their identifiers, its class that of the module
/// `$module` of the package.
macro_rules! named {
    ($ty:ident in $module:literal { $($variant:ident),+ $(,)? }) => {
        impl Member for $ty {
            const MODULE: &'static str = $module;
            const CLASS: &'static str = stringify!($ty);
            const NAMES: &'static [&'static str] = &[$(stringify!($variant)),+];
            const VALUES: &'static [Self] = &[$($ty::$variant),+];
            fn name(self) -> &'static str {
                match self {
                    $($ty::$variant => stringify!($variant)),+
                }
            }
        }
    };
}

named!(OperationKind in "symcrys" {
    Identity, Inversion, Rotation, Rotoinversion, Reflection,
});
named!(Sense in "symcrys" { Plus, Minus });
named!(AffineOperationKind in "symcrys" {
    Identity, Translation, Rotation, ScrewRotation, Inversion, Rotoinversion, Reflection,
    GlideReflection,
});
named!(SymmetryElementKind in "symcrys" {
    Mirror, Glide, Rotation, Screw, Rotoinversion, Centre,
});
named!(TensorProperty in "symcrys" { Pyroelectric, Ferroaxial, Gyrotropic, Piezoelectric });
named!(MagneticTensorProperty in "symcrys" {
    Pyroelectric, Ferroaxial, Gyrotropic, Piezoelectric, Ferrotoroidic, Ferromagnetic,
    Magnetoelectric, Piezomagnetic,
});
named!(TensorKind in "symcrys" { Polar, Axial });
named!(TensorRank in "symcrys" { Zero, One, Two, Three, Four });
named!(IntrinsicSymmetry in "symcrys" {
    General, SymmetricFirstPair, SymmetricLastPair, TotallySymmetric, Antisymmetric,
    SymmetricPairs, SymmetricPairsExchangeable,
});
named!(TimeParity in "symcrys" { Even, Odd });
named!(VoigtFactor in "symcrys" { One, Two });
named!(CrystalSystem in "symcrys.crystal_classes" {
    Triclinic, Monoclinic, Orthorhombic, Tetragonal, Trigonal, Hexagonal, Cubic,
});
named!(CrystalFamily in "symcrys.crystal_classes" {
    Triclinic, Monoclinic, Orthorhombic, Tetragonal, Hexagonal, Cubic,
});
named!(CrystalFormType in "symcrys.crystal_classes" {
    Pedion, Pinacoid, Sphenoid, RhombicDisphenoid, RhombicPyramid, RhombicPrism,
    RhombicDipyramid, TetragonalPyramid, TetragonalDisphenoid, TetragonalPrism,
    TetragonalTrapezohedron, DitetragonalPyramid, TetragonalScalenohedron, TetragonalDipyramid,
    DitetragonalPrism, DitetragonalDipyramid, TrigonalPyramid, TrigonalPrism,
    TrigonalTrapezohedron, DitrigonalPyramid, Rhombohedron, DitrigonalPrism, HexagonalPyramid,
    TrigonalDipyramid, HexagonalPrism, DitrigonalScalenohedron, HexagonalTrapezohedron,
    DihexagonalPyramid, DitrigonalDipyramid, DihexagonalPrism, HexagonalDipyramid,
    DihexagonalDipyramid, Tetrahedron, Cube, Octahedron, PentagonTritetrahedron,
    PentagonDodecahedron, TetragonTritetrahedron, TrigonTritetrahedron, RhombDodecahedron,
    Didodecahedron, TrigonTrioctahedron, TetragonTrioctahedron, PentagonTrioctahedron,
    Hexatetrahedron, Tetrahexahedron, Hexaoctahedron,
});
named!(HhlCondition in "symcrys.crystal_classes" { HSmaller, HLarger });
named!(PlaneCrystalFamily in "symcrys.plane_point_groups" {
    Oblique, Rectangular, Square, Hexagonal,
});
named!(PlaneCrystalFormType in "symcrys.plane_point_groups" {
    SingleEdge, PairOfParallelEdges, PairOfEdges, Rhomb, Square, Ditetragon, Trigon, Ditrigon,
    Hexagon, Dihexagon,
});
named!(PlaneCrystalSystem in "symcrys.plane_point_groups" {
    Oblique, Rectangular, Square, Hexagonal,
});
named!(LineCrystalFormType in "symcrys.line_point_groups" { Pedion, Pinacoid });
named!(AxialSystem in "symcrys.lattices" { Hexagonal, Rhombohedral });
named!(UniqueAxis in "symcrys.lattices" { A, B, C });
named!(LatticeSystem in "symcrys.lattices" {
    Triclinic, Monoclinic, Orthorhombic, Tetragonal, Hexagonal, Rhombohedral, Cubic,
});
named!(PlaneLatticeSystem in "symcrys.lattices" { Oblique, Rectangular, Square, Hexagonal });
named!(PlaneBravaisLattice in "symcrys.lattices" { Mp, Op, Oc, Tp, Hp });
named!(BravaisLattice in "symcrys.lattices" {
    AP, MP, MS, OP, OS, OI, OF, TP, TI, HP, HR, CP, CI, CF,
});
named!(CellAngle in "symcrys.lattices" { Alpha, Beta, Gamma });
named!(CellParameter in "symcrys.lattices" { A, B, C, Alpha, Beta, Gamma });
named!(CellChoice in "symcrys.lattices" { One, Two, Three });
named!(OrthorhombicSetting in "symcrys.lattices" {
    Abc, BaMinusC, Cab, MinusCba, Bca, AMinusCb,
});
named!(RhombohedralSetting in "symcrys.lattices" { Obverse, Reverse });
named!(TripleHexagonalCell in "symcrys.lattices" { R1, R2, R3 });
named!(PrimitiveTetragonalCell in "symcrys.lattices" { Conventional, C1, C2 });
named!(BodyCentredTetragonalCell in "symcrys.lattices" { Conventional, F1, F2, Primitive });
named!(HexagonalCell in "symcrys.lattices" {
    Conventional, C1, C2, C3, H1, H2, H3, D1, D2,
});
named!(CentredCubicCell in "symcrys.lattices" { Conventional, Primitive });

/// The members of a list of a result as a `list` of the members of the layer.
pub(crate) fn members<'py, T: Member>(py: Python<'py>, values: &[T]) -> Result<Bound<'py, PyAny>> {
    list(py, values.iter().copied(), |v| v.object(py))
}

/// The variant named `name` of the enumeration `T`, which the layer passes (the name of one of
/// its members).
fn variant<T: Member>(name: &str) -> PyResult<T> {
    T::NAMES
        .iter()
        .position(|&n| n == name)
        .map(|i| T::VALUES[i])
        .ok_or_else(|| PyTypeError::new_err(format!("no member of {}: {name}", T::CLASS)))
}

/// Runs `$body` with `$T` the enumeration named `$type`, the name of its class, among those with
/// a text form; the enumerations are listed here once.
macro_rules! by_read_type {
    ($type:expr, |$T:ident| $body:expr) => {
        match $type {
            "TensorProperty" => {
                type $T = TensorProperty;
                $body
            }
            "MagneticTensorProperty" => {
                type $T = MagneticTensorProperty;
                $body
            }
            "TensorKind" => {
                type $T = TensorKind;
                $body
            }
            "IntrinsicSymmetry" => {
                type $T = IntrinsicSymmetry;
                $body
            }
            "TimeParity" => {
                type $T = TimeParity;
                $body
            }
            "CrystalFormType" => {
                type $T = CrystalFormType;
                $body
            }
            "HhlCondition" => {
                type $T = HhlCondition;
                $body
            }
            "CrystalSystem" => {
                type $T = CrystalSystem;
                $body
            }
            "CrystalFamily" => {
                type $T = CrystalFamily;
                $body
            }
            "PlaneCrystalFormType" => {
                type $T = PlaneCrystalFormType;
                $body
            }
            "PlaneCrystalSystem" => {
                type $T = PlaneCrystalSystem;
                $body
            }
            "PlaneCrystalFamily" => {
                type $T = PlaneCrystalFamily;
                $body
            }
            "LineCrystalFormType" => {
                type $T = LineCrystalFormType;
                $body
            }
            "LatticeSystem" => {
                type $T = LatticeSystem;
                $body
            }
            "PlaneLatticeSystem" => {
                type $T = PlaneLatticeSystem;
                $body
            }
            "OperationKind" => {
                type $T = OperationKind;
                $body
            }
            "AffineOperationKind" => {
                type $T = AffineOperationKind;
                $body
            }
            "SymmetryElementKind" => {
                type $T = SymmetryElementKind;
                $body
            }
            "Sense" => {
                type $T = Sense;
                $body
            }
            "TripleHexagonalCell" => {
                type $T = TripleHexagonalCell;
                $body
            }
            "PrimitiveTetragonalCell" => {
                type $T = PrimitiveTetragonalCell;
                $body
            }
            "BodyCentredTetragonalCell" => {
                type $T = BodyCentredTetragonalCell;
                $body
            }
            "HexagonalCell" => {
                type $T = HexagonalCell;
                $body
            }
            "CentredCubicCell" => {
                type $T = CentredCubicCell;
                $body
            }
            "AxialSystem" => {
                type $T = AxialSystem;
                $body
            }
            "UniqueAxis" => {
                type $T = UniqueAxis;
                $body
            }
            "PlaneBravaisLattice" => {
                type $T = PlaneBravaisLattice;
                $body
            }
            "BravaisLattice" => {
                type $T = BravaisLattice;
                $body
            }
            "CellAngle" => {
                type $T = CellAngle;
                $body
            }
            "CellParameter" => {
                type $T = CellParameter;
                $body
            }
            "CellChoice" => {
                type $T = CellChoice;
                $body
            }
            "OrthorhombicSetting" => {
                type $T = OrthorhombicSetting;
                $body
            }
            "RhombohedralSetting" => {
                type $T = RhombohedralSetting;
                $body
            }
            other => Err(PyTypeError::new_err(format!(
                "no enumeration with a text form: {other}"
            ))),
        }
    };
}

/// Runs `$body` with `$T` the enumeration named `$type`, the name of its class, among those with
/// an order.
macro_rules! by_ordered_type {
    ($type:expr, |$T:ident| $body:expr) => {
        match $type {
            "CrystalSystem" => {
                type $T = CrystalSystem;
                $body
            }
            "CrystalFamily" => {
                type $T = CrystalFamily;
                $body
            }
            "CrystalFormType" => {
                type $T = CrystalFormType;
                $body
            }
            "PlaneCrystalFamily" => {
                type $T = PlaneCrystalFamily;
                $body
            }
            "PlaneCrystalFormType" => {
                type $T = PlaneCrystalFormType;
                $body
            }
            "PlaneCrystalSystem" => {
                type $T = PlaneCrystalSystem;
                $body
            }
            "LineCrystalFormType" => {
                type $T = LineCrystalFormType;
                $body
            }
            "LatticeSystem" => {
                type $T = LatticeSystem;
                $body
            }
            "PlaneLatticeSystem" => {
                type $T = PlaneLatticeSystem;
                $body
            }
            "SymmetryElementKind" => {
                type $T = SymmetryElementKind;
                $body
            }
            "TensorRank" => {
                type $T = TensorRank;
                $body
            }
            "CellAngle" => {
                type $T = CellAngle;
                $body
            }
            "CellParameter" => {
                type $T = CellParameter;
                $body
            }
            other => Err(PyTypeError::new_err(format!(
                "no enumeration with an order: {other}"
            ))),
        }
    };
}

/// Runs `$body` with `$T` the enumeration named `$type`, the name of its class, among those with
/// a default member (`Default`).
macro_rules! by_default_type {
    ($type:expr, |$T:ident| $body:expr) => {
        match $type {
            "UniqueAxis" => {
                type $T = UniqueAxis;
                $body
            }
            "CellChoice" => {
                type $T = CellChoice;
                $body
            }
            "OrthorhombicSetting" => {
                type $T = OrthorhombicSetting;
                $body
            }
            "RhombohedralSetting" => {
                type $T = RhombohedralSetting;
                $body
            }
            "TripleHexagonalCell" => {
                type $T = TripleHexagonalCell;
                $body
            }
            "PrimitiveTetragonalCell" => {
                type $T = PrimitiveTetragonalCell;
                $body
            }
            "BodyCentredTetragonalCell" => {
                type $T = BodyCentredTetragonalCell;
                $body
            }
            "HexagonalCell" => {
                type $T = HexagonalCell;
                $body
            }
            "CentredCubicCell" => {
                type $T = CentredCubicCell;
                $body
            }
            other => Err(PyTypeError::new_err(format!(
                "no enumeration with a default member: {other}"
            ))),
        }
    };
}

/// The name of the member of the enumeration `type_` (the name of its class) that the crate
/// reads in `text` (`FromStr`): the member that the constructor of the class gives for `text`,
/// refused as the crate refuses the text, the operation named as the class (a constructor,
/// rule X).
#[pyfunction]
pub(crate) fn read_member(type_: &str, value: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    by_read_type!(type_, |T| {
        let operation = T::CLASS;
        let text = text(value, Place::argument(operation, "text"))?;
        Ok(text.parse::<T>().of(operation)?.name())
    })
}

/// The name of the default member of the enumeration `type_` (the name of its class), the
/// crate's `Default`: `default()` of the class.
#[pyfunction]
pub(crate) fn member_default(type_: &str) -> PyResult<&'static str> {
    by_default_type!(type_, |T| Ok(T::default().name()))
}

/// The crate's order of the members named `a` and `b` of the enumeration `type_`: -1, 0 or 1
/// (`<`, `<=`, `>`, `>=` of the class).
#[pyfunction]
pub(crate) fn member_compare(type_: &str, a: &str, b: &str) -> PyResult<i32> {
    by_ordered_type!(type_, |T| {
        Ok(match variant::<T>(a)?.cmp(&variant::<T>(b)?) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })
    })
}

/// The functions of the methods of the enumerations: `$f(x)` of the member named `x` of `$ty`,
/// `|$v| $body` its result as an object of Python.
macro_rules! member_functions {
    ($($(#[$doc:meta])* $f:ident($ty:ident) |$py:ident, $v:ident| $body:expr;)*) => {$(
        $(#[$doc])*
        #[pyfunction]
        pub(crate) fn $f<'py>($py: Python<'py>, x: &str) -> PyResult<Bound<'py, PyAny>> {
            let $v = variant::<$ty>(x)?;
            Ok($body?)
        }
    )*};
}

member_functions! {
    /// `CrystalSystem.crystal_family()`.
    crystal_system_crystal_family(CrystalSystem) |py, x| x.crystal_family().object(py);
    /// `CrystalSystem.lattice_systems()`.
    crystal_system_lattice_systems(CrystalSystem) |py, x| members(py, x.lattice_systems());
    /// `PlaneCrystalSystem.crystal_family()`.
    plane_crystal_system_crystal_family(PlaneCrystalSystem) |py, x| x.crystal_family().object(py);
    /// `CrystalFamily.symbol()`.
    crystal_family_symbol(CrystalFamily) |py, x| object(py, x.symbol());
    /// `PlaneCrystalFamily.symbol()`.
    plane_crystal_family_symbol(PlaneCrystalFamily) |py, x| object(py, x.symbol());
    /// `PlaneCrystalSystem.lattice_systems()`.
    plane_crystal_system_lattice_systems(PlaneCrystalSystem) |py, x| {
        members(py, x.lattice_systems())
    };
    /// `CrystalFormType.names()`.
    crystal_form_type_names(CrystalFormType) |py, x| object(py, x.names().to_vec());
    /// `CrystalFormType.faces()`.
    crystal_form_type_faces(CrystalFormType) |py, x| object(py, x.faces());
    /// `CrystalFormType.eigensymmetry()`.
    crystal_form_type_eigensymmetry(CrystalFormType) |py, x| eigensymmetry(py, x.eigensymmetry());
    /// `CrystalFormType.hhl_condition()`.
    crystal_form_type_hhl_condition(CrystalFormType) |py, x| match x.hhl_condition() {
        Some(c) => c.object(py),
        None => Ok(py.None().into_bound(py)),
    };
    /// `PlaneCrystalFormType.names()`.
    plane_crystal_form_type_names(PlaneCrystalFormType) |py, x| object(py, x.names().to_vec());
    /// `PlaneCrystalFormType.edges()`.
    plane_crystal_form_type_edges(PlaneCrystalFormType) |py, x| object(py, x.edges());
    /// `PlaneCrystalFormType.eigensymmetry()`.
    plane_crystal_form_type_eigensymmetry(PlaneCrystalFormType) |py, x| {
        x.eigensymmetry().object(py)
    };
    /// `LineCrystalFormType.names()`.
    line_crystal_form_type_names(LineCrystalFormType) |py, x| object(py, x.names().to_vec());
    /// `LineCrystalFormType.faces()`.
    line_crystal_form_type_faces(LineCrystalFormType) |py, x| object(py, x.faces());
    /// `LineCrystalFormType.eigensymmetry()`.
    line_crystal_form_type_eigensymmetry(LineCrystalFormType) |py, x| {
        x.eigensymmetry().object(py)
    };
    /// `UniqueAxis.letter()`.
    unique_axis_letter(UniqueAxis) |py, x| object(py, x.letter().to_string());
    /// `LatticeSystem.holohedry()`.
    lattice_system_holohedry(LatticeSystem) |py, x| x.holohedry().object(py);
    /// `PlaneLatticeSystem.holohedry()`.
    plane_lattice_system_holohedry(PlaneLatticeSystem) |py, x| x.holohedry().object(py);
    /// `PlaneBravaisLattice.symbol()`.
    plane_bravais_lattice_symbol(PlaneBravaisLattice) |py, x| object(py, x.symbol());
    /// `PlaneBravaisLattice.is_centred()`.
    plane_bravais_lattice_is_centred(PlaneBravaisLattice) |py, x| object(py, x.is_centred());
    /// `LatticeSystem.bravais_lattices()`.
    lattice_system_bravais_lattices(LatticeSystem) |py, x| members(py, x.bravais_lattices());
    /// `PlaneLatticeSystem.bravais_lattices()`.
    plane_lattice_system_bravais_lattices(PlaneLatticeSystem) |py, x| {
        members(py, x.bravais_lattices())
    };
    /// `BravaisLattice.symbol()`.
    bravais_lattice_symbol(BravaisLattice) |py, x| object(py, x.symbol());
    /// `BravaisLattice.is_centred()`.
    bravais_lattice_is_centred(BravaisLattice) |py, x| object(py, x.is_centred());
    /// `BravaisLattice.conventional_cell()`.
    bravais_lattice_conventional_cell(BravaisLattice) |py, x| {
        lattice_cell_object(py, x.conventional_cell())
    };
    /// `CellAngle.symbol()`.
    cell_angle_symbol(CellAngle) |py, x| object(py, x.symbol());
    /// `CellParameter.symbol()`.
    cell_parameter_symbol(CellParameter) |py, x| object(py, x.symbol());
    /// `CellChoice.number()`.
    cell_choice_number(CellChoice) |py, x| object(py, x.number());
    /// `OrthorhombicSetting.basis()`.
    orthorhombic_setting_basis(OrthorhombicSetting) |py, x| matrix_result(py, &x.basis());
    /// `OrthorhombicSetting.symbol()`.
    orthorhombic_setting_symbol(OrthorhombicSetting) |py, x| object(py, x.symbol());
    /// `TensorRank.number()`.
    tensor_rank_number(TensorRank) |py, x| object(py, x.number());
    /// `TensorProperty.spec()`.
    tensor_property_spec(TensorProperty) |py, x| TensorSpec::result(py, x.spec());
    /// `MagneticTensorProperty.spec()`.
    magnetic_tensor_property_spec(MagneticTensorProperty) |py, x| {
        MagneticTensorSpec::result(py, x.spec())
    };
    /// `MagneticTensorProperty.voigt_factors()`.
    magnetic_tensor_property_voigt_factors(MagneticTensorProperty) |py, x| match x.voigt_factors() {
        Some(factors) => members(py, factors),
        None => Ok(py.None().into_bound(py)),
    };
    /// `VoigtFactor.factor()`.
    voigt_factor_factor(VoigtFactor) |py, x| object(py, x.factor());
}

/// `IntrinsicSymmetry.applies_at(rank)`: whether the intrinsic symmetry named `x` applies at the
/// rank `rank`, a member of `TensorRank`.
#[pyfunction]
pub(crate) fn intrinsic_symmetry_applies_at(x: &str, rank: &Bound<'_, PyAny>) -> PyResult<bool> {
    let place = Place::argument("IntrinsicSymmetry.applies_at", "rank");
    Ok(variant::<IntrinsicSymmetry>(x)?.applies_at(TensorRank::from_py(rank, place)?))
}

/// The name of the member of `TensorRank` that the class makes of `value`: the rank of a number
/// of indices, an `int` (`TryFrom`), which the crate refuses beyond its ranks; a negative number
/// is no number of indices (a `ValueError`); the operation named as the class (a constructor,
/// rule X).
#[pyfunction]
pub(crate) fn tensor_rank_read(value: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    const OPERATION: &str = "TensorRank";
    let n = count(value, Place::argument(OPERATION, "indices"))?;
    Ok(TensorRank::try_from(n).of(OPERATION)?.name())
}

/// The name of the member of `MagneticTensorProperty` that the class makes of `value`: the
/// property that the crate reads in a text (`FromStr`), or the property of a member of
/// `TensorProperty` (`From`); the operation named as the class (a constructor, rule X).
#[pyfunction]
pub(crate) fn magnetic_tensor_property_read(value: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    const OPERATION: &str = "MagneticTensorProperty";
    if value.cast::<pyo3::types::PyString>().is_ok() {
        return read_member(OPERATION, value);
    }
    let properties = value
        .py()
        .import(TensorProperty::MODULE)?
        .getattr(TensorProperty::CLASS)?;
    if !value.get_type().is(&properties) {
        return Err(Refusal::Type(format!(
            "{OPERATION}: value must be a str or a member of TensorProperty, not {}",
            type_name(value)
        ))
        .into());
    }
    let property = TensorProperty::from_py(value, Place::argument(OPERATION, "property"))?;
    Ok(MagneticTensorProperty::from(property).name())
}

/// The name of the member of `CellParameter` that the class makes of `value`: the parameter that
/// the crate reads in a text (`FromStr`), or the parameter of an angle, a member of `CellAngle`
/// (`From`); the operation named as the class (a constructor, rule X).
#[pyfunction]
pub(crate) fn cell_parameter_read(value: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    const OPERATION: &str = "CellParameter";
    if value.cast::<pyo3::types::PyString>().is_ok() {
        return read_member(OPERATION, value);
    }
    let angles = value
        .py()
        .import(CellAngle::MODULE)?
        .getattr(CellAngle::CLASS)?;
    if !value.get_type().is(&angles) {
        return Err(Refusal::Type(format!(
            "{OPERATION}: value must be a str or a member of CellAngle, not {}",
            type_name(value)
        ))
        .into());
    }
    let angle = CellAngle::from_py(value, Place::argument(OPERATION, "angle"))?;
    Ok(CellParameter::from(angle).name())
}

/// The name of the member of `CellChoice` that the class makes of `value`: the cell choice that
/// the crate reads in a text (`FromStr`), or the cell choice of its number, an `int` (`TryFrom`),
/// which the crate reads from 0 to 255, refusing one of no cell choice, and the binding refuses
/// beyond (a `ValueError` that names the numbers of the cell choices); the operation named as the
/// class (a constructor, rule X).
#[pyfunction]
pub(crate) fn cell_choice_read(value: &Bound<'_, PyAny>) -> PyResult<&'static str> {
    const OPERATION: &str = "CellChoice";
    if value.cast::<pyo3::types::PyString>().is_ok() {
        return read_member(OPERATION, value);
    }
    if !is_number(value)? {
        return Err(Refusal::Type(format!(
            "{OPERATION}: value must be a str or an int, not {}",
            type_name(value)
        ))
        .into());
    }
    let place = Place::argument(OPERATION, "number");
    let n = integer(value, place)?;
    let number = u8::try_from(n).map_err(|_| {
        Refusal::Value(format!(
            "{OPERATION}: {place} is {n}, where the cell choices are numbered 1, 2 and 3"
        ))
    })?;
    Ok(CellChoice::try_from(number).of(OPERATION)?.name())
}

/// The class `Eigensymmetry` of the layer.
fn eigensymmetry_class(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("symcrys.crystal_classes")?
        .getattr("Eigensymmetry")
}

/// An eigensymmetry of the crate as the class of its variant in the layer (rule D).
pub(crate) fn eigensymmetry(py: Python<'_>, value: Eigensymmetry) -> Result<Bound<'_, PyAny>> {
    let class = eigensymmetry_class(py)?;
    Ok(match value {
        Eigensymmetry::Class(c) => class.getattr("Class")?.call1((c.object(py)?,))?,
        Eigensymmetry::Cone => class.getattr("Cone")?.call0()?,
        Eigensymmetry::Cylinder => class.getattr("Cylinder")?.call0()?,
    })
}

/// The eigensymmetry of the crate that an object of a variant of the class `Eigensymmetry` of
/// the layer holds, its crystal class read as a caller's (`Eigensymmetry.Class(crystal_class)`).
fn eigensymmetry_of(value: &Bound<'_, PyAny>) -> Result<Eigensymmetry> {
    const OPERATION: &str = "Eigensymmetry";
    let name = value.get_type().qualname()?.to_string();
    Ok(match name.as_str() {
        "Eigensymmetry.Class" => {
            let place = Place::argument(OPERATION, "crystal_class");
            Eigensymmetry::Class(Key::from_py(&value.getattr("crystal_class")?, place)?)
        }
        "Eigensymmetry.Cone" => Eigensymmetry::Cone,
        "Eigensymmetry.Cylinder" => Eigensymmetry::Cylinder,
        _ => {
            return Err(Refusal::Type(format!(
                "{OPERATION}: a variant of Eigensymmetry, not {name}"
            )));
        }
    })
}

/// The crate's text of an eigensymmetry (`Display`): `str()` of a variant of `Eigensymmetry`.
#[pyfunction]
pub(crate) fn eigensymmetry_text(value: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(eigensymmetry_of(value)?.to_string())
}

/// The crate's hash of an eigensymmetry: `hash()` of a variant of `Eigensymmetry`, equal for equal
/// eigensymmetries.
#[pyfunction]
pub(crate) fn eigensymmetry_hash(value: &Bound<'_, PyAny>) -> PyResult<u64> {
    Ok(hashed(&eigensymmetry_of(value)?))
}

/// The eigensymmetry that the crate reads in `text` (`FromStr`): `Eigensymmetry.parse(text)`.
#[pyfunction]
pub(crate) fn eigensymmetry_read<'py>(
    py: Python<'py>,
    value: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    const OPERATION: &str = "Eigensymmetry.parse";
    let text = text(value, Place::argument(OPERATION, "text"))?;
    Ok(eigensymmetry(
        py,
        text.parse::<Eigensymmetry>().of(OPERATION)?,
    )?)
}

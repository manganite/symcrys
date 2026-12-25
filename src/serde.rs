//! `Serialize` and `Deserialize` of the public value types, behind the feature `serde`; the forms
//! are described in the documentation of the crate.

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::ser::{self, SerializeSeq, SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};

use crate::basis::{
    BodyCentredTetragonalCell, BravaisLattice, CellAngle, CellChoice, CellParameter,
    CentredCubicCell, CoordinateChange, Coordinates, HexagonalCell, Hkl, LatticeBasis,
    OrthorhombicSetting, PlaneBravaisLattice, PrimitiveTetragonalCell, RhombohedralSetting,
    TripleHexagonalCell, UniqueAxis, Uvw,
};
use crate::cartesian::{CartesianGroup, CartesianOp, OrthogonalMatrix};
use crate::catalogue::{
    AxialSystem, CrystalFamily, CrystalSystem, HhlCondition, LatticeSystem, PlaneCrystalFamily,
    PlaneCrystalSystem, PlaneLatticeSystem,
};
use crate::catalogue::{
    BlackWhitePointGroup, CatalogueKey, CrystalClass, CrystalFormType, Eigensymmetry, FriezeGroup,
    LineCrystalFormType, LineGroup, LinePointGroup, MagneticPointGroup, PlaneCrystalFormType,
    PlaneGroup, PlanePointGroup, Setting, sealed, select,
};
use crate::group::AffineGroup;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{
    AffineOp, SymOp, TimeReversal, TranslationPart, is_affine, is_magnetic, no_translation,
    reverses, time_reversal_from,
};
use crate::tensor::{
    IntrinsicSymmetry, MagneticTensorProperty, MagneticTensorSpec, Tensor, TensorKind,
    TensorProperty, TensorRank, TensorSpec, TimeParity,
};
use crate::{
    AffineOperationKind, Hkil, OperationDescription, OperationKind, Sense, SymbolicDirection,
    SymbolicIndex, SymbolicIndices, SymmetryElementKind, Uvtw,
};
use crate::{Operations, Tolerance, ToleranceKind};

/// The value that `make` makes for the deserialization of a type, an error of the crate named
/// `operation`, the deserialization the caller called, `<Type>::deserialize`, whatever `make`
/// calls inside.
fn made<T, E: de::Error>(
    operation: &'static str,
    make: impl FnOnce() -> crate::error::Result<T>,
) -> Result<T, E> {
    crate::error::named(operation, make).map_err(E::custom)
}

/// The text form of a value, refused where it would not be read back as the same value (a value
/// with public fields that no symbol writes, an integer that the text form does not read).
fn written<T, S>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    T: fmt::Display + FromStr + PartialEq + fmt::Debug,
    S: Serializer,
{
    let text = value.to_string();
    if text.parse::<T>().ok().as_ref() == Some(value) {
        serializer.serialize_str(&text)
    } else {
        Err(ser::Error::custom(format_args!(
            "{value:?} has no text form that is read back as it: `{text}` is not"
        )))
    }
}

/// The text form of a type, written by `Display` and read by `FromStr`. Each type is named, as
/// Rust admits no impl of a trait of another crate for every type of a bound (E0210).
macro_rules! text {
    ($($t:ty),* $(,)?) => {$(
        impl Serialize for $t {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                written(self, serializer)
            }
        }

        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                made(concat!(stringify!($t), "::deserialize"), || text.parse())
            }
        }
    )*};
}

text!(
    CrystalClass,
    MagneticPointGroup,
    BlackWhitePointGroup,
    PlaneGroup,
    PlanePointGroup,
    FriezeGroup,
    LinePointGroup,
    LineGroup,
    CrystalFormType,
    PlaneCrystalFormType,
    LineCrystalFormType,
    Eigensymmetry,
    BravaisLattice,
    PlaneBravaisLattice,
    CellAngle,
    CellChoice,
    CellParameter,
    HhlCondition,
    Hkil,
    Uvtw,
    OrthorhombicSetting,
    RhombohedralSetting,
    UniqueAxis,
    AxialSystem,
    CrystalSystem,
    PlaneCrystalSystem,
    CrystalFamily,
    PlaneCrystalFamily,
    LatticeSystem,
    PlaneLatticeSystem,
    OperationKind,
    AffineOperationKind,
    SymmetryElementKind,
    Sense,
    TripleHexagonalCell,
    PrimitiveTetragonalCell,
    BodyCentredTetragonalCell,
    HexagonalCell,
    CentredCubicCell,
    Rational,
    TensorKind,
    TimeParity,
    IntrinsicSymmetry,
    TensorProperty,
    MagneticTensorProperty,
);

/// The text form of a type generic in the dimension, each named as in [`text!`].
macro_rules! text_n {
    ($($t:ident),* $(,)?) => {$(
        impl<const N: usize> Serialize for $t<N>
        where
            $t<N>: fmt::Display + FromStr + PartialEq + fmt::Debug,
        {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                written(self, serializer)
            }
        }

        impl<'de, const N: usize> Deserialize<'de> for $t<N>
        where
            $t<N>: FromStr<Err = crate::Error>,
        {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                made(concat!(stringify!($t), "::deserialize"), || text.parse())
            }
        }
    )*};
}

text_n!(
    Uvw,
    Hkl,
    Coordinates,
    SymbolicIndex,
    SymbolicIndices,
    SymbolicDirection,
    OperationDescription
);

// --- matrices and vectors ------------------------------------------------------------------------

impl<T: Serialize + Copy, const N: usize> Serialize for Vector<T, N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(N))?;
        for x in self.components() {
            seq.serialize_element(x)?;
        }
        seq.end()
    }
}

impl<T: Serialize + Copy, const N: usize> Serialize for Matrix<T, N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(N))?;
        for row in self.rows() {
            seq.serialize_element(&row[..])?;
        }
        seq.end()
    }
}

/// A list of exactly `N` elements.
struct Exactly<T, const N: usize>(PhantomData<T>);

impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for Exactly<T, N> {
    type Value = [T; N];

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a list of {N} elements")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut items = Vec::with_capacity(N);
        while let Some(x) = seq.next_element()? {
            if items.len() == N {
                return Err(de::Error::invalid_length(N + 1, &self));
            }
            items.push(x);
        }
        items
            .try_into()
            .map_err(|v: Vec<T>| de::Error::invalid_length(v.len(), &self))
    }
}

/// An array of any length `N`, as a list of exactly `N` elements: for a field
/// `#[serde(with = "crate::serde::array")]`.
pub(crate) mod array {
    use super::{Deserialize, Deserializer, Serialize, Serializer, exactly};

    pub(crate) fn serialize<S: Serializer, T: Serialize, const N: usize>(
        array: &[T; N],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        array[..].serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>, T: Deserialize<'de>, const N: usize>(
        deserializer: D,
    ) -> Result<[T; N], D::Error> {
        exactly(deserializer)
    }
}

fn exactly<'de, D: Deserializer<'de>, T: Deserialize<'de>, const N: usize>(
    deserializer: D,
) -> Result<[T; N], D::Error> {
    deserializer.deserialize_seq(Exactly::<T, N>(PhantomData))
}

/// The rows of a matrix, `N` lists of `N`.
struct Rows<T, const N: usize>([[T; N]; N]);

impl<'de, T: Deserialize<'de>, const N: usize> Deserialize<'de> for Rows<T, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let rows: [Row<T, N>; N] = exactly(deserializer)?;
        Ok(Self(rows.map(|r| r.0)))
    }
}

/// One row of a matrix, `N` elements.
struct Row<T, const N: usize>([T; N]);

impl<'de, T: Deserialize<'de>, const N: usize> Deserialize<'de> for Row<T, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        exactly(deserializer).map(Self)
    }
}

impl<'de, T: Deserialize<'de> + Copy, const N: usize> Deserialize<'de> for Vector<T, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        exactly(deserializer).map(Self::new)
    }
}

impl<'de, T: Deserialize<'de> + Copy, const N: usize> Deserialize<'de> for Matrix<T, N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Rows::deserialize(deserializer).map(|r| Self::new(r.0))
    }
}

// --- settings, ranks and tolerances --------------------------------------------------------------

/// A setting of every family with settings (only such a family has a value of `Setting<K>`): its
/// key and its number, counted from 1. Writing it needs the key and the number only; reading it
/// needs the settings of the family too, to refuse a number of no setting.
impl<K: CatalogueKey + Serialize> Serialize for Setting<K> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("Setting", 2)?;
        s.serialize_field("key", &self.key())?;
        s.serialize_field("setting", &self.number())?;
        s.end()
    }
}

impl<'de, K> Deserialize<'de> for Setting<K>
where
    K: CatalogueKey + sealed::Operations + Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw<K> {
            key: K,
            setting: usize,
        }
        let raw = Raw::<K>::deserialize(deserializer)?;
        // The number is that of a setting of the key, as the `setting` of each family reads it.
        made("Setting::deserialize", || {
            select(K::settings_of(raw.key), raw.setting)
        })
    }
}

impl Serialize for TensorRank {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.number() as u64)
    }
}

impl<'de> Deserialize<'de> for TensorRank {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let n = usize::deserialize(deserializer)?;
        made("TensorRank::deserialize", || Self::try_from(n))
    }
}

impl<K: ToleranceKind> Serialize for Tolerance<K> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self.value())
    }
}

impl<'de, K: ToleranceKind> Deserialize<'de> for Tolerance<K> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = f64::deserialize(deserializer)?;
        made("Tolerance::deserialize", || Self::new(value))
    }
}

// --- lattices, changes of coordinates and operations ---------------------------------------------

impl<const N: usize> Serialize for LatticeBasis<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.basis().serialize(serializer)
    }
}

impl<'de, const N: usize> Deserialize<'de> for LatticeBasis<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let basis = Matrix::<f64, N>::deserialize(deserializer)?;
        made("LatticeBasis::deserialize", || Self::new(basis))
    }
}

impl<const N: usize> Serialize for CoordinateChange<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("CoordinateChange", 2)?;
        s.serialize_field("linear_part", self.linear_part())?;
        s.serialize_field("origin_shift", self.origin_shift())?;
        s.end()
    }
}

impl<'de, const N: usize> Deserialize<'de> for CoordinateChange<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw<const N: usize> {
            linear_part: Matrix<Rational, N>,
            origin_shift: Vector<Rational, N>,
        }
        let raw = Raw::<N>::deserialize(deserializer)?;
        made("CoordinateChange::deserialize", || {
            Self::new(raw.linear_part, raw.origin_shift)
        })
    }
}

impl<const N: usize, T, W> Serialize for SymOp<N, T, W>
where
    T: TimeReversal,
    W: TranslationPart<N> + Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let affine = is_affine::<N, W>();
        let magnetic = is_magnetic::<T>();
        let fields = 1 + usize::from(affine) + usize::from(magnetic);
        let mut s = serializer.serialize_struct("SymOp", fields)?;
        s.serialize_field("linear_part", self.linear_part())?;
        if affine {
            s.serialize_field("translation_part", self.translation_part())?;
        }
        if magnetic {
            s.serialize_field("time_reversal", &reverses(self.time_reversal()))?;
        }
        s.end()
    }
}

impl<'de, const N: usize, T, W> Deserialize<'de> for SymOp<N, T, W>
where
    T: TimeReversal,
    W: TranslationPart<N> + Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields, bound = "Part<N, W>: Deserialize<'de>")]
        struct Raw<const N: usize, W> {
            linear_part: Matrix<i64, N>,
            #[serde(default, deserialize_with = "present")]
            translation_part: Option<Part<N, W>>,
            #[serde(default, deserialize_with = "present")]
            time_reversal: Option<bool>,
        }
        let raw = Raw::<N, W>::deserialize(deserializer)?;
        let translation = match raw.translation_part {
            Some(Part(w)) => w,
            None if is_affine::<N, W>() => {
                return Err(de::Error::missing_field("translation_part"));
            }
            None => no_translation(),
        };
        let time_reversal = time_reversal::<T, D::Error>(raw.time_reversal)?;
        made("SymOp::deserialize", || {
            Self::new(raw.linear_part, translation, time_reversal)
        })
    }
}

/// A field that is there, whatever its value: `null` is read as the field's type reads it, not as
/// its absence.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// The translation part of an affine operation; a point operation refuses one.
struct Part<const N: usize, W>(W);

impl<'de, const N: usize, W: TranslationPart<N> + Deserialize<'de>> Deserialize<'de>
    for Part<N, W>
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if is_affine::<N, W>() {
            W::deserialize(deserializer).map(Self)
        } else {
            de::IgnoredAny::deserialize(deserializer)?;
            Err(de::Error::custom(
                "a point operation has no translation part `translation_part`",
            ))
        }
    }
}

/// The time-reversal part as it was read: a flag for a magnetic operation, which it needs, and
/// none for an operation without time reversal, which refuses one.
fn time_reversal<T: TimeReversal, E: de::Error>(flag: Option<bool>) -> Result<T, E> {
    match (is_magnetic::<T>(), flag) {
        (true, None) => Err(E::missing_field("time_reversal")),
        (false, Some(_)) => Err(E::custom(
            "an operation without time reversal has no field `time_reversal`",
        )),
        (_, flag) => Ok(time_reversal_from(flag.unwrap_or(false))
            .expect("a magnetic part takes either flag, a part without time reversal none")),
    }
}

impl<const N: usize, T: TimeReversal> Serialize for CartesianOp<N, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let magnetic = is_magnetic::<T>();
        let mut s = serializer.serialize_struct("CartesianOp", 1 + usize::from(magnetic))?;
        s.serialize_field("matrix", self.matrix())?;
        if magnetic {
            s.serialize_field("time_reversal", &reverses(self.time_reversal()))?;
        }
        s.end()
    }
}

impl<'de, const N: usize, T: TimeReversal> Deserialize<'de> for CartesianOp<N, T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw<const N: usize> {
            matrix: Matrix<f64, N>,
            #[serde(default, deserialize_with = "present")]
            time_reversal: Option<bool>,
        }
        let raw = Raw::<N>::deserialize(deserializer)?;
        let time_reversal = time_reversal::<T, D::Error>(raw.time_reversal)?;
        made("CartesianOp::deserialize", || {
            Self::new(raw.matrix, time_reversal)
        })
    }
}

// --- groups --------------------------------------------------------------------------------------

impl<const N: usize> Serialize for AffineGroup<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.operations().serialize(serializer)
    }
}

impl<'de, const N: usize> Deserialize<'de> for AffineGroup<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let operations = Vec::<AffineOp<N>>::deserialize(deserializer)?;
        made("AffineGroup::deserialize", || Self::new(&operations))
    }
}

impl<const N: usize, T: TimeReversal> Serialize for CartesianGroup<N, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("CartesianGroup", 2)?;
        s.serialize_field("operations", self.operations())?;
        s.serialize_field("tolerance", &self.tolerance())?;
        s.end()
    }
}

impl<'de, const N: usize, T: TimeReversal> Deserialize<'de> for CartesianGroup<N, T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields, bound = "")]
        struct Raw<const N: usize, T: TimeReversal> {
            operations: Vec<CartesianOp<N, T>>,
            tolerance: Tolerance<Operations>,
        }
        let raw = Raw::<N, T>::deserialize(deserializer)?;
        made("CartesianGroup::deserialize", || {
            Self::new_with(&raw.operations, raw.tolerance)
        })
    }
}

impl<const N: usize> Serialize for OrthogonalMatrix<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.matrix().serialize(serializer)
    }
}

impl<'de, const N: usize> Deserialize<'de> for OrthogonalMatrix<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let matrix = Matrix::<f64, N>::deserialize(deserializer)?;
        made("OrthogonalMatrix::deserialize", || {
            Self::new_with(matrix, Tolerance::widest())
        })
    }
}

// --- tensors -------------------------------------------------------------------------------------

impl Serialize for TensorSpec {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("TensorSpec", 3)?;
        s.serialize_field("rank", &self.rank())?;
        s.serialize_field("kind", &self.kind())?;
        s.serialize_field("intrinsic_symmetry", &self.intrinsic_symmetry())?;
        s.end()
    }
}

impl<'de> Deserialize<'de> for TensorSpec {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            rank: TensorRank,
            kind: TensorKind,
            intrinsic_symmetry: IntrinsicSymmetry,
        }
        let raw = Raw::deserialize(deserializer)?;
        made("TensorSpec::deserialize", || {
            Self::new(raw.rank, raw.kind, raw.intrinsic_symmetry)
        })
    }
}

impl Serialize for MagneticTensorSpec {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("MagneticTensorSpec", 2)?;
        s.serialize_field("spec", &self.spec())?;
        s.serialize_field("time_parity", &self.time_parity())?;
        s.end()
    }
}

impl<'de> Deserialize<'de> for MagneticTensorSpec {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            spec: TensorSpec,
            time_parity: TimeParity,
        }
        let raw = Raw::deserialize(deserializer)?;
        Ok(Self::new(raw.spec, raw.time_parity))
    }
}

impl<const N: usize> Serialize for Tensor<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("Tensor", 2)?;
        s.serialize_field("spec", &self.spec())?;
        s.serialize_field("components", self.components())?;
        s.end()
    }
}

impl<'de, const N: usize> Deserialize<'de> for Tensor<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            spec: TensorSpec,
            components: Vec<f64>,
        }
        let raw = Raw::deserialize(deserializer)?;
        made("Tensor::deserialize", || {
            Self::of_form(raw.spec, raw.components.into())
        })
    }
}

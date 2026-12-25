//! The property tensors for the classes and namespaces of the layer in TypeScript
//! (`crates/MAPPING.md`, "Tensors"): the enumerations of rule E by the names of their variants and
//! their functions; the specifications, values of plain fields that pass the boundary with each
//! question and that the crate reads and checks again; the form of a tensor under a group, a
//! result of flat data; and `Tensor`, which the crate checks within a tolerance when it is made
//! and which the native module holds (rule Q), released by the garbage collector of JavaScript.
//! Every answer is the crate's.

use symcrys::{
    ComponentClass, Components, IntrinsicSymmetry, Magnetic, MagneticTensorProperty,
    MagneticTensorSpec, NonMagnetic, Tensor, TensorForm, TensorKind, TensorProperty, TensorRank,
    TensorSpec, TimeParity, Tolerance, Voigt, VoigtFactor,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{dimension_field, dimension_given, entries, numbers, only_of, other_dimension};
use crate::boundary::{Refusal, count_result, index_of, number, tolerance_name, tolerance_named};
use crate::cartesian::{HeldOrthogonalMatrix, Orthogonal};
use crate::flat::{Encode, Flat, Input, encode_fields};
use crate::names::{
    Member, Named, compare_function, format_function, member, named, parse_function,
};
use crate::settings::{by_setting, setting_of};

named!(TensorKind { Polar, Axial });
named!(TensorRank {
    Zero,
    One,
    Two,
    Three,
    Four
});
named!(IntrinsicSymmetry {
    General,
    SymmetricFirstPair,
    SymmetricLastPair,
    TotallySymmetric,
    Antisymmetric,
    SymmetricPairs,
    SymmetricPairsExchangeable
});
named!(TimeParity { Even, Odd });
named!(MagneticTensorProperty {
    Pyroelectric,
    Ferroaxial,
    Gyrotropic,
    Piezoelectric,
    Ferrotoroidic,
    Ferromagnetic,
    Magnetoelectric,
    Piezomagnetic
});
named!(VoigtFactor { One, Two });

format_function!(tensor_kind_format, TensorKind, "TensorKind.format");
parse_function!(tensor_kind_parse, TensorKind, "TensorKind.parse");
compare_function!(tensor_rank_compare, TensorRank, "TensorRank.compare");
format_function!(
    intrinsic_symmetry_format,
    IntrinsicSymmetry,
    "IntrinsicSymmetry.format"
);
parse_function!(
    intrinsic_symmetry_parse,
    IntrinsicSymmetry,
    "IntrinsicSymmetry.parse"
);
format_function!(time_parity_format, TimeParity, "TimeParity.format");
parse_function!(time_parity_parse, TimeParity, "TimeParity.parse");
format_function!(
    magnetic_tensor_property_format,
    MagneticTensorProperty,
    "MagneticTensorProperty.format"
);
parse_function!(
    magnetic_tensor_property_parse,
    MagneticTensorProperty,
    "MagneticTensorProperty.parse"
);

/// `TensorRank.number(x)`: the number of indices.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn tensor_rank_number(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "TensorRank.number";
    Ok(count_result(
        member::<TensorRank>(x, "x", OPERATION)?.number(),
        OPERATION,
    )?)
}

/// `TensorRank.from(indices)`: the rank of the number of indices, which the crate checks.
///
/// # Errors
///
/// A `TypeError` for a number that is no integer; a `RangeError` for a negative one; the crate's
/// refusal of a number beyond its ranks.
#[wasm_bindgen]
pub fn tensor_rank_from(
    #[wasm_bindgen(unchecked_param_type = "number")] indices: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "TensorRank.from";
    let n = index_of(
        number(indices, "the number of indices", OPERATION)?,
        "the number of indices",
        OPERATION,
    )?;
    Ok(TensorRank::try_from(n)
        .map_err(Refusal::of(OPERATION))?
        .name()
        .to_owned())
}

/// `IntrinsicSymmetry.appliesAt(x, rank)`: whether the intrinsic symmetry applies at the rank.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn intrinsic_symmetry_applies_at(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] rank: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "IntrinsicSymmetry.appliesAt";
    let x = member::<IntrinsicSymmetry>(x, "x", OPERATION)?;
    Ok(x.applies_at(member(rank, "rank", OPERATION)?))
}

/// The fields of a specification as a result, the names of the variants of its rank, kind and
/// intrinsic symmetry, and of a magnetic specification its time parity as well.
fn spec_result(spec: TensorSpec) -> Vec<String> {
    vec![
        spec.rank().name().to_owned(),
        spec.kind().name().to_owned(),
        spec.intrinsic_symmetry().name().to_owned(),
    ]
}

/// The fields of a magnetic specification as a result: those of its specification, then its
/// time parity.
fn magnetic_spec_result(spec: MagneticTensorSpec) -> Vec<String> {
    let mut fields = spec_result(spec.spec());
    fields.push(spec.time_parity().name().to_owned());
    fields
}

/// `TensorForm.fromJSON(json)`: the rank of the form, read by its name as every member
/// (`crate::names`).
///
/// # Errors
///
/// A `TypeError` for a value that is no string or names no member.
#[wasm_bindgen]
pub fn tensor_rank_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] rank: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "TensorForm.fromJSON";
    Ok(member::<TensorRank>(rank, "rank", OPERATION)?
        .name()
        .to_owned())
}

/// The specification of the fields that an instance of `TensorSpec` or a caller passes to
/// `operation`, made and checked by the crate.
pub(crate) fn spec_given(
    rank: &JsValue,
    kind: &JsValue,
    intrinsic_symmetry: &JsValue,
    operation: &'static str,
) -> Result<TensorSpec, Refusal> {
    TensorSpec::new(
        member(rank, "rank", operation)?,
        member(kind, "kind", operation)?,
        member(intrinsic_symmetry, "intrinsicSymmetry", operation)?,
    )
    .map_err(Refusal::of(operation))
}

/// The magnetic specification of the fields that an instance of `MagneticTensorSpec` passes to
/// `operation`.
pub(crate) fn magnetic_spec_given(
    rank: &JsValue,
    kind: &JsValue,
    intrinsic_symmetry: &JsValue,
    time_parity: &JsValue,
    operation: &'static str,
) -> Result<MagneticTensorSpec, Refusal> {
    Ok(MagneticTensorSpec::new(
        spec_given(rank, kind, intrinsic_symmetry, operation)?,
        member(time_parity, "timeParity", operation)?,
    ))
}

/// `new TensorSpec(rank, kind, intrinsicSymmetry)` and `TensorSpec.fromJSON(json)` (`from_json`):
/// the fields of the specification the crate makes, which it checks.
///
/// # Errors
///
/// A `TypeError` for a field that is no member; the crate's refusal of an intrinsic symmetry that
/// does not apply at the rank.
#[wasm_bindgen]
pub fn tensor_spec_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] rank: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] intrinsic_symmetry: &JsValue,
    from_json: bool,
) -> Result<Vec<String>, JsValue> {
    let operation = if from_json {
        "TensorSpec.fromJSON"
    } else {
        "TensorSpec"
    };
    Ok(spec_result(spec_given(
        rank,
        kind,
        intrinsic_symmetry,
        operation,
    )?))
}

/// `equals(other)` of `TensorSpec`: the crate's equality of the specifications of the fields.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn tensor_spec_equals(
    #[wasm_bindgen(unchecked_param_type = "readonly string[]")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "readonly string[]")] b: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "TensorSpec.equals";
    let read = |fields: &JsValue| -> Result<TensorSpec, Refusal> {
        let [rank, kind, intrinsic_symmetry] =
            &entries(fields, "the specification", OPERATION)?[..]
        else {
            return Err(Refusal::mismatch(
                OPERATION,
                "a specification has a rank, a kind and an intrinsic symmetry",
            ));
        };
        spec_given(rank, kind, intrinsic_symmetry, OPERATION)
    };
    Ok(read(a)? == read(b)?)
}

/// `new MagneticTensorSpec(spec, timeParity)` and `MagneticTensorSpec.fromJSON(json)`
/// (`from_json`): the fields of the magnetic specification the crate makes.
///
/// # Errors
///
/// A `TypeError` for a field that is no member; the crate's refusal of the specification.
#[wasm_bindgen]
pub fn magnetic_tensor_spec_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] rank: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] intrinsic_symmetry: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] time_parity: &JsValue,
    from_json: bool,
) -> Result<Vec<String>, JsValue> {
    let operation = if from_json {
        "MagneticTensorSpec.fromJSON"
    } else {
        "MagneticTensorSpec"
    };
    Ok(magnetic_spec_result(magnetic_spec_given(
        rank,
        kind,
        intrinsic_symmetry,
        time_parity,
        operation,
    )?))
}

/// `MagneticTensorSpec.from(spec)`: the time-even specification of a specification, the crate's
/// conversion.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn magnetic_tensor_spec_from(
    #[wasm_bindgen(unchecked_param_type = "string")] rank: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] intrinsic_symmetry: &JsValue,
) -> Result<Vec<String>, JsValue> {
    const OPERATION: &str = "MagneticTensorSpec.from";
    let spec = spec_given(rank, kind, intrinsic_symmetry, OPERATION)?;
    Ok(magnetic_spec_result(MagneticTensorSpec::from(spec)))
}

/// `equals(other)` of `MagneticTensorSpec`: the crate's equality of the magnetic specifications
/// of the fields.
///
/// # Errors
///
/// The refusals of the boundary for the fields of an instance that is none.
#[wasm_bindgen]
pub fn magnetic_tensor_spec_equals(
    #[wasm_bindgen(unchecked_param_type = "readonly string[]")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "readonly string[]")] b: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "MagneticTensorSpec.equals";
    let read = |fields: &JsValue| -> Result<MagneticTensorSpec, Refusal> {
        let [rank, kind, intrinsic_symmetry, parity] =
            &entries(fields, "the specification", OPERATION)?[..]
        else {
            return Err(Refusal::mismatch(
                OPERATION,
                "a magnetic specification has a rank, a kind, an intrinsic symmetry and a time \
                 parity",
            ));
        };
        magnetic_spec_given(rank, kind, intrinsic_symmetry, parity, OPERATION)
    };
    Ok(read(a)? == read(b)?)
}

/// `TensorProperty.spec(x)`: the fields of the specification of the property.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn tensor_property_spec(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    Ok(spec_result(
        member::<TensorProperty>(x, "x", "TensorProperty.spec")?.spec(),
    ))
}

/// `MagneticTensorProperty.spec(x)`: the fields of the magnetic specification of the property.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn magnetic_tensor_property_spec(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<String>, JsValue> {
    Ok(magnetic_spec_result(
        member::<MagneticTensorProperty>(x, "x", "MagneticTensorProperty.spec")?.spec(),
    ))
}

/// `MagneticTensorProperty.voigtFactors(x)`: the factors of Voigt's notation of the property, by
/// the names of their variants, where the crate names them.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn magnetic_tensor_property_voigt_factors(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "MagneticTensorProperty.voigtFactors";
    let factors = member::<MagneticTensorProperty>(x, "x", OPERATION)?
        .voigt_factors()
        .map(|f| f.iter().copied().map(Member).collect::<Vec<_>>());
    Ok(Flat::of(&factors, OPERATION)?)
}

/// `VoigtFactor.factor(x)`: the factor as a number, 1 or 2.
///
/// # Errors
///
/// A `TypeError` for a value that is no member.
#[wasm_bindgen]
pub fn voigt_factor_factor(
    #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
) -> Result<f64, JsValue> {
    Ok(member::<VoigtFactor>(x, "x", "VoigtFactor.factor")?.factor())
}

/// [`TensorForm`] as the fields of a flat result, in their order: the rank by the name of its
/// variant, the rows of the basis, the parameters as lists of indices, the rows of the relations
/// and the component classes.
pub(crate) struct FormParts {
    rank: Member<TensorRank>,
    basis: Vec<Vec<f64>>,
    parameters: Vec<Vec<f64>>,
    relations: Vec<Vec<f64>>,
    component_classes: Vec<ClassParts>,
}

encode_fields!(FormParts {
    rank,
    basis,
    parameters,
    relations,
    component_classes
});

/// [`ComponentClass`] as the fields of a flat result, in their order: its components as lists of
/// indices, their factors, and its terms, the index and the coefficient of each.
struct ClassParts {
    components: Vec<Vec<f64>>,
    factors: Vec<f64>,
    terms: Vec<(usize, f64)>,
}

encode_fields!(ClassParts {
    components,
    factors,
    terms
});

impl ClassParts {
    /// The parts of `class`.
    fn of(class: &ComponentClass) -> Self {
        Self {
            components: index_lists(class.components()),
            factors: class.factors().to_vec(),
            terms: class.terms().to_vec(),
        }
    }
}

/// The indices of components, as numbers of a flat result.
fn index_lists(components: &[Box<[u8]>]) -> Vec<Vec<f64>> {
    components
        .iter()
        .map(|c| c.iter().copied().map(f64::from).collect())
        .collect()
}

impl FormParts {
    /// The parts of `form`.
    pub(crate) fn of(form: &TensorForm) -> Self {
        let rows = |rows: &[Box<[f64]>]| rows.iter().map(|r| r.to_vec()).collect();
        Self {
            rank: Member(form.rank()),
            basis: rows(form.basis()),
            parameters: index_lists(form.parameters()),
            relations: rows(form.relations()),
            component_classes: form
                .component_classes()
                .iter()
                .map(ClassParts::of)
                .collect(),
        }
    }
}

/// The form of a tensor, a result of `operation`.
pub(crate) fn form_result(form: &TensorForm, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Flat::of(&FormParts::of(form), operation)
}

/// The specification of a tensor that a group of space takes, by the time reversal of its
/// operations: a [`TensorSpec`] without, a [`MagneticTensorSpec`] with, whose time parity the
/// layer passes, `undefined` for a `TensorSpec`.
pub(crate) trait TakesSpec {
    /// The specification.
    type Spec;
    /// The specification of the fields, of the kind the group takes: a `TypeError` for one of the
    /// other kind, which the layer refuses before where the type of the group tells the kind.
    fn spec_of(
        rank: &JsValue,
        kind: &JsValue,
        intrinsic_symmetry: &JsValue,
        time_parity: &JsValue,
        operation: &'static str,
    ) -> Result<Self::Spec, Refusal>;
}

impl TakesSpec for NonMagnetic {
    type Spec = TensorSpec;
    fn spec_of(
        rank: &JsValue,
        kind: &JsValue,
        intrinsic_symmetry: &JsValue,
        time_parity: &JsValue,
        operation: &'static str,
    ) -> Result<TensorSpec, Refusal> {
        if !time_parity.is_undefined() {
            return Err(Refusal::Type(format!(
                "{operation}: a group without time reversal takes a TensorSpec, without a time \
                 parity"
            )));
        }
        spec_given(rank, kind, intrinsic_symmetry, operation)
    }
}

impl TakesSpec for Magnetic {
    type Spec = MagneticTensorSpec;
    fn spec_of(
        rank: &JsValue,
        kind: &JsValue,
        intrinsic_symmetry: &JsValue,
        time_parity: &JsValue,
        operation: &'static str,
    ) -> Result<MagneticTensorSpec, Refusal> {
        if time_parity.is_undefined() {
            return Err(Refusal::Type(format!(
                "{operation}: a group with time reversal takes a MagneticTensorSpec, with a time \
                 parity: pass MagneticTensorSpec.from(spec) for a time-even tensor"
            )));
        }
        magnetic_spec_given(rank, kind, intrinsic_symmetry, time_parity, operation)
    }
}

/// The time reversal of the operations of the groups of a family with tensor forms, by which its
/// settings take their specification.
pub(crate) trait Reverses {
    /// The time reversal.
    type Reversal: TakesSpec;
}

/// [`Reverses`] of the point groups of the list, by their kind: `point` without time reversal,
/// `magnetic` with it.
macro_rules! reversals {
    ([$($name:ident => $T:ty, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        $($crate::tensors::reversal!($kind $(of $whole)?, $T);)+
    };
}
pub(crate) use reversals;

/// [`Reverses`] of the key type `$T` of a family of the kind `$kind`: none of a family without
/// time reversal of its point group (a group with translations, a subset).
macro_rules! reversal {
    (point, $T:ty) => {
        impl Reverses for $T {
            type Reversal = NonMagnetic;
        }
    };
    (magnetic, $T:ty) => {
        impl Reverses for $T {
            type Reversal = Magnetic;
        }
    };
    ($kind:ident $(of $whole:ident)?, $T:ty) => {};
}
pub(crate) use reversal;

crate::settings::every_family!(tensors::reversals);

/// `tensorForm(spec)` of `Setting`: the form of a tensor under a crystal class or a magnetic
/// point group in the setting, in the Cartesian frame of its operations.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the fields of the specification; the
/// crate's refusal of a specification.
#[wasm_bindgen]
pub fn setting_tensor_form(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] rank: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] intrinsic_symmetry: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] time_parity: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "tensorForm", space, |K, _N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let spec = <K as Reverses>::Reversal::spec_of(
            rank,
            kind,
            intrinsic_symmetry,
            time_parity,
            OPERATION,
        )?;
        Ok(form_result(setting.tensor_form(spec), OPERATION)?)
    })
}

/// The tensor of a dimension.
enum Tensors {
    Line(Tensor<1>),
    Plane(Tensor<2>),
    Space(Tensor<3>),
}

/// Evaluates `$body` with `$t` the tensor `$tensors` holds, of any dimension.
macro_rules! with_tensor {
    ($tensors:expr, |$t:ident| $body:expr) => {
        match $tensors {
            Tensors::Line($t) => $body,
            Tensors::Plane($t) => $body,
            Tensors::Space($t) => $body,
        }
    };
}

/// A tensor, checked once when it is made, held in the native module for the class `Tensor` of
/// the layer (rule Q), with the tolerance a caller gave.
#[wasm_bindgen]
pub struct HeldTensor {
    tensor: Tensors,
    tolerance: Option<f64>,
}

/// The tolerance of the components of a tensor that a caller passes to `operation`, the crate's
/// default for none, and the number given.
fn components_tolerance(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<(Tolerance<Components>, Option<f64>), Refusal> {
    let given = tolerance_named(value, name, operation)?;
    let t = given.map_or(Ok(Tolerance::default()), |t| {
        Tolerance::try_from(t).map_err(Refusal::of(operation))
    })?;
    Ok((t, given))
}

/// The dimension of a tensor of `count` components of the rank `rank`: the one given, or the one
/// whose `rank`-th power is the count, which a tensor of rank 0, of one component in every
/// dimension, does not tell.
fn tensor_dimension(
    rank: usize,
    count: usize,
    given: Option<usize>,
    operation: &'static str,
) -> Result<usize, Refusal> {
    if let Some(n) = given {
        return Ok(n);
    }
    if rank == 0 {
        return Err(Refusal::Range(format!(
            "{operation}: a tensor of rank 0 has one component in every dimension: pass \
             {{ dimension: 1, 2 or 3 }}"
        )));
    }
    (1..=3_usize)
        .find(|n| u32::try_from(rank).is_ok_and(|r| n.checked_pow(r) == Some(count)))
        .ok_or_else(|| {
            Refusal::Range(format!(
                "{operation}: a tensor of rank n = {rank} has Nⁿ components in N dimensions, 1, 2ⁿ \
                 or 3ⁿ, not {count}: pass all of them, the first index the slowest"
            ))
        })
}

/// The tensor of the dimension `N`.
fn tensor_made<const N: usize>(
    spec: TensorSpec,
    components: Vec<f64>,
    t: Tolerance<Components>,
    operation: &'static str,
) -> Result<Tensor<N>, Refusal> {
    Tensor::new_with(spec, components, t).map_err(Refusal::of(operation))
}

/// `new Tensor(spec, components, { dimension, tolerance })` and `Tensor.fromJSON(json)`
/// (`from_json`): the tensor of the components, in the dimension they give or the one given,
/// checked by the crate within the tolerance, held.
///
/// # Errors
///
/// A `TypeError` for a field of the specification that is no member, or a dimension or tolerance
/// of the wrong type; a `RangeError` for a dimension that is
/// not 1, 2 or 3 or a number of components of no dimension; the crate's refusals.
#[wasm_bindgen]
pub fn tensor_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] rank: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] intrinsic_symmetry: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] components: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
    from_json: bool,
) -> Result<HeldTensor, JsValue> {
    let operation = if from_json {
        "Tensor.fromJSON"
    } else {
        "Tensor"
    };
    let spec = spec_given(rank, kind, intrinsic_symmetry, operation)?;
    let components = numbers(components, operation)?;
    let given = match options_dimension {
        n if n.is_undefined() => None,
        n if from_json => Some(dimension_field(n, operation)?),
        n => Some(dimension_given(n, operation)?),
    };
    let n = tensor_dimension(spec.rank().number(), components.len(), given, operation)?;
    let (t, given) = components_tolerance(options_tolerance, tolerance_name(from_json), operation)?;
    let tensor = match n {
        1 => Tensors::Line(tensor_made(spec, components, t, operation)?),
        2 => Tensors::Plane(tensor_made(spec, components, t, operation)?),
        _ => Tensors::Space(tensor_made(spec, components, t, operation)?),
    };
    Ok(HeldTensor {
        tensor,
        tolerance: given,
    })
}

/// The factors of Voigt's notation that a caller passes to `operation`, by the names of their
/// variants.
fn factors_given(value: &JsValue, operation: &'static str) -> Result<Vec<VoigtFactor>, Refusal> {
    entries(value, "the factors", operation)?
        .iter()
        .enumerate()
        .map(|(i, f)| member(f, &format!("entry {i} of the factors"), operation))
        .collect()
}

/// A tensor in Voigt's notation as a result: 0 and the components of a vector, or 1 and the rows
/// of a matrix.
impl Encode for Voigt {
    fn encode(&self, out: &mut Flat) {
        let rows = |r: &[&[f64]], out: &mut Flat| {
            out.number(1.0);
            r.encode(out);
        };
        match self {
            Self::Vector(v) => {
                out.number(0.0);
                v.encode(out);
            }
            Self::ThreeBySix(m) => rows(&m.iter().map(|r| &r[..]).collect::<Vec<_>>(), out),
            Self::SixByThree(m) => rows(&m.iter().map(|r| &r[..]).collect::<Vec<_>>(), out),
            Self::SixBySix(m) => rows(&m.iter().map(|r| &r[..]).collect::<Vec<_>>(), out),
        }
    }
}

/// The array in Voigt's notation that a caller passes to `operation`, as the layer wrote it: 0 and
/// a list of numbers, or 1 and the rows of a matrix; 6 numbers, or the rows of a matrix of 3 × 6,
/// 6 × 3 or 6 × 6, the shapes of the notation; a `RangeError` for another shape.
fn voigt_given(data: &[f64], operation: &'static str) -> Result<Voigt, Refusal> {
    let shape = || {
        Refusal::Range(format!(
            "{operation}: an array in Voigt's notation has 6 numbers, or rows of a matrix of 3 × 6, \
             6 × 3 or 6 × 6"
        ))
    };
    let given = Input::read(data, operation, |r| {
        Ok(if r.boolean() {
            Err(r.list(|r| Ok(r.numbers()))?)
        } else {
            Ok(r.numbers())
        })
    })?;
    let m = match given {
        Ok(v) => return v.try_into().map(Voigt::Vector).map_err(|_| shape()),
        Err(m) => m,
    };
    let fixed = |m: &[Vec<f64>]| -> Option<Vec<[f64; 6]>> {
        m.iter()
            .map(|r| <[f64; 6]>::try_from(&r[..]).ok())
            .collect()
    };
    match m.len() {
        3 => fixed(&m)
            .and_then(|r| r.try_into().ok())
            .map(Voigt::ThreeBySix)
            .ok_or_else(shape),
        6 if m.iter().all(|r| r.len() == 3) => m
            .iter()
            .map(|r| <[f64; 3]>::try_from(&r[..]).ok())
            .collect::<Option<Vec<_>>>()
            .and_then(|r| r.try_into().ok())
            .map(Voigt::SixByThree)
            .ok_or_else(shape),
        6 => fixed(&m)
            .and_then(|r| r.try_into().ok())
            .map(Voigt::SixBySix)
            .ok_or_else(shape),
        _ => Err(shape()),
    }
}

/// `Tensor.readVoigt(spec, voigt, factors, { tolerance })`: the tensor of space of an array in
/// Voigt's notation, read and checked by the crate within the tolerance, held.
///
/// # Errors
///
/// A `TypeError` for a field of the specification or a factor that is no member; a `RangeError` for an array of no shape of the notation; the crate's refusals.
#[wasm_bindgen]
pub fn tensor_read_voigt(
    #[wasm_bindgen(unchecked_param_type = "string")] rank: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] intrinsic_symmetry: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] voigt: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] factors: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<HeldTensor, JsValue> {
    const OPERATION: &str = "Tensor.readVoigt";
    let spec = spec_given(rank, kind, intrinsic_symmetry, OPERATION)?;
    let voigt = voigt_given(voigt, OPERATION)?;
    let factors = factors_given(factors, OPERATION)?;
    let (t, given) = components_tolerance(options_tolerance, tolerance_name(false), OPERATION)?;
    let tensor =
        Tensor::<3>::read_voigt_with(spec, &voigt, &factors, t).map_err(Refusal::of(OPERATION))?;
    Ok(HeldTensor {
        tensor: Tensors::Space(tensor),
        tolerance: given,
    })
}

#[wasm_bindgen]
impl HeldTensor {
    /// `spec()`: the fields of the specification.
    #[must_use]
    pub fn spec(&self) -> Vec<String> {
        spec_result(with_tensor!(&self.tensor, |t| t.spec()))
    }

    /// `components()`: the components, the first index the slowest, as a list of a flat result.
    ///
    /// # Errors
    ///
    /// None: the components are numbers.
    pub fn components(&self) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "Tensor.components";
        Ok(with_tensor!(&self.tensor, |t| Flat::of(
            t.components(),
            OPERATION
        ))?)
    }

    /// The dimension, which the JSON form writes.
    #[must_use]
    pub fn dimension(&self) -> u8 {
        match self.tensor {
            Tensors::Line(_) => 1,
            Tensors::Plane(_) => 2,
            Tensors::Space(_) => 3,
        }
    }

    /// The tolerance a caller gave when it made the tensor, or the tensor it was rotated from,
    /// which its JSON form writes.
    #[must_use]
    pub fn tolerance(&self) -> Option<f64> {
        self.tolerance
    }

    /// `rotated(matrix)`: the tensor in the frame of the matrix, held with the tolerance of this
    /// one, as its JSON form, read again, is checked within it.
    ///
    /// # Errors
    ///
    /// A `RangeError` for a matrix of another dimension; the crate's refusals.
    pub fn rotated(&self, matrix: &HeldOrthogonalMatrix) -> Result<HeldTensor, JsValue> {
        const OPERATION: &str = "Tensor.rotated";
        let refused = || {
            let n = match matrix.matrix {
                Orthogonal::Line(_) => 1,
                Orthogonal::Plane(_) => 2,
                Orthogonal::Space(_) => 3,
            };
            other_dimension("the matrix", n, self.dimension().into(), OPERATION)
        };
        let of = Refusal::of(OPERATION);
        let tensor = match (&self.tensor, &matrix.matrix) {
            (Tensors::Line(t), Orthogonal::Line(m)) => Tensors::Line(t.rotated(m).map_err(of)?),
            (Tensors::Plane(t), Orthogonal::Plane(m)) => Tensors::Plane(t.rotated(m).map_err(of)?),
            (Tensors::Space(t), Orthogonal::Space(m)) => Tensors::Space(t.rotated(m).map_err(of)?),
            _ => return Err(refused().into()),
        };
        Ok(HeldTensor {
            tensor,
            tolerance: self.tolerance,
        })
    }

    /// `toVoigt(factors)`: the tensor of space in Voigt's notation.
    ///
    /// # Errors
    ///
    /// A `TypeError` for a factor that is no member; a `RangeError` for a tensor of another
    /// dimension than 3; the crate's refusals.
    #[wasm_bindgen]
    pub fn to_voigt(
        &self,
        #[wasm_bindgen(unchecked_param_type = "unknown")] factors: &JsValue,
    ) -> Result<Vec<f64>, JsValue> {
        const OPERATION: &str = "Tensor.toVoigt";
        let Tensors::Space(t) = &self.tensor else {
            return Err(
                only_of("tensors of dimension 3", self.dimension().into(), OPERATION).into(),
            );
        };
        let factors = factors_given(factors, OPERATION)?;
        let voigt = t.to_voigt(&factors).map_err(Refusal::of(OPERATION))?;
        Ok(Flat::of(&voigt, OPERATION)?)
    }

    /// `equals(other)`: the crate's equality; tensors of different dimensions are never equal.
    #[must_use]
    pub fn equals(&self, other: &HeldTensor) -> bool {
        match (&self.tensor, &other.tensor) {
            (Tensors::Line(a), Tensors::Line(b)) => a == b,
            (Tensors::Plane(a), Tensors::Plane(b)) => a == b,
            (Tensors::Space(a), Tensors::Space(b)) => a == b,
            _ => false,
        }
    }
}

/// The property of the name that a caller passes to `operation`: a `TypeError` for a name of no
/// member of the properties of the kind of the group.
pub(crate) fn property<P: Named>(value: &JsValue, operation: &'static str) -> Result<P, Refusal> {
    member(value, "property", operation)
}

/// The names of the properties of a list, a result.
pub(crate) fn properties_result<P: Named>(list: &[P]) -> Vec<String> {
    list.iter().map(|p| p.name().to_owned()).collect()
}
